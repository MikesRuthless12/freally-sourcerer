//! Build 9 (v0.29.0) smoke — `snapshot:` (TASK-051), answered from the
//! snapshots kept beside the index (`Index::snapshots`):
//!
//!   1. `snapshot:"name"` finds the files the snapshot holds that the
//!      index still has, in any case, with the rest of the search;
//!   2. a name with no snapshot finds nothing;
//!   3. `--strict-everything` refuses it by name: it is not Everything's;
//!   4. with nothing after it, it is a half-typed search, refused.

use std::path::PathBuf;

use freally_index::{Index, SnapshotFile, SnapshotInfo};
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, ParseError, ParseOpts, execute, parse, parse_with};

fn file(path: &str) -> JournalEvent {
    JournalEvent::Create {
        path: PathBuf::from(path),
        size: 10,
        mtime_ns: 0,
        ctime_ns: 0,
        attrs: 0,
    }
}

/// An index of three files and a snapshot that held two of them and one
/// gone since; the names `src` finds, sorted.
fn names(src: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        file("/vault/report-final.pdf"),
        file("/vault/budget.xlsx"),
        file("/vault/holiday.jpg"),
    ])
    .unwrap();
    idx.commit().unwrap();
    let held = |path: &str| SnapshotFile {
        path: path.into(),
        size: 10,
        mtime_ns: 0,
    };
    idx.snapshots()
        .save(
            &SnapshotInfo {
                name: "Before cleanup".into(),
                source: "/vault".into(),
                filter: String::new(),
                taken_ms: 1,
                count: 0,
                request: serde_json::Value::Null,
            },
            &[
                held("/vault/report-final.pdf"),
                held("/vault/budget.xlsx"),
                held("/vault/deleted-since.doc"),
            ],
        )
        .unwrap();
    let q = parse(src).unwrap();
    let mut out: Vec<String> = execute(&idx, &q, ExecOpts::default())
        .unwrap()
        .collect()
        .into_iter()
        .map(|r| r.name)
        .collect();
    out.sort();
    out
}

#[test]
fn snapshot_finds_the_files_it_holds_that_still_exist() {
    assert_eq!(
        names(r#"snapshot:"before cleanup""#),
        ["budget.xlsx", "report-final.pdf"]
    );
    assert_eq!(
        names(r#"snapshot:"Before cleanup" ext:pdf"#),
        ["report-final.pdf"]
    );
    assert_eq!(names(r#"!snapshot:"before cleanup""#), ["holiday.jpg"]);
}

#[test]
fn a_name_with_no_snapshot_finds_nothing() {
    assert!(names("snapshot:never-taken").is_empty());
}

#[test]
fn strict_everything_refuses_snapshot_by_name() {
    let err = parse_with(r#"snapshot:"before cleanup""#, ParseOpts::strict()).unwrap_err();
    assert!(
        matches!(err, ParseError::StrictEverythingViolation { .. }),
        "{err:?}"
    );
}

#[test]
fn snapshot_with_nothing_after_it_is_refused() {
    let err = parse("snapshot:").unwrap_err();
    assert!(
        matches!(err, ParseError::InvalidModifierValue { .. }),
        "{err:?}"
    );
}
