//! Build 9 (TASK-051) over the wire: a search's results kept as a snapshot,
//! compared with now (added, gone, changed), searched with `snapshot:`,
//! listed and deleted; none taken while Privacy Mode is on.

use std::time::{Duration, Instant};

use freally_rpc::{
    Client, ClientHandle, IndexState, LensId, QueryBatch, QueryRunHandle, SocketPath,
};
use serde_json::{Value, json};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path, tag: &str) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-snapshots-{tag}-{}",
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
fn a_snapshot_is_taken_compared_searched_and_deleted() {
    let files = tempdir().unwrap();
    let at = |name: &str| files.path().join(name);
    let path = |name: &str| at(name).to_string_lossy().into_owned();
    std::fs::write(at("alpha.pdf"), b"x").unwrap();
    std::fs::write(at("beta.pdf"), b"x").unwrap();
    std::fs::write(at("notes.txt"), b"x").unwrap();
    let tmp = tempdir().unwrap();
    let socket = scratch_socket(tmp.path(), "snapshots");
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
                    "id": "wizard-snapshots",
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

        let kept: Value = c
            .call(
                "snapshots.take",
                json!({ "name": "Before", "source": "ext:pdf" }),
            )
            .await
            .expect("snapshots.take");
        assert_eq!(
            (kept["name"].as_str(), kept["count"].as_u64()),
            (Some("Before"), Some(2))
        );

        // Since then: one added, one grown, one gone; told as the app tells it.
        std::fs::write(at("gamma.pdf"), b"x").unwrap();
        std::fs::write(at("alpha.pdf"), b"grown since").unwrap();
        std::fs::remove_file(at("beta.pdf")).unwrap();
        let _: Value = c
            .call(
                "index.touched",
                json!({ "paths": [path("alpha.pdf"), path("beta.pdf"), path("gamma.pdf")] }),
            )
            .await
            .expect("index.touched");

        let compared: Value = c
            .call("snapshots.compare", json!({ "name": "before" }))
            .await
            .expect("snapshots.compare");
        let names = |key: &str| -> Vec<String> {
            compared[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| {
                    std::path::Path::new(f["path"].as_str().unwrap())
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect()
        };
        assert_eq!(names("added"), ["gamma.pdf"]);
        assert_eq!(names("gone"), ["beta.pdf"]);
        assert_eq!(names("changed"), ["alpha.pdf"]);
        assert_eq!(
            compared["counts"],
            json!({ "added": 1, "gone": 1, "changed": 1 })
        );

        // snapshot: finds what it holds that still exists.
        assert_eq!(
            found(&c, &mut stream, "snapshot:before").await,
            ["alpha.pdf"]
        );

        let list: Value = c.call("snapshots.list", json!({})).await.unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1);

        // Privacy Mode on: none taken.
        let _: Value = c
            .call("history.set", json!({ "privacy_mode": true }))
            .await
            .expect("history.set");
        let refused: Result<Value, _> = c
            .call(
                "snapshots.take",
                json!({ "name": "Private", "source": "ext:pdf" }),
            )
            .await;
        assert!(
            refused
                .expect_err("Privacy Mode refuses a snapshot")
                .to_string()
                .contains("Privacy mode")
        );
        let _: Value = c
            .call("history.set", json!({ "privacy_mode": false }))
            .await
            .expect("history.set");

        let deleted: Value = c
            .call("snapshots.delete", json!({ "name": "BEFORE" }))
            .await
            .expect("snapshots.delete");
        assert_eq!(deleted, json!({ "deleted": true }));
        let list: Value = c.call("snapshots.list", json!({})).await.unwrap();
        assert!(list.as_array().unwrap().is_empty());
        assert!(found(&c, &mut stream, "snapshot:before").await.is_empty());
    });
    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}

/// Found by Build 9's review: a snapshot kept its search's words and kinds
/// but not how they were matched, so one taken with Match Case on was
/// compared with it off, and files it never held came back as added. It is
/// compared now with the search exactly as it was taken.
#[test]
fn a_snapshot_compares_with_its_search_as_it_was_taken() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("Report.pdf"), b"x").unwrap();
    std::fs::write(files.path().join("report-old.pdf"), b"x").unwrap();
    let tmp = tempdir().unwrap();
    let socket = scratch_socket(tmp.path(), "snapshots-case");
    let (stop_tx, daemon) = start(tmp.path().join("index"), socket.clone(), false);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        let _: Value = c
            .call(
                "folders.add",
                json!({
                    "id": "wizard-snapshots-case",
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
        let kept: Value = c
            .call(
                "snapshots.take",
                json!({ "name": "Case", "source": "Report", "match_case": true }),
            )
            .await
            .expect("snapshots.take");
        assert_eq!(kept["count"], 1);
        let compared: Value = c
            .call("snapshots.compare", json!({ "name": "Case" }))
            .await
            .expect("snapshots.compare");
        assert_eq!(
            compared["counts"],
            json!({ "added": 0, "gone": 0, "changed": 0 })
        );
    });
    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}
