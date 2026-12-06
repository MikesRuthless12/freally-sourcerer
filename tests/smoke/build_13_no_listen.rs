//! Build 13 (TASK-073, and TASK-070's server): off, nothing listens; on, the server and nothing
//! else. The indexer is started with its default settings and this process's own sockets are
//! read from the system: nothing may listen or be bound on the network, only the local RPC (a
//! named pipe or a Unix socket, neither a network socket). An old settings file whose switch
//! (`https_running`) said "on" from before the server listened starts nothing. Switched on
//! (`network.start`), the server listens on its one port and answers over the wire, never with
//! a lens that opens files; switched off (`network.stop`), nothing listens again.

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
                // `/proc` writes the local port in hex (`0100007F:9BD3`); give it in decimal
                // first, as netstat and lsof do, so a line can be matched by its port.
                let port = cols[1]
                    .rsplit_once(':')
                    .and_then(|(_, hex)| u16::from_str_radix(hex, 16).ok())
                    .map_or_else(String::new, |p| format!(":{p} "));
                found.push(format!("{table} {port}{line}"));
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

/// A port free on this PC now, for the server to take.
fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn off_nothing_listens_and_on_only_the_server_does() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("index");
    // ⛔ The switch before the server saved a tick and never listened: a settings file
    // that says it was on starts nothing.
    std::fs::create_dir_all(root.join("config")).unwrap();
    std::fs::write(
        root.join("config").join("network.json"),
        r#"{"https_running":true,"https_bind":"0.0.0.0","https_port":7437,"api_running":true,"api_port":7438}"#,
    )
    .unwrap();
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
            let handle = freally_indexd::spawn_at(state.clone(), socket_for_daemon)
                .await
                .map_err(|e| e.to_string())?;
            let _ = ready_tx.send(());
            let _ = stop_rx.await;
            handle.abort();
            freally_indexd::lan::stop(&state).await;
            Ok::<(), String>(())
        })
    });
    ready_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the daemon never reported ready");

    assert_eq!(
        listening(),
        Vec::<String>::new(),
        "the indexer, started with an old settings file that says the old switch was on"
    );

    let port = free_port();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let on = rt.block_on(async {
        let c = connect(&socket).await;
        let status: Value = c.call("network.status", Value::Null).await.unwrap();
        assert_eq!(status["server_on"], false, "{status}");
        assert_eq!(status["listening"], Value::Null, "{status}");

        let on: Value = c
            .call(
                "network.start",
                json!({ "bind": "127.0.0.1", "port": port }),
            )
            .await
            .unwrap();
        assert_eq!(on["listening"], format!("127.0.0.1:{port}"), "{on}");
        assert_eq!(on["token_set"], true, "{on}");
        let token = on["token"]
            .as_str()
            .expect("the first start shows the token once");
        let again: Value = c
            .call(
                "network.start",
                json!({ "bind": "127.0.0.1", "port": port }),
            )
            .await
            .unwrap();
        assert_eq!(
            again["token"],
            Value::Null,
            "the token is shown only when made"
        );

        // Over the wire, as another PC would ask.
        let remote = freally_http::Remote {
            address: format!("127.0.0.1:{port}"),
            token: token.to_string(),
            fingerprint: on["fingerprint"].as_str().unwrap().to_string(),
        };
        let hello = freally_http::hello(&remote).await.unwrap();
        assert_eq!(hello.product, "Freally Sourcerer");
        let found = freally_http::search(
            &remote,
            &freally_http::SearchRequest {
                query: "*".into(),
                limit: 10,
            },
        )
        .await
        .unwrap();
        assert!(found.rows.is_empty(), "an empty index finds nothing");
        // ⛔ Never a lens that opens files.
        for reads_files in ["sha256:abcd1234", "dupe:content", "width:>10", "length:>1s"] {
            let refused = freally_http::search(
                &remote,
                &freally_http::SearchRequest {
                    query: reads_files.into(),
                    limit: 10,
                },
            )
            .await;
            assert!(
                matches!(
                    refused,
                    Err(freally_http::ClientError::Refused { status: 400, .. })
                ),
                "`{reads_files}` from another PC: {refused:?}"
            );
        }
        on
    });
    let open = listening();
    assert_eq!(open.len(), 1, "the server and nothing else: {open:?}");
    assert!(open[0].contains(&format!(":{port}")), "{open:?}");

    rt.block_on(async {
        let c = connect(&socket).await;
        let off: Value = c.call("network.stop", Value::Null).await.unwrap();
        assert_eq!(off["server_on"], false, "{off}");
        assert_eq!(off["listening"], Value::Null, "{off}");
        assert_eq!(
            off["fingerprint"], on["fingerprint"],
            "the certificate is kept"
        );
    });
    assert_eq!(
        listening(),
        Vec::<String>::new(),
        "the server switched on and off again"
    );

    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}
