//! Gemini's review, S-5 (2026-12-01): with fanotify, the subscriber marks the
//! whole filesystem the root is on (`FAN_MARK_FILESYSTEM`) and passed on every
//! event it saw, so a watched folder indexed `/etc`, `/root` and other
//! people's homes. Only what happens under the root may come out: a file
//! written beside it, nothing; moved in, a create; moved out, a delete.
//!
//! With root's rights (fanotify) this is the real test; without them the
//! subscriber falls back to inotify, which watches the root only, and the
//! test still holds.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::time::Duration;

use freally_journal_lin::{JournalEvent, open_with_cursor_root};
use futures::StreamExt;

fn paths(ev: &JournalEvent) -> Vec<PathBuf> {
    match ev {
        JournalEvent::Create { path, .. }
        | JournalEvent::Modify { path, .. }
        | JournalEvent::Delete { path }
        | JournalEvent::AttrChange { path, .. } => vec![path.clone()],
        JournalEvent::Rename { old_path, new_path } => vec![old_path.clone(), new_path.clone()],
    }
}

#[test]
fn nothing_outside_the_watched_root_comes_out() {
    let base = tempfile::tempdir().expect("tempdir");
    let base_path = base.path().canonicalize().unwrap();
    let watched = base_path.join("watched");
    let beside = base_path.join("beside");
    let cursor = base_path.join("cursor");
    for d in [&watched, &beside, &cursor] {
        std::fs::create_dir(d).unwrap();
    }

    let subscriber = match open_with_cursor_root(&watched, &cursor) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("skipping: open() failed: {e}");
            return;
        }
    };
    let collected = std::sync::Arc::new(std::sync::Mutex::new(Vec::<JournalEvent>::new()));
    let collector = collected.clone();
    let _drain = std::thread::spawn(move || {
        let mut stream = Box::pin(subscriber.subscribe());
        futures::executor::block_on(async move {
            while let Some(ev) = stream.next().await {
                collector.lock().unwrap().push(ev);
            }
        });
    });
    std::thread::sleep(Duration::from_millis(500));

    std::fs::write(beside.join("private.txt"), b"not watched").unwrap();
    std::fs::write(beside.join("incoming.txt"), b"moves in").unwrap();
    std::fs::write(watched.join("kept.txt"), b"watched").unwrap();
    std::fs::write(watched.join("leaving.txt"), b"moves out").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    std::fs::rename(beside.join("incoming.txt"), watched.join("incoming.txt")).unwrap();
    std::fs::rename(watched.join("leaving.txt"), beside.join("leaving.txt")).unwrap();
    std::fs::write(beside.join("private.txt"), b"changed, still not watched").unwrap();
    std::thread::sleep(Duration::from_millis(1500));

    let events = collected.lock().unwrap().clone();
    let outside: Vec<&JournalEvent> = events
        .iter()
        .filter(|e| paths(e).iter().any(|p| !p.starts_with(&watched)))
        .collect();
    assert!(outside.is_empty(), "events outside the root: {outside:?}");

    let created = |name: &str| {
        events
            .iter()
            .any(|e| matches!(e, JournalEvent::Create { path, .. } if path == &watched.join(name)))
    };
    let deleted = |name: &str| {
        events
            .iter()
            .any(|e| matches!(e, JournalEvent::Delete { path } if path == &watched.join(name)))
    };
    assert!(created("kept.txt"), "{events:?}");
    assert!(created("incoming.txt"), "moved in: {events:?}");
    assert!(deleted("leaving.txt"), "moved out: {events:?}");
}
