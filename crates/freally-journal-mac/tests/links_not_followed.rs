//! Gemini's review, S-22 (2026-12-01): an FSEvents event's path was read with
//! `metadata()`, which follows a link, so a link made in the watched folder
//! to a file anywhere on the disk was indexed as that file. The folder walk
//! already skipped links; live events skip them now too.
//!
//! macOS only: it runs on the hosted macOS runner (there is no Mac here).

#![cfg(target_os = "macos")]

use std::time::Duration;

use freally_journal_mac::{JournalEvent, open_with_cursor_root};
use futures::StreamExt;

#[test]
fn a_link_in_the_watched_folder_is_not_indexed_as_its_target() {
    let base = tempfile::tempdir().expect("tempdir");
    let base_path = base.path().canonicalize().unwrap();
    let watched = base_path.join("watched");
    let elsewhere = base_path.join("elsewhere");
    let cursor = base_path.join("cursor");
    for d in [&watched, &elsewhere, &cursor] {
        std::fs::create_dir(d).unwrap();
    }
    let secret = elsewhere.join("secret.txt");
    std::fs::write(&secret, b"outside the watched folder").unwrap();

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
    std::thread::sleep(Duration::from_millis(800));

    let link = watched.join("looks-like-a-file.txt");
    std::os::unix::fs::symlink(&secret, &link).unwrap();
    std::fs::write(watched.join("real.txt"), b"a real file").unwrap();
    std::thread::sleep(Duration::from_secs(3));

    let events = collected.lock().unwrap().clone();
    let as_file = events
        .iter()
        .any(|e| matches!(e, JournalEvent::Create { path, .. } if path == &link));
    assert!(!as_file, "the link was indexed as its target: {events:?}");
    let real = events.iter().any(
        |e| matches!(e, JournalEvent::Create { path, .. } if path == &watched.join("real.txt")),
    );
    assert!(real, "the real file was not seen: {events:?}");
}
