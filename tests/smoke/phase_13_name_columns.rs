//! The name index answers `ext:` / `size:` / `date:` / `attrib:` from
//! its own columns instead of hydrating every survivor out of SQLite.
//!
//! That is a speed change wearing a correctness risk. Those four
//! predicates now have **two** implementations — `eval_name` reading the
//! index columns and `eval_modifier` reading the hydrated `FileRow` —
//! and on a query made only of them the hydrated pass never runs at all.
//! If the columns drift from the store, the query does not fail: it
//! quietly returns the wrong files.
//!
//! So every test here pins one of two things:
//!
//! * the two implementations agree — the same predicate answered through
//!   the column path and through a spelling that forces hydration gives
//!   the same rows; and
//! * the columns stay current — a modify or an attribute change updates
//!   them, because nothing else will.

use std::path::PathBuf;

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, execute, parse};
use tempfile::tempdir;

const JAN_2024: i128 = 1_704_067_200 * 1_000_000_000;
const JAN_2020: i128 = 1_577_836_800 * 1_000_000_000;
/// The portable "is a directory" bit the journal subscribers project.
const DIR: u32 = freally_index::ATTR_DIRECTORY as u32;

fn create(path: &str, size: u64, mtime_ns: i128, attrs: u32) -> JournalEvent {
    JournalEvent::Create {
        path: PathBuf::from(path),
        size,
        mtime_ns,
        ctime_ns: mtime_ns,
        attrs,
    }
}

fn fixture() -> std::sync::Arc<Index> {
    let dir = tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        create("/synth/a/small.json", 100, JAN_2024, 0),
        create("/synth/a/large.json", 5_000_000, JAN_2024, 0),
        create("/synth/a/old.json", 100, JAN_2020, 0),
        create("/synth/a/notes.txt", 100, JAN_2024, 0),
        create("/synth/a/archive.json.backup", 100, JAN_2024, 0),
        // A dotfile: `Path::extension()` says it has none, so `ext:`
        // must not match it on the text after the dot.
        create("/synth/a/.jsonrc", 100, JAN_2024, 0),
        create("/synth/a/folder", 0, JAN_2024, DIR),
    ])
    .unwrap();
    idx.commit().unwrap();
    std::mem::forget(dir);
    idx
}

fn names(idx: &Index, q: &str) -> Vec<String> {
    let parsed = parse(q).expect("query parses");
    let rs = execute(idx, &parsed, ExecOpts::default()).expect("execute");
    let mut out: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    out.sort();
    out
}

/// The same answer, forced through the hydrated evaluator.
///
/// `path:/synth/` is true of every row in the fixture and can only be
/// decided from a `FileRow`, so adding it changes nothing about *which*
/// rows match while guaranteeing the post-hydration pass runs and
/// re-tests the whole predicate.
fn names_hydrated(idx: &Index, q: &str) -> Vec<String> {
    names(idx, &format!("{q} path:/synth/"))
}

fn agree(idx: &Index, q: &str, want: &[&str]) {
    let want: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    assert_eq!(names(idx, q), want, "column path answered {q} wrong");
    assert_eq!(
        names_hydrated(idx, q),
        want,
        "hydrated path disagrees with the column path on {q}"
    );
}

#[test]
fn ext_reads_the_extension_column_not_the_text_after_the_last_dot() {
    let idx = fixture();
    // `archive.json.backup`'s extension is `backup`, and `.jsonrc` has
    // no extension at all — both would match a naive "text after the
    // last dot" test, and neither is a json file.
    agree(&idx, "ext:json", &["large.json", "old.json", "small.json"]);
}

#[test]
fn size_is_answered_from_the_size_column() {
    let idx = fixture();
    agree(&idx, "size:>1mb", &["large.json"]);
}

#[test]
fn date_is_answered_from_the_mtime_column() {
    let idx = fixture();
    agree(&idx, "date:<2021-01-01", &["old.json"]);
}

#[test]
fn attrib_is_answered_from_the_attribute_column() {
    let idx = fixture();
    agree(&idx, "attrib:d", &["folder"]);
}

