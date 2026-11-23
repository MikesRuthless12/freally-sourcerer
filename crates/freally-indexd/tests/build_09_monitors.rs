//! Build 9 (TASK-052) over the wire: a search the indexer keeps watching.
//! What it finds later than it was added (a new file, or one renamed into a
//! match) is new; opening it lists them and marks them seen; Privacy Mode
//! pauses every monitor.

use std::time::{Duration, Instant};

use freally_rpc::{Client, ClientHandle, IndexState, SocketPath};
use serde_json::{Value, json};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path, tag: &str) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-monitors-{tag}-{}",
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

/// Each monitor's name and its count of new files.
async fn counts(c: &ClientHandle) -> Vec<(String, u64)> {
    let list: Value = c
        .call("monitors.list", json!({}))
        .await
        .expect("monitors.list");
    list.as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["name"].as_str().unwrap().to_string(),
                m["new"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_monitor_counts_what_is_new_and_opening_it_marks_it_seen() {
    let files = tempdir().unwrap();
    let at = |name: &str| files.path().join(name);
    let path = |name: &str| at(name).to_string_lossy().into_owned();
    std::fs::write(at("alpha.pdf"), b"x").unwrap();
    std::fs::write(at("draft.txt"), b"x").unwrap();
    let tmp = tempdir().unwrap();
    let socket = scratch_socket(tmp.path(), "monitors");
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
                    "id": "wizard-monitors",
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
                "monitors.add",
                json!({ "name": "Invoices", "source": "ext:pdf" }),
            )
            .await
            .expect("monitors.add");
        assert_eq!(counts(&c).await, [("Invoices".to_string(), 0)]);

        // A new file: one new.
        std::fs::write(at("gamma.pdf"), b"x").unwrap();
        let _: Value = c
            .call("index.touched", json!({ "paths": [path("gamma.pdf")] }))
            .await
            .expect("index.touched");
        assert_eq!(counts(&c).await, [("Invoices".to_string(), 1)]);

        // Opened: listed, then seen.
        let opened: Value = c
            .call("monitors.open", json!({ "name": "invoices" }))
            .await
            .expect("monitors.open");
        assert_eq!(opened["count"], 1);
        assert!(
            opened["new"][0]["path"]
                .as_str()
                .unwrap()
                .ends_with("gamma.pdf")
        );
        assert_eq!(counts(&c).await, [("Invoices".to_string(), 0)]);

        // Renamed into a match: new too.
        std::fs::rename(at("draft.txt"), at("draft.pdf")).unwrap();
        let _: Value = c
            .call(
                "index.touched",
                json!({ "paths": [path("draft.txt"), path("draft.pdf")] }),
            )
            .await
            .expect("index.touched");
        assert_eq!(counts(&c).await, [("Invoices".to_string(), 1)]);

        // Privacy Mode pauses it; none added while it is on.
        let _: Value = c
            .call("history.set", json!({ "privacy_mode": true }))
            .await
            .expect("history.set");
        let list: Value = c.call("monitors.list", json!({})).await.unwrap();
        assert_eq!(list[0]["paused"], true);
        assert_eq!(list[0]["new"], 0);
        let refused: Result<Value, _> = c
            .call(
                "monitors.add",
                json!({ "name": "Private", "source": "ext:pdf" }),
            )
            .await;
        assert!(refused.is_err());
        let _: Value = c
            .call("history.set", json!({ "privacy_mode": false }))
            .await
            .expect("history.set");

        let deleted: Value = c
            .call("monitors.delete", json!({ "name": "INVOICES" }))
            .await
            .expect("monitors.delete");
        assert_eq!(deleted, json!({ "deleted": true }));
        assert!(counts(&c).await.is_empty());
    });
    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}
