//! Seeding the scenarios that used to walk the whole index.
//!
//! `wildcard`, `modifier` (`ext:`) and `regex-anchor` all reported
//! `seed NO` and scanned every live row. Each of them does carry a
//! literal that every matching name must contain — a wildcard's segments
//! between the `*`s, an anchored regex's prefix, and `ext:json`'s dotted
//! extension — so each can seed the trigram index.
//!
//! **The risk here is not slowness, it is wrongness.** A trigram seed is
//! a filter: names that do not contain it are never even considered. So a
//! seed the pattern does not actually require silently drops matching
//! rows, and the query returns fewer results with no error anywhere.
//!
//! Every test below therefore checks the *answer*, not the speed —
//! comparing the seeded result against the set the same corpus yields
//! when the seed cannot apply.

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

/// Names chosen so a careless seed would visibly lose rows: extensions
/// that share prefixes, a dotted name whose *extension* is not what the
/// dot suggests, and mixed case.
fn fixture() -> std::sync::Arc<Index> {
    let dir = tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[
        create("/synth/a/report-2024.json"),
        create("/synth/a/report-2025.json"),
        create("/synth/a/REPORT-LOUD.JSON"),
        create("/synth/a/notes.json5"),
        create("/synth/a/archive.json.backup"),
        create("/synth/a/summary.txt"),
        create("/synth/a/lib.rs"),
        create("/synth/a/main.rs"),
        create("/synth/b/report-old.txt"),
        create("/synth/b/plain"),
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

/// Whether the executor found a trigram seed for this query.
fn seeded(idx: &Index, q: &str) -> bool {
    let parsed = parse(q).expect("query parses");
    execute(idx, &parsed, ExecOpts::default())
        .expect("execute")
        .stats
        .used_seed
}

#[test]
fn ext_seeds_on_the_dotted_extension_and_still_answers_exactly() {
    // `.json` is a required substring of any name whose extension is
    // json, so it is a sound seed.
    assert!(seeded(&fixture(), "ext:json"), "ext: should now seed");

    let idx = fixture();
    let got = names(&idx, "ext:json");
    // `notes.json5` has extension `json5`, and `archive.json.backup` has
    // extension `backup` — both *contain* `.json`, so both are candidates
    // the seed admits and the per-row test must then reject. That is the
    // shape a superset filter is supposed to have.
    assert_eq!(
        got,
        vec![
            "REPORT-LOUD.JSON".to_string(),
            "report-2024.json".to_string(),
            "report-2025.json".to_string(),
        ]
    );
}

#[test]
fn a_multi_extension_ext_is_left_unseeded_because_a_seed_would_be_wrong() {
    // `ext:json;rs` is a union. Seeding on either half filters out the
    // other half's matches, so this must keep scanning.
    let idx = fixture();
    assert!(
        !seeded(&idx, "ext:json;rs"),
        "a union must not seed on one of its arms"
    );
    assert_eq!(
        names(&idx, "ext:json;rs"),
        vec![
            "REPORT-LOUD.JSON".to_string(),
            "lib.rs".to_string(),
            "main.rs".to_string(),
            "report-2024.json".to_string(),
            "report-2025.json".to_string(),
        ]
    );
}

#[test]
fn a_wildcards_longest_literal_run_seeds_it() {
    let idx = fixture();
    // `*report*.json` requires both `report` and `.json`; the longer of
    // the two seeds.
    assert!(seeded(&idx, "*report*.json"));
    assert_eq!(
        names(&idx, "*report*.json"),
        vec![
            "REPORT-LOUD.JSON".to_string(),
            "report-2024.json".to_string(),
            "report-2025.json".to_string(),
        ]
    );
}

#[test]
fn a_dotted_extension_wildcard_seeds_on_exactly_three_bytes() {
    // `.rs` is three bytes — the shortest run the trigram index can use
    // at all — so `*.rs`, the bench's own `wildcard` scenario, seeds.
    let idx = fixture();
    assert!(seeded(&idx, "*.rs"));
    assert_eq!(
        names(&idx, "*.rs"),
        vec!["lib.rs".to_string(), "main.rs".to_string()]
    );
}

#[test]
fn a_wildcard_with_no_run_of_three_stays_unseeded() {
    // `.h` is two bytes: no trigram to intersect. It has to fall back to
    // the scan rather than seed on something the index cannot use — and
    // report `used_seed: false` while doing so, or the bench's own
    // diagnostic would claim a narrowing that never happened.
    let idx = fixture();
    assert!(!seeded(&idx, "*.h"));
    assert!(names(&idx, "*.h").is_empty());
}

#[test]
fn an_anchored_regex_seeds_on_its_literal_prefix() {
    let idx = fixture();
    assert!(seeded(&idx, r"regex:^report-"));
    // Case-insensitive at match time, and the seed is built from the
    // lowercased name index, so the shouty one comes back too.
    assert_eq!(
        names(&idx, r"regex:^report-"),
        vec![
            "REPORT-LOUD.JSON".to_string(),
            "report-2024.json".to_string(),
            "report-2025.json".to_string(),
            "report-old.txt".to_string(),
        ]
    );
}

#[test]
fn an_unanchored_regex_is_not_seeded() {
    // Without `^` the literal could be anywhere, and this extractor
    // deliberately only reads an anchored prefix.
    let idx = fixture();
    assert!(!seeded(&idx, r"regex:report-\d+"));
}

#[test]
fn a_quantifier_gives_back_the_character_it_makes_optional() {
    // `^reportx*-` requires `report`, NOT `reportx`: the `x` may occur
    // zero times. Seeding on `reportx` would drop every real match.
    let idx = fixture();
    assert_eq!(
        names(&idx, r"regex:^reportx*-"),
        vec![
            "REPORT-LOUD.JSON".to_string(),
            "report-2024.json".to_string(),
            "report-2025.json".to_string(),
            "report-old.txt".to_string(),
        ]
    );
}

#[test]
fn a_regex_metacharacter_ends_the_literal_run() {
    // `^report.2024` — the `.` matches any character, so only `report`
    // is required. The row named `report-2024.json` must still be found.
    let idx = fixture();
    let got = names(&idx, r"regex:^report.2024");
    assert_eq!(got, vec!["report-2024.json".to_string()]);
}

#[test]
fn a_seeded_query_and_an_unseedable_spelling_of_it_give_the_same_answer() {
    // The property the whole change rests on, checked head-on and on the
    // same corpus: `ext:json` seeds on `.json`, while `ext:json;json`
    // means exactly the same thing and refuses to seed because a union
    // must not seed on one arm. Two code paths, one answer.
    //
    // This A/B is the only honest one available. `match_path` also
    // disables seeding, but it *changes the question* — it anchors the
    // pattern against the full path, so `regex:^report-` matches nothing
    // under it. A comparison that changes the semantics proves nothing
    // about the seed.
    let idx = fixture();

    let seeded_rows = execute(&idx, &parse("ext:json").unwrap(), ExecOpts::default()).unwrap();
    let scanned = execute(&idx, &parse("ext:json;json").unwrap(), ExecOpts::default()).unwrap();
    assert!(seeded_rows.stats.used_seed, "ext:json should seed");
    assert!(!scanned.stats.used_seed, "a union must not seed");

    let mut a: Vec<String> = seeded_rows.rows().iter().map(|r| r.name.clone()).collect();
    let mut b: Vec<String> = scanned.rows().iter().map(|r| r.name.clone()).collect();
    a.sort();
    b.sort();
    assert_eq!(a, b, "seeding changed the answer");

    // This used to assert that the unseeded spelling looked at *more*
    // rows, on the reasoning that refusing a seed meant walking the whole
    // index. That stopped being true when the extension column scan
    // landed: a union now reads `ext_ids` straight down and visits only
    // the rows that really carry one of its extensions — three here,
    // against the seeded path's five, because the trigram `.json` also
    // admits `notes.json5` and `archive.json.backup` for the per-row test
    // to reject.
    //
    // So the union is now the *narrower* of the two, which is the whole
    // point of the scan and worth pinning rather than deleting.
    assert!(
        scanned.stats.candidates < seeded_rows.stats.candidates,
        "the column scan should visit only real matches: {} scanned vs {} seeded",
        scanned.stats.candidates,
        seeded_rows.stats.candidates
    );
}