#[test]
fn a_negated_column_predicate_is_decided_rather_than_waved_through() {
    // `!size:>1mb` used to be undecidable on the name side, so every row
    // reached hydration. It is decidable now — and a negation is exactly
    // where "let it through and re-test later" turns into a wrong answer
    // if the later pass no longer runs.
    let idx = fixture();
    agree(&idx, "ext:json !size:>1mb", &["old.json", "small.json"]);
}

#[test]
fn a_modify_refreshes_the_cached_columns() {
    // The name index keeps its row when only the size changes — the
    // filename is the same — so nothing re-upserts it. Without an
    // explicit column refresh it would answer `size:` from whatever the
    // file was when it was first indexed, forever.
    let idx = fixture();
    assert_eq!(names(&idx, "size:>1mb"), vec!["large.json".to_string()]);

    idx.apply(&[JournalEvent::Modify {
        path: PathBuf::from("/synth/a/small.json"),
        size: 9_000_000,
        mtime_ns: JAN_2024,
        attrs: 0,
    }])
    .unwrap();
    idx.commit().unwrap();

    agree(&idx, "size:>1mb", &["large.json", "small.json"]);
}

#[test]
fn an_attribute_change_refreshes_the_cached_columns() {
    let idx = fixture();
    assert_eq!(names(&idx, "attrib:d"), vec!["folder".to_string()]);

    idx.apply(&[JournalEvent::AttrChange {
        path: PathBuf::from("/synth/a/notes.txt"),
        attrs: DIR,
    }])
    .unwrap();
    idx.commit().unwrap();

    agree(&idx, "attrib:d", &["folder", "notes.txt"]);
}

#[test]
fn a_rename_carries_the_columns_to_the_new_row() {
    // Rename tombstones the old row and appends a fresh one, so the
    // columns travel with the `FileRow` rather than being patched. The
    // renamed file is still five megabytes.
    let idx = fixture();
    idx.apply(&[JournalEvent::Rename {
        old_path: PathBuf::from("/synth/a/large.json"),
        new_path: PathBuf::from("/synth/a/renamed.json"),
    }])
    .unwrap();
    idx.commit().unwrap();

    agree(&idx, "size:>1mb", &["renamed.json"]);
}

#[test]
fn a_multi_extension_filter_is_answered_by_scanning_the_extension_column() {
    // Everything's Audio and Compressed filters are unions of dozens of
    // extensions. A union cannot seed the trigram index — seeding on one
    // arm drops the other arms' matches — so before the column scan this
    // walked every row in the index through the per-row evaluator.
    //
    // The scan must return *exactly* what that walk returned. Asserting on
    // the rows rather than on the time: a faster wrong answer is the only
    // way this change can fail, and it would fail silently.
    let idx = fixture();

    // `json;txt` is a union, so it takes the scan path; each half alone
    // seeds the trigram index and takes the ordinary one. The union of the
    // two single-extension answers is what the scan has to reproduce.
    let mut want: Vec<String> = names(&idx, "ext:json");
    want.extend(names(&idx, "ext:txt"));
    want.sort();

    assert_eq!(names(&idx, "ext:json;txt"), want);

    // And the quick filter that expands to a much larger union agrees
    // with the explicit `ext:` spelling of the same set.
    assert_eq!(
        names(&idx, "document:"),
        names(&idx, "ext:json;txt;md;csv;pdf;docx"),
        "the quick filter and the extension list it expands to disagree"
    );
}

#[test]
fn an_extension_no_indexed_file_has_returns_nothing_rather_than_everything() {
    // The scan resolves each needle to an interned id. A needle that was
    // never interned has no id, and the bug to guard against is treating
    // "no ids matched" as "no filter" — which would return the whole
    // index instead of nothing.
    let idx = fixture();
    assert!(names(&idx, "ext:nosuchext").is_empty());
    // A union where only one arm exists returns that arm, not both.
    assert_eq!(names(&idx, "ext:nosuchext;txt"), names(&idx, "ext:txt"));
}
