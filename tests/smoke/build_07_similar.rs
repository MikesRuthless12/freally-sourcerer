//! Build 7 (v0.27.0) smoke — the similarity lens connected (TASK-040).
//!
//! `similar:` answered from the index's own names (`NameSimilarity`):
//!
//!   1. a typo, a suffix bump and a prefix change all find the name;
//!   2. best first: the closest name heads the list;
//!   3. a name with nothing in common is never offered;
//!   4. the rest of the search still narrows (`ext:`).

use std::path::PathBuf;

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, Lenses, NameSimilarity, execute_with_lenses, parse};

fn file(path: &str) -> JournalEvent {
    JournalEvent::Create {
        path: PathBuf::from(path),
        size: 10,
        mtime_ns: 0,
        ctime_ns: 0,
        attrs: 0,
    }
}

fn names(src: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        file("/vault/report-final.pdf"),
        file("/vault/report-final-v2.pdf"),
        file("/vault/weekly-report-final.docx"),
        file("/vault/budget.xlsx"),
        file("/vault/holiday.jpg"),
    ])
    .unwrap();
    idx.commit().unwrap();
    let q = parse(src).unwrap();
    let similar = NameSimilarity(&idx);
    let lenses = Lenses {
        similarity: Some(&similar),
        ..Lenses::default()
    };
    let rs = execute_with_lenses(&idx, lenses, &q, ExecOpts::default()).unwrap();
    rs.collect().into_iter().map(|r| r.name).collect()
}

#[test]
fn a_typo_a_suffix_and_a_prefix_all_find_the_name() {
    let found = names("similar:report-fnial");
    for want in [
        "report-final.pdf",
        "report-final-v2.pdf",
        "weekly-report-final.docx",
    ] {
        assert!(found.contains(&want.to_string()), "{want} not in {found:?}");
    }
}

#[test]
fn the_closest_name_comes_first_and_strangers_never() {
    let found = names("similar:report-final");
    assert_eq!(found.first().map(String::as_str), Some("report-final.pdf"));
    assert!(
        !found
            .iter()
            .any(|n| n == "budget.xlsx" || n == "holiday.jpg"),
        "{found:?}"
    );
}

#[test]
fn the_rest_of_the_search_still_narrows() {
    assert_eq!(
        names("similar:report-fnial ext:docx"),
        vec!["weekly-report-final.docx".to_string()]
    );
}

/// `similar:` ranks names near one word; the `dupe:` family groups the
/// whole result. Asked together they are refused with a typed error
/// (found 2026-11-22: the similarity route skipped the dupe family's
/// strip, so every row reached a debug assertion, and in a release
/// build silently matched nothing).
#[test]
fn similar_and_dupe_together_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        file("/vault/report-final.pdf"),
        file("/vault/report-final-v2.pdf"),
    ])
    .unwrap();
    idx.commit().unwrap();
    let similar = NameSimilarity(&idx);
    let lenses = Lenses {
        similarity: Some(&similar),
        ..Lenses::default()
    };
    for src in [
        "similar:report-final dupe:",
        "similar:report-final size-dupe:",
    ] {
        let q = parse(src).unwrap();
        let err = execute_with_lenses(&idx, lenses, &q, ExecOpts::default()).unwrap_err();
        assert!(
            matches!(err, freally_query::QueryError::DupeWithSimilar),
            "{src}: {err:?}"
        );
    }
}
