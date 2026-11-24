//! Build 13 (TASK-069) over the wire: catalogue management. A catalogue is renamed, and keeps the
//! name; its totals say what it holds; one whose drive is not plugged in is forgotten, its rows
//! leaving the index and the catalogue the list; a plugged-in one is refused, and so is any
//! forgetting on a daemon every user of the machine shares.
//!
//! The scratch index is seeded before the daemon starts: a catalogue the registry remembers as
//! unplugged (`catalogs.json`), and two rows stamped with its volume, as a drive indexed then
//! unplugged leaves them.

use std::path::{Path, PathBuf};
use std::time::Duration;

use freally_journal::JournalEvent;
use freally_rpc::{CatalogInfo, Client, ClientHandle, SocketPath};
use serde_json::{Value, json};
use tempfile::tempdir;

const GONE: &str = "dev-build-13-gone";

fn scratch_socket(dir: &Path, tag: &str) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-catalogs-{tag}-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join(format!("{tag}.sock")))
    }
}

/// An index under `root` holding two files of an unplugged drive, and a registry remembering it.
fn seed(root: &Path) {
    let drive = root.join("gone-drive");
    {
        let index = freally_index::Index::open(root).unwrap();
        index.set_volume_map(freally_index::VolumeMap::new([(
            drive.clone(),
            GONE.to_string(),
        )]));
        let create = |path: PathBuf, size: u64| JournalEvent::Create {
            path,
            size,
            mtime_ns: 1,
            ctime_ns: 0,
            attrs: 0,
        };
        index
            .apply(&[
                create(drive.join("a.jpg"), 100),
                create(drive.join("b.jpg"), 23),
            ])
            .unwrap();
        index.commit().unwrap();
    }
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(
        config.join("catalogs.json"),
        json!({ "catalogs": { GONE: {
            "id": GONE, "name": "Old stick", "mount_point": drive.to_string_lossy(),
            "fs_kind": "exfat", "first_seen_ms": 1, "last_seen_ms": 2, "online": false,
        }}})
        .to_string(),
    )
    .unwrap();
}

/// A daemon on the seeded scratch index; stopped by sending on the returned channel.
fn start(
    root: PathBuf,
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
                index_root: Some(root),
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

async fn list(c: &ClientHandle) -> Vec<CatalogInfo> {
    c.call("catalogs.list", Value::Null).await.unwrap()
}

#[test]
fn a_catalogue_is_renamed_counted_and_forgotten_only_when_unplugged() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("index");
    seed(&root);
    let socket = scratch_socket(tmp.path(), "manage");
    let (stop, daemon) = start(root, socket.clone(), false);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        let gone = list(&c)
            .await
            .into_iter()
            .find(|k| k.id == GONE)
            .expect("seeded");
        assert!(!gone.online);

        // Renamed, and the name kept.
        let _: Value = c
            .call(
                "catalogs.rename",
                json!({ "id": GONE, "name": "Camera card" }),
            )
            .await
            .unwrap();
        let named = list(&c).await.into_iter().find(|k| k.id == GONE).unwrap();
        assert_eq!(named.name, "Camera card");
        let refused: Result<Value, _> = c
            .call("catalogs.rename", json!({ "id": GONE, "name": "  " }))
            .await;
        assert!(refused.is_err(), "an empty name");

        // Its totals: what forgetting it would take.
        let stats: Value = c
            .call("catalogs.stats", json!({ "id": GONE }))
            .await
            .unwrap();
        assert_eq!(stats, json!({ "files": 2, "bytes": 123 }));

        // A plugged-in drive is refused (the machine's own system drive, as the daemon sees it).
        if let Some(online) = list(&c).await.into_iter().find(|k| k.online) {
            let refused: Result<Value, _> =
                c.call("catalogs.forget", json!({ "id": online.id })).await;
            let err = refused.unwrap_err().to_string();
            assert!(err.contains("plugged in"), "{err}");
        }

        // The unplugged one forgotten: its rows gone, and it is off the list.
        let done: Value = c
            .call("catalogs.forget", json!({ "id": GONE }))
            .await
            .unwrap();
        assert_eq!(done, json!({ "forgotten": 2 }));
        assert!(list(&c).await.iter().all(|k| k.id != GONE));
        let again: Result<Value, _> = c.call("catalogs.stats", json!({ "id": GONE })).await;
        assert!(again.is_err(), "no catalogue any more");
    });
    let _ = stop.send(());
    daemon.join().unwrap().unwrap();
}

#[test]
fn a_daemon_every_user_shares_forgets_no_catalogue() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("index");
    seed(&root);
    let socket = scratch_socket(tmp.path(), "shared");
    let (stop, daemon) = start(root, socket.clone(), true);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let c = connect(&socket).await;
        let refused: Result<Value, _> = c.call("catalogs.forget", json!({ "id": GONE })).await;
        assert!(refused.is_err());
        let stats: Value = c
            .call("catalogs.stats", json!({ "id": GONE }))
            .await
            .unwrap();
        assert_eq!(stats["files"], 2, "nothing forgotten");
    });
    let _ = stop.send(());
    daemon.join().unwrap().unwrap();
}
