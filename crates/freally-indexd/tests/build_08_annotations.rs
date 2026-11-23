//! Build 8 (TASK-044 to TASK-046) over the wire: the app tags files, writes
//! a note, gathers them into collections through the indexer, and a search
//! finds them, as `query.run` answers the app.

use std::time::{Duration, Instant};

use freally_rpc::{
    Client, ClientHandle, IndexState, LensId, QueryBatch, QueryRunHandle, SocketPath,
};
use serde_json::{Value, json};
use tempfile::tempdir;

fn scratch_socket(dir: &std::path::Path, tag: &str) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-annotations-{tag}-{}",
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
fn tags_notes_and_collections_over_the_wire() {
    let files = tempdir().unwrap();
    for name in ["alpha.txt", "beta.txt", "gamma.txt"] {
        std::fs::write(files.path().join(name), b"x").unwrap();
    }
    let path = |name: &str| files.path().join(name).to_string_lossy().into_owned();
    let tmp = tempdir().unwrap();
    let index_root = tmp.path().join("index");
    let socket = scratch_socket(tmp.path(), "own");
    let (stop_tx, daemon) = start(index_root, socket.clone(), false);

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
                    "id": "wizard-annotations",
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
                "annotations.tags",
                json!({ "paths": [path("alpha.txt"), path("beta.txt")], "add": ["Work"], "remove": [] }),
            )
            .await
            .expect("annotations.tags");
        let _: Value = c
            .call(
                "annotations.note",
                json!({ "path": path("gamma.txt"), "note": "Call the bank on Monday." }),
            )
            .await
            .expect("annotations.note");
        let _: Value = c
            .call(
                "collections.add",
                json!({ "name": "Taxes", "paths": [path("alpha.txt"), path("gamma.txt")] }),
            )
            .await
            .expect("collections.add");

        let got: Value = c
            .call("annotations.get", json!({ "paths": [path("alpha.txt")] }))
            .await
            .expect("annotations.get");
        assert_eq!(got["files"][0]["tags"], json!(["Work"]));
        assert_eq!(got["files"][0]["collections"], json!(["Taxes"]));
        assert_eq!(got["tags"], json!([{ "tag": "Work", "count": 2 }]));
        assert_eq!(got["collections"], json!([{ "name": "Taxes", "count": 2 }]));

        assert_eq!(found(&c, &mut stream, "tag:work").await, ["alpha.txt", "beta.txt"]);
        assert_eq!(found(&c, &mut stream, "note:bank").await, ["gamma.txt"]);
        assert_eq!(found(&c, &mut stream, "collection:taxes").await, ["alpha.txt", "gamma.txt"]);

        let _: Value = c
            .call("collections.rename", json!({ "from": "Taxes", "to": "Filed" }))
            .await
            .expect("collections.rename");
        let _: Value = c
            .call("collections.remove", json!({ "name": "Filed", "paths": [path("alpha.txt")] }))
            .await
            .expect("collections.remove");
        assert_eq!(found(&c, &mut stream, "collection:filed").await, ["gamma.txt"]);
        let _: Value = c
            .call("collections.delete", json!({ "name": "Filed" }))
            .await
            .expect("collections.delete");
        let got: Value = c.call("annotations.get", json!({ "paths": [] })).await.unwrap();
        assert_eq!(got["collections"], json!([]));

        // What cannot be a tag is refused, and nothing is changed.
        let bad: Result<Value, _> = c
            .call("annotations.tags", json!({ "paths": [path("alpha.txt")], "add": ["  "], "remove": [] }))
            .await;
        assert!(bad.is_err());
        assert_eq!(found(&c, &mut stream, "tag:work").await, ["alpha.txt", "beta.txt"]);
    });

    let _ = stop_tx.send(());
    daemon
        .join()
        .expect("daemon thread panicked")
        .expect("the daemon returned an error on shutdown");
}

/// Tags and notes are one person's: a shared multi-user daemon (Windows'
/// machine-wide service) keeps none, and says why, as it refuses the undo
/// journal.
#[test]
fn a_shared_daemon_keeps_no_tags_and_says_why() {
    let tmp = tempdir().unwrap();
    let socket = scratch_socket(tmp.path(), "shared");
    let (stop_tx, daemon) = start(tmp.path().join("index"), socket.clone(), true);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        for (method, params) in [
            ("annotations.get", json!({ "paths": [] })),
            (
                "annotations.tags",
                json!({ "paths": ["/x"], "add": ["work"] }),
            ),
            (
                "collections.add",
                json!({ "name": "Keep", "paths": ["/x"] }),
            ),
        ] {
            let err = c.call::<_, Value>(method, params).await.unwrap_err();
            assert!(
                err.to_string().contains("shared multi-user"),
                "{method}: {err}"
            );
        }
    });
    let _ = stop_tx.send(());
    daemon.join().expect("daemon thread panicked").unwrap();
}

