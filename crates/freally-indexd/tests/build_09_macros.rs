//! Build 9 (TASK-050) over the wire: the macros the settings give the
//! indexer (`settings.apply`) are expanded in every search it answers, so the
//! app and the `freally` command read them alike.

use std::time::{Duration, Instant};

use freally_rpc::{
    Client, ClientHandle, IndexState, LensId, QueryBatch, QueryRunHandle, SocketPath,
};
use serde_json::{Value, json};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path, tag: &str) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-macros-{tag}-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join(format!("{tag}.sock")))
    }
}

/// A daemon on a scratch index and endpoint, as the app starts its own
/// (`freally-indexd run`, per user), or as a shared multi-user one.
/// Stopped by sending on the returned channel.
fn start(
    index_root: std::path::PathBuf,
    socket: SocketPath,
    shared_multi_user: bool,
) -> (
    tokio::sync::oneshot::Sender<()>,
    std::thread::JoinHandle<Result<(), String>>,
) {
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let daemon = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let state = freally_indexd::DaemonState::open(freally_indexd::DaemonOptions {
                index_root: Some(index_root),
                shared_multi_user,
                ..Default::default()
            })
            .map_err(|e| e.to_string())?;
            let handle = freally_indexd::spawn_at(state, socket)
                .await
                .map_err(|e| e.to_string())?;
            let _ = ready_tx.send(());
            let _ = stop_rx.await;
            handle.abort();
            Ok(())
        })
    });
    ready_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the daemon never reported ready");
    (stop_tx, daemon)
}

async fn connect(socket: &SocketPath) -> ClientHandle {
    for _ in 0..100 {
        if let Ok(c) = Client::connect(socket.clone()).await {
            return c;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("could not connect to the daemon")
}

/// The names the filename lens finds for `source`, sorted.
async fn found(
    c: &ClientHandle,
    stream: &mut freally_rpc::NotificationStream,
    source: &str,
) -> Vec<String> {
    let run: QueryRunHandle = c
        .call(
            "query.run",
            json!({ "source": source, "natural_sort": true }),
        )
        .await
        .expect("query.run");
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut names = Vec::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let n = tokio::time::timeout(left, stream.next())
            .await
            .expect("no answer to the search")
            .expect("the notification stream closed");
        let params = n.params.unwrap_or_default();
        if params["handle"] != run.handle.as_str() {
            continue;
        }
        if n.method == "query:batch" {
            let batch: QueryBatch = serde_json::from_value(params).unwrap();
            if batch.lens == LensId::Filename {
                names = batch.hits.into_iter().map(|h| h.name).collect();
            }
        } else if n.method == "query:done" {
            names.sort();
            return names;
        }
    }
}

#[test]
fn a_search_uses_the_macros_the_settings_gave() {
    let files = tempdir().unwrap();
    for name in ["alpha.pdf", "beta.txt", "gamma.pdf"] {
        std::fs::write(files.path().join(name), b"x").unwrap();
    }
    let tmp = tempdir().unwrap();
    let socket = scratch_socket(tmp.path(), "macros");
    let (stop_tx, daemon) = start(tmp.path().join("index"), socket.clone(), false);

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        let mut stream = c.notifications();
        let _: Value = c
            .call(
                "folders.add",
                json!({
                    "id": "wizard-macros",
                    "path": files.path().to_string_lossy(),
                    "monitor_changes": false,
                    "buffer_kb": 64,
                    "rescan_on_full_buffer": false,
                    "rescan_schedule": { "kind": "never" },
                }),
            )
            .await
            .expect("folders.add");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let state: IndexState = c.call("index.state", json!({})).await.unwrap();
            if state.files_total >= 3 {
                break;
            }
            assert!(Instant::now() < deadline, "the scan never landed");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        let _: Value = c
            .call(
                "settings.apply",
                json!({ "macros": [
                    { "name": "work", "query": "ext:pdf" },
                    { "name": "Named", "query": "$1$ ext:txt" },
                ] }),
            )
            .await
            .expect("settings.apply");
        assert_eq!(
            found(&c, &mut stream, "work:").await,
            ["alpha.pdf", "gamma.pdf"]
        );
        assert_eq!(found(&c, &mut stream, "gamma WORK:").await, ["gamma.pdf"]);
        assert_eq!(found(&c, &mut stream, "named:beta").await, ["beta.txt"]);

        // A list with a refused macro changes nothing, and says why.
        let refused: Result<Value, _> = c
            .call(
                "settings.apply",
                json!({ "macros": [{ "name": "ext", "query": "x" }] }),
            )
            .await;
        let why = refused
            .expect_err("a macro named ext must be refused")
            .to_string();
        assert!(why.contains("ext:"), "{why}");
        assert_eq!(
            found(&c, &mut stream, "work:").await,
            ["alpha.pdf", "gamma.pdf"]
        );

        // An empty list takes them all away: work: is a word again.
        let _: Value = c
            .call("settings.apply", json!({ "macros": [] }))
            .await
            .expect("settings.apply");
        assert!(found(&c, &mut stream, "work:").await.is_empty());
    });
    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}

/// The `freally` command searches through the indexer, often with the app
/// closed: the macros the app last gave are kept beside the index and read
/// again when the indexer starts.
#[test]
fn the_macros_are_kept_through_a_restart() {
    let files = tempdir().unwrap();
    for name in ["alpha.pdf", "beta.txt"] {
        std::fs::write(files.path().join(name), b"x").unwrap();
    }
    let tmp = tempdir().unwrap();
    let index_root = tmp.path().join("index");
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let socket = scratch_socket(tmp.path(), "kept-1");
    let (stop_tx, daemon) = start(index_root.clone(), socket.clone(), false);
    rt.block_on(async {
        let c = connect(&socket).await;
        let _: Value = c
            .call(
                "folders.add",
                json!({
                    "id": "wizard-macros-kept",
                    "path": files.path().to_string_lossy(),
                    "monitor_changes": false,
                    "buffer_kb": 64,
                    "rescan_on_full_buffer": false,
                    "rescan_schedule": { "kind": "never" },
                }),
            )
            .await
            .expect("folders.add");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let state: IndexState = c.call("index.state", json!({})).await.unwrap();
            if state.files_total >= 2 {
                break;
            }
            assert!(Instant::now() < deadline, "the scan never landed");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let _: Value = c
            .call(
                "settings.apply",
                json!({ "macros": [{ "name": "Work", "query": "ext:pdf" }] }),
            )
            .await
            .expect("settings.apply");
    });
    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();

    let socket = scratch_socket(tmp.path(), "kept-2");
    let (stop_tx, daemon) = start(index_root, socket.clone(), false);
    rt.block_on(async {
        let c = connect(&socket).await;
        let mut stream = c.notifications();
        assert_eq!(found(&c, &mut stream, "work:").await, ["alpha.pdf"]);
    });
    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}
