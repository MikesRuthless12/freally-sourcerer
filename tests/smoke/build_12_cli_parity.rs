//! Build 12 (TASK-066): the command line and the app return the same rows for the same query.
//!
//! One indexer on a scratch index holds a fixed fixture. Each query of the table is asked twice:
//! as the app asks it (`query.run` with the parameters the app's `search_params` sends at its
//! defaults: no filter, every match mode off, natural sort on, no property columns), and by the
//! `freally` binary itself (`freally search --json`). Each lens's rows must agree, path for path
//! and in order: natural sort included, which once differed between the two.
//!
//! The table covers every lens (filename, content, audio, similarity) and each modifier family:
//! words, wildcards, regex, boolean, extension, size, date, path, parent, attributes, the audio
//! header and the similar names.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use freally_rpc::{
    Client, ClientHandle, IndexState, QueryBatch, QueryDone, QueryRunHandle, SocketPath,
};
use tempfile::tempdir;

/// Each lens's paths, in the order they came.
type Rows = BTreeMap<String, Vec<String>>;

/// The queries, and whether each must find something (an empty answer on both sides would agree
/// and prove nothing).
const TABLE: &[(&str, bool)] = &[
    ("srcfx", true),
    ("srcfx-file", true),
    ("srcfx-file*.txt", true),
    ("regex:^srcfx-file\\d+\\.txt$", true),
    ("srcfx-file | srcfx-notes", true),
    ("srcfx-file !srcfx-file2", true),
    ("ext:md;csv", true),
    ("srcfx size:>10", true),
    ("srcfx dm:today", true),
    ("path:srcfx-sub", true),
    ("srcfx attrib:d", true),
    ("content:quarterly", false),
    ("srcfx-tone length:>0.5", false),
    ("similar:srcfx-fiel", false),
    ("nothing-at-all-matches-this", false),
];

/// The fixture: names a natural sort orders differently from a plain one, a folder, several
/// extensions and sizes, text with words in it, and a second of silence as a WAV file.
fn fixture(root: &Path) -> u64 {
    let sub = root.join("srcfx-sub");
    std::fs::create_dir_all(&sub).unwrap();
    let files: &[(&Path, &str, &[u8])] = &[
        (root, "srcfx-file1.txt", b"alpha"),
        (root, "srcfx-file2.txt", b"the quarterly report"),
        (root, "srcfx-file10.txt", b"beta, a longer body of text"),
        (root, "srcfx-notes.md", b"# notes\nquarterly"),
        (root, "srcfx-data.csv", b"a,b\n1,2\n"),
        (&sub, "srcfx-file3.txt", b"in the sub folder"),
    ];
    for (dir, name, bytes) in files {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
    std::fs::write(root.join("srcfx-tone.wav"), silent_wav(8000)).unwrap();
    // Files, the folder, and the root itself.
    files.len() as u64 + 1 + 1
}

/// `samples` of 8 kHz mono 16-bit silence, as a WAV file.
fn silent_wav(samples: u32) -> Vec<u8> {
    let data = samples * 2;
    let mut v = Vec::new();
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&8000u32.to_le_bytes());
    v.extend_from_slice(&16000u32.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data.to_le_bytes());
    v.resize(v.len() + data as usize, 0);
    v
}

fn scratch_socket(dir: &Path) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-build-12-parity-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join("parity.sock"))
    }
}

fn socket_arg(socket: &SocketPath) -> String {
    match socket {
        SocketPath::Pipe(p) => p.clone(),
        SocketPath::Path(p) => p.to_string_lossy().into_owned(),
    }
}

