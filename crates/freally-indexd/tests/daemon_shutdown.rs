//! Gemini's review, B-10 (2026-12-01): `daemon.shutdown` set a flag nothing
//! read. The app's exit then had to kill its indexer by force, and an update
//! launched its installer while the indexer still held its own executable
//! open. Asked to stop, the daemon now leaves its loop, commits what is
//! pending, and ends.

use std::time::Duration;

use freally_rpc::{Client, SocketPath};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-shutdown-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join("shutdown.sock"))
    }
}

#[test]
fn asked_to_stop_the_daemon_ends() {
    let tmp = tempdir().unwrap();
    let index_root = tmp.path().join("index");
    let socket = scratch_socket(tmp.path());

    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (ended_tx, ended_rx) = std::sync::mpsc::channel::<Result<(), String>>();
    let socket_for_daemon = socket.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let ended = rt
            .block_on(freally_indexd::installed::run_with(
                Some(index_root),
                Some(socket_for_daemon),
                move || {
                    let _ = ready_tx.send(());
                },
                // The OS never asks: only the RPC can end it.
                std::future::pending::<()>(),
            ))
            .map_err(|e| e.to_string());
        let _ = ended_tx.send(ended);
    });
    ready_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the daemon never reported ready");

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let mut client = None;
        for _ in 0..100 {
            if let Ok(c) = Client::connect(socket.clone()).await {
                client = Some(c);
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let c = client.expect("could not connect to the daemon");
        let _ = c
            .call::<serde_json::Value, serde_json::Value>("daemon.shutdown", serde_json::json!({}))
            .await;
    });

    let ended = ended_rx
        .recv_timeout(Duration::from_secs(15))
        .expect("asked to stop, the daemon ran on");
    assert!(ended.is_ok(), "{ended:?}");
}
