//! `path:` is narrowed in memory before anything is hydrated.
//!
//! The name index interns each row's path prefix — the lowercased text
//! before the file name — so `C:\photos\2024\` is stored once for the
//! whole directory rather than once per photo. That gives the candidate
//! walk enough to reject a row whose path cannot contain the needle,
//! without fetching it out of SQLite first.
//!
//! It is a **pre-filter**: the hydrated evaluator still decides. So the
//! failure mode to guard against is not a false positive, which
//! hydration cleans up, but a false *negative* — a row dropped during the
//! walk never reaches the pass that would have kept it.
//!
//! The seam is where that would happen. `path:s/rep` matches
//! `/synth/reports/x.txt` only across the join between the prefix and the
//! name, or across the join between two directory components; a filter
//! that checked each half separately would drop it and the file would
//! simply not be in the results.

use std::path::PathBuf;

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, execute, parse};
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
        create("/synth/reports/alpha.txt"),
        create("/synth/reports/beta.txt"),
        create("/synth/archive/alpha.txt"),
        create("/synth/archive/report-old.txt"),
        create("/synth/MixedCase/Gamma.TXT"),
    ])
    .unwrap();
    idx.commit().unwrap();
    std::mem::forget(dir);
    idx
}

fn names(idx: &Index, q: &str) -> Vec<String> {
    let parsed = parse(q).expect("query parses");
    let mut out: Vec<String> = execute(idx, &parsed, ExecOpts::default())
        .expect("execute")
        .rows()
        .iter()
        .map(|r| r.name.clone())
        .collect();
    out.sort();
    out
}

fn survivors(idx: &Index, q: &str) -> usize {
    let parsed = parse(q).expect("query parses");
    execute(idx, &parsed, ExecOpts::default())
        .expect("execute")
        .stats
        .name_survivors
}

#[test]
fn a_directory_is_stored_once_however_many_files_it_holds() {
    // Three directories hold five files. If the prefix were a string on
    // every row this would be five.
    let idx = fixture();
    assert_eq!(idx.name_index().prefix_count(), 3);
}

#[test]
fn a_path_needle_matching_only_inside_the_prefix_still_answers() {
    let idx = fixture();
    assert_eq!(
        names(&idx, "path:archive"),
        vec!["alpha.txt".to_string(), "report-old.txt".to_string()]
    );
}

#[test]
fn a_path_needle_matching_only_inside_the_file_name_still_answers() {
    let idx = fixture();
    assert_eq!(names(&idx, "path:beta"), vec!["beta.txt".to_string()]);
}

#[test]
fn a_path_needle_that_straddles_the_directory_and_the_file_name_is_kept() {
    // `s/alph` takes its first two characters from the end of
    // `/synth/reports/` and its last four from the start of `alpha.txt`.
    // Neither half contains it, so a filter that tested them separately
    // would drop the row and the query would return nothing at all.
    //
    // The other `alpha.txt`, under `/synth/archive/`, is the control: it
    // straddles the same join and still must not match.
    let idx = fixture();
    assert_eq!(
        names(&idx, "path:s/alph"),
        vec!["alpha.txt".to_string()],
        "the seam between prefix and name was not searched"
    );
}

#[test]
fn a_path_needle_is_matched_case_insensitively_like_the_hydrated_one() {
    // The prefix is stored lowercased, which is what the hydrated
    // evaluator compares against too — one answer, not two.
    let idx = fixture();
    assert_eq!(names(&idx, "path:mixedcase"), vec!["Gamma.TXT".to_string()]);
}

#[test]
fn the_prefilter_actually_narrows_before_hydration() {
    // Same name in two directories: without the path pre-filter both
    // survive the name walk and both get fetched, and only then is one
    // thrown away. With it, only one ever survives.
    let idx = fixture();
    assert_eq!(names(&idx, "alpha"), vec!["alpha.txt".to_string(); 2]);
    assert_eq!(survivors(&idx, "alpha"), 2);
    assert_eq!(
        survivors(&idx, "alpha path:archive"),
        1,
        "the path predicate should have rejected a candidate before hydration"
    );
}

#[test]
fn a_negated_path_still_defers_to_hydration() {
    // `path:` is a pre-filter, so a negation of it is not decidable
    // during the walk. It has to pass every row through and let the
    // hydrated evaluator answer, or `!path:` would reject everything.
    let idx = fixture();
    assert_eq!(
        names(&idx, "alpha !path:archive"),
        vec!["alpha.txt".to_string()]
    );
}

#[test]
fn a_row_whose_path_will_not_decompose_still_reaches_the_hydrated_pass() {
    // The pushdown that skips hydration for a `path:` query rests on
    // every surviving row having a prefix. A trailing separator breaks
    // that: `Path::file_name()` still says `trailing`, but the path
    // string ends with the separator, so the lowercased path does not end
    // with the lowercased name and no prefix is stored.
    //
    // Such a row is waved through the walk undecided. If the executor
    // then skipped hydration anyway, it would be reported as a match for
    // every `path:` needle — so this asserts the *negative* case, where a
    // needle no path contains must still return nothing.
    let dir = tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        create("/synth/reports/alpha.txt"),
        create("/synth/reports/trailing/"),
    ])
    .unwrap();
    idx.commit().unwrap();

    assert!(
        idx.name_index().prefix_count() < 2,
        "the trailing-separator row should not have produced a prefix"
    );
    assert!(
        names(&idx, "path:nowhere-in-any-path").is_empty(),
        "an undecidable row was reported as matching a needle it does not contain"
    );
    // And the decidable row is unaffected.
    assert_eq!(
        names(&idx, "path:reports"),
        vec!["alpha.txt".to_string(), "trailing".to_string()]
    );
}
