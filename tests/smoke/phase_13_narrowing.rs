//! Incremental narrowing gives the same answer as a cold run.
//!
//! `execute_narrowing` answers a keystroke from the previous keystroke's
//! survivors instead of walking the index. When that is legitimate it is
//! most of a query's cost saved; when it is not, the query returns *too
//! few files* and nothing anywhere reports a problem.
//!
//! So the shape of every test here is the same: run the query cold, run
//! it again through a warmed `Narrowing`, and assert the two agree. The
//! interesting cases are the ones where the cache must decline — a
//! changed index, a changed match mode, Whole Word, a query that is not
//! a bare literal — because a cache that declines is merely slow, and
//! one that does not decline when it should is wrong.

use std::path::PathBuf;

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, MatchMode, Narrowing, execute, execute_narrowing, parse};
use tempfile::tempdir;

fn create(path: &str) -> JournalEvent {
    JournalEvent::Create {
        path: PathBuf::from(path),
        size: 4_096,
        mtime_ns: 1_704_067_200 * 1_000_000_000,
        ctime_ns: 1_704_067_200 * 1_000_000_000,
        attrs: 0,
    }
}

fn fixture() -> std::sync::Arc<Index> {
    let dir = tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        create("/synth/a/report-2024.json"),
        create("/synth/a/report-2025.json"),
        create("/synth/a/reporter.txt"),
        create("/synth/a/repo-notes.md"),
        create("/synth/a/summary.txt"),
        create("/synth/b/quarterly-report.pdf"),
    ])
    .unwrap();
    idx.commit().unwrap();
    std::mem::forget(dir);
    idx
}

fn opts(mm: MatchMode) -> ExecOpts {
    ExecOpts {
        match_mode: mm,
        ..Default::default()
    }
}

fn cold(idx: &Index, q: &str, mm: MatchMode) -> Vec<String> {
    let parsed = parse(q).expect("parses");
    let mut out: Vec<String> = execute(idx, &parsed, opts(mm))
        .expect("execute")
        .rows()
        .iter()
        .map(|r| r.name.clone())
        .collect();
    out.sort();
    out
}

/// Type `q` one character at a time through `n`, returning the last
/// keystroke's answer plus whether it came from the cache.
fn typed(idx: &Index, n: &mut Narrowing, q: &str, mm: MatchMode) -> (Vec<String>, bool) {
    let mut last = (Vec::new(), false);
    for end in 1..=q.chars().count() {
        let prefix: String = q.chars().take(end).collect();
        let parsed = parse(&prefix).expect("parses");
        let rs = execute_narrowing(idx, None, n, &parsed, opts(mm)).expect("execute");
        let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
        names.sort();
        last = (names, rs.stats.narrowed);
    }
    last
}

#[test]
fn typing_a_word_lands_on_the_same_answer_as_running_it_cold() {
    let idx = fixture();
    let mut n = Narrowing::new();
    let (got, narrowed) = typed(&idx, &mut n, "report", MatchMode::default());
    assert!(
        narrowed,
        "the last keystroke should have come from the cache"
    );
    assert_eq!(got, cold(&idx, "report", MatchMode::default()));
    assert_eq!(
        got,
        vec![
            "quarterly-report.pdf".to_string(),
            "report-2024.json".to_string(),
            "report-2025.json".to_string(),
            "reporter.txt".to_string(),
        ]
    );
}

#[test]
fn the_first_keystroke_cannot_narrow_anything() {
    let idx = fixture();
    let mut n = Narrowing::new();
    let parsed = parse("r").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
    assert!(!rs.stats.narrowed, "nothing was cached yet");
}

#[test]
fn a_needle_that_is_not_an_extension_of_the_cached_one_declines() {
    // `summary` does not contain `report`, so the cached survivors are
    // not a superset of its answer — and refining them would return
    // nothing at all.
    let idx = fixture();
    let mut n = Narrowing::new();
    let _ = typed(&idx, &mut n, "report", MatchMode::default());

    let parsed = parse("summary").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
    assert!(!rs.stats.narrowed, "an unrelated needle must not narrow");
    let names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(names, vec!["summary.txt".to_string()]);
}

