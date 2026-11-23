//! Build 8 (v0.28.0) smoke — tags, notes and collections searched
//! (TASK-044 to TASK-046), answered from what a person gave their files
//! (`Index::annotations`):
//!
//!   1. `tag:` finds the files that carry the tag, and combines with the
//!      rest of the search;
//!   2. `note:` finds a word in a file's note;
//!   3. `collection:` finds a collection's files;
//!   4. `--strict-everything` refuses all three by name: they are not
//!      Everything's;
//!   5. any of them with nothing after it is a half-typed search, refused.

use std::path::PathBuf;

use freally_index::Index;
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

/// An index of four files, two tagged `work`, one with a note, two in a
/// collection; the names `src` finds, sorted.
fn names(src: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        file("/vault/report-final.pdf"),
        file("/vault/budget.xlsx"),
        file("/vault/holiday.jpg"),
        file("/vault/notes.txt"),
    ])
    .unwrap();
    idx.commit().unwrap();
    let a = idx.annotations();
    a.edit_tags(
        &[
            "/vault/report-final.pdf".into(),
            "/vault/budget.xlsx".into(),
        ],
        &["Work".into()],
        &[],
    )
    .unwrap();
    a.set_note("/vault/holiday.jpg", "Taken at the lake in June.")
        .unwrap();
    a.collection_add(
        "Taxes 2026",
        &["/vault/budget.xlsx".into(), "/vault/notes.txt".into()],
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
fn a_tag_finds_the_files_that_carry_it_and_combines_with_the_rest() {
    assert_eq!(names("tag:work"), ["budget.xlsx", "report-final.pdf"]);
    assert_eq!(names("tag:WORK ext:pdf"), ["report-final.pdf"]);
    assert_eq!(names("report tag:work"), ["report-final.pdf"]);
    assert_eq!(names("!tag:work ext:jpg"), ["holiday.jpg"]);
    assert!(names("tag:play").is_empty());
}

#[test]
fn a_note_is_searched_by_a_word_in_it() {
    assert_eq!(names("note:lake"), ["holiday.jpg"]);
    assert_eq!(names("note:JUNE"), ["holiday.jpg"]);
    assert!(names("note:mountain").is_empty());
}

#[test]
fn a_collection_finds_its_files() {
    assert_eq!(
        names(r#"collection:"taxes 2026""#),
        ["budget.xlsx", "notes.txt"]
    );
    assert_eq!(
        names(r#"collection:"Taxes 2026" tag:work"#),
        ["budget.xlsx"]
    );
    assert!(names("collection:nowhere").is_empty());
}

#[test]
fn strict_everything_refuses_all_three_by_name() {
    for src in ["tag:work", "note:lake", "collection:taxes"] {
        let err = parse_with(src, ParseOpts::strict()).unwrap_err();
        assert!(
            matches!(err, ParseError::StrictEverythingViolation { .. }),
            "{src}: {err:?}"
        );
    }
}

#[test]
fn any_of_them_with_nothing_after_it_is_refused() {
    for src in ["tag:", "note:", "collection:"] {
        let err = parse(src).unwrap_err();
        assert!(
            matches!(err, ParseError::InvalidModifierValue { .. }),
            "{src}: {err:?}"
        );
    }
}