// ── TASK-047: what a person gave their files survives everything that already
// exists. They are the one thing the app cannot rebuild from the disk.

/// A daemon on `root` with three files indexed under `files`, a socket of
/// its own, and a client; the files tagged, one noted, two collected.
struct Annotated {
    files: tempfile::TempDir,
}

impl Annotated {
    fn new() -> Self {
        let files = tempdir().unwrap();
        for name in ["alpha.txt", "beta.txt", "gamma.txt"] {
            std::fs::write(files.path().join(name), b"x").unwrap();
        }
        Self { files }
    }

    fn path(&self, name: &str) -> String {
        self.files.path().join(name).to_string_lossy().into_owned()
    }

    /// Add the folder, wait for its files, then tag, note and collect them.
    async fn give(&self, c: &ClientHandle) {
        let _: Value = c
            .call(
                "folders.add",
                json!({
                    "id": "survival",
                    "path": self.files.path().to_string_lossy(),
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
                "annotations.tags",
                json!({ "paths": [self.path("alpha.txt"), self.path("beta.txt")], "add": ["Keep"] }),
            )
            .await
            .unwrap();
        let _: Value = c
            .call(
                "annotations.note",
                json!({ "path": self.path("gamma.txt"), "note": "Do not lose this." }),
            )
            .await
            .unwrap();
        let _: Value = c
            .call(
                "collections.add",
                json!({ "name": "Archive", "paths": [self.path("alpha.txt"), self.path("gamma.txt")] }),
            )
            .await
            .unwrap();
    }

    /// Every tag, note and collection is still found.
    async fn still_there(&self, c: &ClientHandle, stream: &mut freally_rpc::NotificationStream) {
        assert_eq!(
            found(c, stream, "tag:keep").await,
            ["alpha.txt", "beta.txt"]
        );
        assert_eq!(found(c, stream, "note:lose").await, ["gamma.txt"]);
        assert_eq!(
            found(c, stream, "collection:archive").await,
            ["alpha.txt", "gamma.txt"]
        );
    }
}

/// Run `between` (with a client) after giving the files their annotations,
/// on one daemon, then check they are all still found.
fn survives(tag: &str, method: &'static str) {
    let a = Annotated::new();
    let tmp = tempdir().unwrap();
    let socket = scratch_socket(tmp.path(), tag);
    let (stop_tx, daemon) = start(tmp.path().join("index"), socket.clone(), false);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        let mut stream = c.notifications();
        a.give(&c).await;
        let _: Value = c.call(method, json!({})).await.expect(method);
        // A rebuild rescans in the background: let it land before asking.
        tokio::time::sleep(Duration::from_millis(500)).await;
        a.still_there(&c, &mut stream).await;
    });
    let _ = stop_tx.send(());
    daemon.join().expect("daemon thread panicked").unwrap();
}

#[test]
fn force_rebuild_index_keeps_every_tag_note_and_collection() {
    survives("rebuild", "index.rebuild");
}

#[test]
fn verify_keeps_every_tag_note_and_collection() {
    survives("verify", "index.verify");
}

#[test]
fn compact_keeps_every_tag_note_and_collection() {
    survives("compact", "index.compact");
}

/// A restart: one daemon gives the files their annotations and stops; a
/// second, on the same index, still finds every one.
#[test]
fn a_restart_keeps_every_tag_note_and_collection() {
    let a = Annotated::new();
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("index");
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let first = scratch_socket(tmp.path(), "restart-1");
    let (stop_tx, daemon) = start(root.clone(), first.clone(), false);
    rt.block_on(async {
        let c = connect(&first).await;
        a.give(&c).await;
    });
    let _ = stop_tx.send(());
    daemon.join().expect("daemon thread panicked").unwrap();

    let second = scratch_socket(tmp.path(), "restart-2");
    let (stop_tx, daemon) = start(root, second.clone(), false);
    rt.block_on(async {
        let c = connect(&second).await;
        let mut stream = c.notifications();
        a.still_there(&c, &mut stream).await;
    });
    let _ = stop_tx.send(());
    daemon.join().expect("daemon thread panicked").unwrap();
}
