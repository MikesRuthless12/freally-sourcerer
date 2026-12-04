//! Gemini's review, S-1 (2026-12-01): the installed Windows service runs as
//! SYSTEM, and `preview.text_head` read any file a caller named and sent back
//! its first megabyte. Nothing called it (the app makes its previews itself,
//! as the person), so the daemon reads no file for a caller.

use std::time::Duration;

use freally_rpc::{Client, SocketPath};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-no-read-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join("no-read.sock"))
    }
}

#[test]
fn the_installed_daemon_reads_no_file_for_its_caller() {
    let tmp = tempdir().unwrap();
    let index_root = tmp.path().join("index");
    let secret = tmp.path().join("secret.txt");
    std::fs::write(&secret, "the words only its owner may read").unwrap();
    let socket = scratch_socket(tmp.path());

    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let socket_for_daemon = socket.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let _ = rt.block_on(freally_indexd::installed::run_with(
            Some(index_root),
            Some(socket_for_daemon),
            move || {
                let _ = ready_tx.send(());
            },
            std::future::pending::<()>(),
        ));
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
        let answer = c
            .call::<serde_json::Value, serde_json::Value>(
                "preview.text_head",
                serde_json::json!({ "path": secret.to_string_lossy() }),
            )
            .await;
        let words = format!("{answer:?}");
        assert!(
            answer.is_err(),
            "the daemon read a file for its caller: {words}"
        );
        assert!(!words.contains("only its owner"), "{words}");
        let _ = c
            .call::<serde_json::Value, serde_json::Value>("daemon.shutdown", serde_json::json!({}))
            .await;
    });
}