/// The app's way: `query.run` with the parameters the app sends at its defaults.
async fn as_the_app(
    c: &ClientHandle,
    stream: &mut freally_rpc::NotificationStream,
    source: &str,
) -> Rows {
    let params = serde_json::json!({
        "match_case": false, "whole_word": false, "match_path": false,
        "match_diacritics": false, "match_phonetic": false,
        "ignore_punctuation": false, "ignore_whitespace": false,
        "regex": false, "wide_checksums_ok": false,
        "source": source, "filter": "", "strict_everything": false,
        "natural_sort": true, "property_columns": [],
    });
    let run: QueryRunHandle = c.call("query.run", params).await.expect("query.run");
    let mut rows = Rows::new();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let n = tokio::time::timeout(left, stream.next())
            .await
            .unwrap_or_else(|_| panic!("`{source}`: the app's search never finished"))
            .expect("the notification stream ended");
        let params = n.params.unwrap_or(serde_json::Value::Null);
        match n.method.as_str() {
            "query:batch" => {
                let b: QueryBatch = serde_json::from_value(params).unwrap();
                if b.handle == run.handle {
                    let lens = serde_json::to_value(b.lens)
                        .unwrap()
                        .as_str()
                        .unwrap()
                        .to_string();
                    rows.entry(lens)
                        .or_default()
                        .extend(b.hits.into_iter().map(|h| h.path));
                }
            }
            "query:done" => {
                let d: QueryDone = serde_json::from_value(params).unwrap();
                if d.handle == run.handle {
                    // A lens that found nothing still sends its (empty) batch; the command line
                    // prints no rows for it. Rows are what is compared.
                    rows.retain(|_, paths| !paths.is_empty());
                    return rows;
                }
            }
            _ => {}
        }
    }
}

/// The command line's way: the `freally` binary, `search --json`.
fn as_the_command_line(socket: &SocketPath, source: &str) -> Rows {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_freally"))
        .args([
            "--socket",
            &socket_arg(socket),
            "search",
            "--json",
            "--",
            source,
        ])
        .output()
        .expect("the freally binary ran");
    let code = out.status.code();
    assert!(
        code == Some(0) || code == Some(1),
        "`{source}`: freally ended {code:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "`{source}`: not JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    });
    let mut rows = Rows::new();
    for hit in doc["hits"].as_array().expect("hits") {
        let lens = hit["lens"].as_str().expect("a lens").to_string();
        let path = hit["path"].as_str().expect("a path").to_string();
        rows.entry(lens).or_default().push(path);
    }
    rows
}

#[test]
fn the_command_line_and_the_app_return_the_same_rows_for_the_same_query() {
    let tmp = tempdir().unwrap();
    let files = tmp.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    let landed = fixture(&files);
    let index_root = tmp.path().join("index");
    let socket = scratch_socket(tmp.path());

    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let socket_for_daemon = socket.clone();
    let daemon = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(freally_indexd::installed::run_with(
            Some(index_root),
            Some(socket_for_daemon),
            move || {
                let _ = ready_tx.send(());
            },
            async move {
                let _ = stop_rx.await;
            },
        ))
        .map_err(|e| e.to_string())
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
        let mut stream = c.notifications();
        let _: serde_json::Value = c
            .call(
                "folders.add",
                serde_json::json!({
                    "id": "build-12-parity",
                    "path": files.to_string_lossy(),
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
            let state: IndexState = c.call("index.state", serde_json::json!({})).await.unwrap();
            if state.files_total >= landed {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the scan never landed: {state:?}"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        for (source, must_find) in TABLE {
            let app = as_the_app(&c, &mut stream, source).await;
            // The binary is waited for here: the indexer runs on its own thread and runtime.
            let cli = as_the_command_line(&socket, source);
            assert_eq!(
                cli, app,
                "`{source}`: the command line and the app disagree"
            );
            if *must_find {
                assert!(
                    app.values().any(|rows| !rows.is_empty()),
                    "`{source}` found nothing, so its agreement proves nothing"
                );
            }
        }

        // Natural sort, which once differed: file1, file2, file10, never file1, file10, file2.
        let app = as_the_app(&c, &mut stream, "srcfx-file*.txt").await;
        let names: Vec<String> = app["filename"]
            .iter()
            .filter_map(|p| {
                Path::new(p)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
            })
            .filter(|n| n != "srcfx-file3.txt")
            .collect();
        assert_eq!(
            names,
            ["srcfx-file1.txt", "srcfx-file2.txt", "srcfx-file10.txt"]
        );
    });

    let _ = stop_tx.send(());
    daemon.join().unwrap().unwrap();
}