#[test]
fn a_file_created_since_the_cached_run_is_still_found() {
    // This is the failure the mutation generation exists to prevent: the
    // new file matches the longer needle and was never in the cached set,
    // so a cache that ignored the index's version would hide it.
    let idx = fixture();
    let mut n = Narrowing::new();
    let _ = typed(&idx, &mut n, "repo", MatchMode::default());

    idx.apply(&[create("/synth/a/reported-late.txt")]).unwrap();
    idx.commit().unwrap();

    let parsed = parse("report").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
    assert!(
        !rs.stats.narrowed,
        "the index changed — the cached survivors are stale"
    );
    let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    names.sort();
    assert!(
        names.contains(&"reported-late.txt".to_string()),
        "the new file went missing: {names:?}"
    );
    assert_eq!(names, cold(&idx, "report", MatchMode::default()));
}

#[test]
fn whole_word_is_refused_because_a_longer_needle_can_match_more() {
    // `repo` is not a whole word in `report-2024.json`, but `report` is —
    // so under Whole Word the longer needle's answer is *not* a subset of
    // the shorter one's, and narrowing would lose every row like that.
    let mm = MatchMode {
        whole_word: true,
        ..Default::default()
    };
    let idx = fixture();
    let mut n = Narrowing::new();
    let (got, narrowed) = typed(&idx, &mut n, "report", mm);
    assert!(!narrowed, "Whole Word must never narrow");
    assert_eq!(got, cold(&idx, "report", mm));
}

#[test]
fn a_mode_change_between_keystrokes_declines() {
    let idx = fixture();
    let mut n = Narrowing::new();
    let _ = typed(&idx, &mut n, "repo", MatchMode::default());

    let mm = MatchMode {
        ignore_punctuation: true,
        ..Default::default()
    };
    let parsed = parse("report").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, opts(mm)).unwrap();
    assert!(!rs.stats.narrowed, "a different mode must not reuse a set");
    let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    names.sort();
    assert_eq!(names, cold(&idx, "report", mm));
}

#[test]
fn a_modifier_query_neither_narrows_nor_poisons_the_cache() {
    // `ext:json` is decided from the name index's columns, not from the
    // literal — so it is not a narrowing of `report`, and it must not
    // replace the cached set either, or the next keystroke would refine
    // from rows that were never filtered by a needle.
    let idx = fixture();
    let mut n = Narrowing::new();
    let _ = typed(&idx, &mut n, "repo", MatchMode::default());

    let parsed = parse("ext:json").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
    assert!(!rs.stats.narrowed);

    // The `repo` cache is still valid, so `report` still narrows — and
    // still agrees with a cold run.
    let parsed = parse("report").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
    let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    names.sort();
    assert_eq!(names, cold(&idx, "report", MatchMode::default()));
}

#[test]
fn re_running_the_identical_query_serves_it_from_the_cache() {
    // A needle contains itself, so a repeated query is the degenerate
    // narrowing — and the cheapest one there is.
    let idx = fixture();
    let mut n = Narrowing::new();
    let _ = typed(&idx, &mut n, "report", MatchMode::default());

    let parsed = parse("report").unwrap();
    let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
    assert!(rs.stats.narrowed);
    let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    names.sort();
    assert_eq!(names, cold(&idx, "report", MatchMode::default()));
}

#[test]
fn narrowing_survives_the_full_typing_sequence_for_every_prefix() {
    // Every intermediate keystroke has to be right too, not just the
    // last: the user reads the list at each one.
    let idx = fixture();
    let mut n = Narrowing::new();
    for end in 1..="report".len() {
        let prefix = &"report"[..end];
        let parsed = parse(prefix).unwrap();
        let rs = execute_narrowing(&idx, None, &mut n, &parsed, ExecOpts::default()).unwrap();
        let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
        names.sort();
        assert_eq!(
            names,
            cold(&idx, prefix, MatchMode::default()),
            "narrowed answer for {prefix:?} differs from a cold run"
        );
    }
}
