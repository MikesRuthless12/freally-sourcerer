//! Build 12 (TASK-065A): the bookmarks kept in the app, from the command line. `freally bookmark
//! list` prints each as `name<TAB>query`; `freally search --bookmark <name>` runs one, and a name
//! that is not there is refused naming the ones that are; `save` and `delete` are the app's, and
//! say so with an error, never seeming to work (until Build 12 all three printed a note and ended
//! as if they had).
//!
//! The binary is run with its app-data folder pointed at a scratch one holding the app's own
//! `bookmarks.json`, so a person's bookmarks are never read.

use std::path::Path;
use std::process::{Command, Output};

const APP_IDENTIFIER: &str = "com.freallyproducts.sourcerer";

/// The `freally` binary with its app data in `home`: every system's variable for it pointed
/// there, and no indexer it could reach.
fn freally(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_freally"))
        .args(args)
        .args([
            "--socket",
            if cfg!(windows) {
                r"\\.\pipe\freally-build-12-nobody"
            } else {
                "/nonexistent/freally-build-12.sock"
            },
        ])
        .env("APPDATA", home)
        .env("XDG_DATA_HOME", home)
        .env("HOME", home)
        .output()
        .expect("the freally binary ran")
}

/// A scratch app-data folder holding `bookmarks` as the app writes them.
fn with_bookmarks(bookmarks: serde_json::Value) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let dirs = [
        home.path().join(APP_IDENTIFIER),
        home.path()
            .join("Library")
            .join("Application Support")
            .join(APP_IDENTIFIER),
    ];
    for dir in dirs {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bookmarks.json"), bookmarks.to_string()).unwrap();
    }
    home
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn list_prints_each_bookmark_kept_in_the_app() {
    let home = with_bookmarks(serde_json::json!([
        { "id": "1", "name": "Reports", "query": "report ext:pdf", "created_ms": 1 },
        { "id": "2", "name": "Loops", "query": "loop audio:", "created_ms": 2, "filters": ["audio"] },
    ]));
    let out = freally(home.path(), &["bookmark", "list"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "Reports\treport ext:pdf\nLoops\tloop audio:\n"
    );
}

#[test]
fn with_no_bookmarks_list_prints_nothing_and_says_so_by_its_code() {
    let home = tempfile::tempdir().unwrap();
    let out = freally(home.path(), &["bookmark", "list"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
}

#[test]
fn save_and_delete_are_the_apps_and_end_with_an_error() {
    let home = with_bookmarks(serde_json::json!([]));
    for args in [
        &["bookmark", "save", "x", "y"][..],
        &["bookmark", "delete", "x"][..],
    ] {
        let out = freally(home.path(), args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(
            stderr(&out).contains("in the app"),
            "{args:?}: {}",
            stderr(&out)
        );
    }
}

#[test]
fn a_bookmark_not_there_is_refused_naming_the_ones_that_are() {
    let home = with_bookmarks(serde_json::json!([
        { "id": "1", "name": "Reports", "query": "report", "created_ms": 1 },
    ]));
    let out = freally(home.path(), &["search", "--bookmark", "Missing"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("Reports"), "{}", stderr(&out));
}

#[test]
fn a_bookmark_found_is_searched_for_its_query() {
    // Found, it reaches for the indexer, which this test leaves unreachable: the error is the
    // connection's, never the bookmark's.
    let home = with_bookmarks(serde_json::json!([
        { "id": "1", "name": "Reports", "query": "report", "created_ms": 1 },
    ]));
    let out = freally(home.path(), &["search", "--bookmark", "reports"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("freally-indexd"), "{}", stderr(&out));
    assert!(!stderr(&out).contains("no bookmark"), "{}", stderr(&out));
}

#[test]
fn search_needs_a_query_or_a_bookmark_but_not_both() {
    let home = tempfile::tempdir().unwrap();
    let neither = freally(home.path(), &["search"]);
    assert_eq!(neither.status.code(), Some(2));
    let both = freally(home.path(), &["search", "--bookmark", "Reports", "report"]);
    assert_eq!(both.status.code(), Some(2));
}

/// Build 12 (TASK-064): `freally tui` reads keys from a terminal and draws on one; without one (a
/// pipe, a script) it says so and ends with an error, never drawing into a file.
#[test]
fn the_terminal_interface_without_a_terminal_says_so() {
    let home = tempfile::tempdir().unwrap();
    let out = freally(home.path(), &["tui"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("needs a terminal"),
        "{}",
        stderr(&out)
    );
    assert_eq!(stdout(&out), "", "nothing on standard output");
}
