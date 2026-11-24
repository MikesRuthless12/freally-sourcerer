//! Build 13 (TASK-073): with the server off, nothing listens. The indexer is started with its
//! default settings and this process's own sockets are read from the system: nothing may listen
//! or be bound on the network, only the local RPC (a named pipe or a Unix socket, neither a
//! network socket). The server is switched on and off (`network.start_https`,
//! `network.start_api`, then their stops), and with it off again the same holds.
//!
//! Until the server is built (TASK-070, waiting on the owner), switching it on listens on nothing
//! either; this test holds the promise that matters whatever the server becomes: off means
//! nothing listens.

use std::time::Duration;

use freally_rpc::{Client, ClientHandle, SocketPath};
use serde_json::{Value, json};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-no-listen-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join("no-listen.sock"))
    }
}

/// This process's network sockets that listen (TCP) or are bound (UDP), as the system lists them.
#[cfg(windows)]
fn listening() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let system32 = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let out = std::process::Command::new(format!(r"{system32}\System32\netstat.exe"))
        .arg("-ano")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .expect("netstat ran");
    let me = std::process::id().to_string();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| {
            let cols: Vec<&str> = l.split_whitespace().collect();
            match cols.as_slice() {
                ["TCP", _, _, state, pid] => *pid == me && *state == "LISTENING",
                ["UDP", _, _, pid] => *pid == me,
                _ => false,
            }
        })
        .map(str::to_string)
        .collect()
}

#[cfg(target_os = "linux")]
fn listening() -> Vec<String> {
    // The inodes of this process's sockets, then the system's tables of sockets by inode.
    let mine: std::collections::HashSet<String> = std::fs::read_dir("/proc/self/fd")
        .unwrap()
        .filter_map(|e| std::fs::read_link(e.ok()?.path()).ok())
        .filter_map(|t| {
            let t = t.to_string_lossy().into_owned();
            t.strip_prefix("socket:[")?
                .strip_suffix(']')
                .map(str::to_string)
        })
        .collect();
    let mut found = Vec::new();
    for (table, listening_state) in [
        ("tcp", Some("0A")),
        ("tcp6", Some("0A")),
        ("udp", None),
        ("udp6", None),
    ] {
        let Ok(text) = std::fs::read_to_string(format!("/proc/net/{table}")) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() < 10 || !mine.contains(cols[9]) {
                continue;
            }
            if listening_state.is_none_or(|s| cols[3] == s) {
                found.push(format!("{table} {line}"));
            }
        }
    }
    found
}

#[cfg(target_os = "macos")]
fn listening() -> Vec<String> {
    let out = std::process::Command::new("lsof")
        .args(["-nP", "-a", "-p", &std::process::id().to_string(), "-i"])
        .output()
        .expect("lsof ran");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(1)
        .filter(|l| l.contains("LISTEN") || l.contains("UDP"))
        .map(str::to_string)
        .collect()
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

#[test]
fn with_the_server_off_nothing_listens() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("index");
    let socket = scratch_socket(tmp.path());
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let socket_for_daemon = socket.clone();
    let daemon = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let state = freally_indexd::DaemonState::open(freally_indexd::DaemonOptions {
                index_root: Some(root),
                ..Default::default()
            })
            .map_err(|e| e.to_string())?;
            let handle = freally_indexd::spawn_at(state, socket_for_daemon)
                .await
                .map_err(|e| e.to_string())?;
            let _ = ready_tx.send(());
            let _ = stop_rx.await;
            handle.abort();
            Ok::<(), String>(())
        })
    });
    ready_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the daemon never reported ready");

    assert_eq!(listening(), Vec::<String>::new(), "the indexer, started");

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        let _: Value = c
            .call(
                "network.start_https",
                json!({ "bind": "127.0.0.1", "port": 48123 }),
            )
            .await
            .unwrap();
        let _: Value = c
            .call("network.start_api", json!({ "port": 48124 }))
            .await
            .unwrap();
        let _: Value = c.call("network.stop_https", Value::Null).await.unwrap();
        let _: Value = c.call("network.stop_api", Value::Null).await.unwrap();
        let status: Value = c.call("network.status", Value::Null).await.unwrap();
        assert_eq!(status["https_running"], false, "{status}");
    });
    assert_eq!(
        listening(),
        Vec::<String>::new(),
        "the server switched on and off again"
    );

    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}
