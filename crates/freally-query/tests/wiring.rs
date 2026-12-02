//! Phase-5 wiring test — parse + execute end-to-end against a real
//! `freally-index` instance backed by `tempfile`. Asserts the
//! grammar features the Build Guide names actually filter the way
//! they're documented.
//!
//! These tests run on every CI matrix entry. The Phase-5 perf gate
//! is a separate criterion bench under `benches/`.

use std::path::PathBuf;

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_query::{
    ExecOpts, MatchMode, PlanCache, SortField, SortOrder, SortSpec, execute, parse,
};
use tempfile::tempdir;

fn create(path: &str, size: u64, mtime_ns: i128) -> JournalEvent {
    JournalEvent::Create {
        path: PathBuf::from(path),
        size,
        mtime_ns,
        ctime_ns: mtime_ns,
        attrs: 0,
    }
}

fn create_at(path: &str, size: u64, day: i64) -> JournalEvent {
    let mtime_ns = (day as i128) * 86_400 * 1_000_000_000;
    create(path, size, mtime_ns)
}

fn idx_with_files(events: Vec<JournalEvent>) -> std::sync::Arc<Index> {
    let dir = tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&events).unwrap();
    idx.commit().unwrap();
    // Leak the tempdir so it survives the function — the Arc<Index>
    // alone keeps the directory alive via its open file handles.
    std::mem::forget(dir);
    idx
}

#[test]
fn literal_term_matches_substring() {
    let idx = idx_with_files(vec![
        create("/synth/projects/alpha-report.md", 1, 0),
        create("/synth/projects/beta-draft.md", 1, 0),
        create("/synth/projects/gamma.md", 1, 0),
    ]);
    let q = parse("report").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"alpha-report.md"), "got {names:?}");
    assert_eq!(rs.rows().len(), 1);
}

#[test]
fn wildcard_matches_extension() {
    let idx = idx_with_files(vec![
        create("/synth/note-a.txt", 1, 0),
        create("/synth/note-b.md", 1, 0),
        create("/synth/note-c.txt", 1, 0),
    ]);
    let q = parse("*.txt").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 2);
    for r in rs.rows() {
        assert!(r.name.ends_with(".txt"));
    }
}

#[test]
fn regex_term_anchored() {
    let idx = idx_with_files(vec![
        create("/synth/report-001.txt", 1, 0),
        create("/synth/report-extra.txt", 1, 0),
        create("/synth/draft.txt", 1, 0),
    ]);
    let q = parse(r"regex:^report-\d+\.txt$").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert_eq!(rs.rows()[0].name, "report-001.txt");
}

fn names(idx: &Index, q: &str, opts: ExecOpts) -> Vec<String> {
    let rs = execute(idx, &parse(q).unwrap(), opts).unwrap();
    let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    names.sort();
    names
}

/// A regex reads case the way a plain term does: off by default, so an
/// upper-case letter in the pattern finds the name in either case (Build 4
/// closeout's code review: with Match Case off the name was lowered and
/// the pattern was not, so `IMG_\d{4}` could never match anything).
#[test]
fn a_regex_follows_match_case() {
    let idx = idx_with_files(vec![
        create("/synth/IMG_1234.jpg", 1, 0),
        create("/synth/img_5678.jpg", 1, 0),
        create("/synth/notes.txt", 1, 0),
    ]);
    assert_eq!(
        names(&idx, r"regex:IMG_\d{4}", ExecOpts::default()),
        ["IMG_1234.jpg", "img_5678.jpg"]
    );
    assert_eq!(
        names(&idx, r"regex:^[A-Z]+_\d", ExecOpts::default()),
        ["IMG_1234.jpg", "img_5678.jpg"]
    );
    let case = ExecOpts {
        match_mode: MatchMode {
            match_case: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(names(&idx, r"regex:IMG_\d{4}", case), ["IMG_1234.jpg"]);
}

/// A wildcard reads case the way a regex does, and takes any letter as a
/// letter (Gemini's review, 2026-12-01). B-33: every character that was not
/// an ASCII letter or digit was backslash-escaped, and the regex engine
/// refuses `\é` and `\日`, so `*café*` was a parse error. B-35: the
/// wildcard was always compiled ignoring case, so Match Case did nothing
/// for it.
#[test]
fn a_wildcard_takes_any_letter_and_follows_match_case() {
    let idx = idx_with_files(vec![
        create("/synth/Report1.txt", 1, 0),
        create("/synth/report2.txt", 1, 0),
        create("/synth/Café menu.pdf", 1, 0),
        create("/synth/日本語メモ.txt", 1, 0),
    ]);
    assert_eq!(
        names(&idx, "*café*", ExecOpts::default()),
        ["Café menu.pdf"]
    );
    assert_eq!(
        names(&idx, "日本語*.txt", ExecOpts::default()),
        ["日本語メモ.txt"]
    );
    assert_eq!(
        names(&idx, "Report*.txt", ExecOpts::default()),
        ["Report1.txt", "report2.txt"]
    );
    let case = ExecOpts {
        match_mode: MatchMode {
            match_case: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(names(&idx, "Report*.txt", case), ["Report1.txt"]);
}

/// `similar:` with the rest of a search (Gemini's review, B-36). The
/// similarity route runs before the checksum pass and has none of its own,
/// so a checksum beside `similar:` reached the per-row matcher; it never
/// set the total the UI shows; and its text terms ignored the phonetic
/// reading the main route matches.
#[test]
fn similar_beside_a_checksum_is_refused() {
    let idx = idx_with_files(vec![create("/vault/report-final.pdf", 10, 0)]);
    let similar = freally_query::NameSimilarity(&idx);
    let lenses = freally_query::Lenses {
        similarity: Some(&similar),
        ..freally_query::Lenses::default()
    };
    let q = parse(&format!("similar:report-final sha256:{}", "ab".repeat(32))).unwrap();
    let Err(err) = freally_query::execute_with_lenses(&idx, lenses, &q, ExecOpts::default()) else {
        panic!("refused");
    };
    assert!(
        matches!(err, freally_query::QueryError::ChecksumWithSimilar),
        "{err:?}"
    );
}

#[test]
fn similar_counts_every_match_before_the_limit() {
    let idx = idx_with_files(vec![
        create("/vault/report-final.pdf", 10, 0),
        create("/vault/report-final-v2.pdf", 10, 0),
        create("/vault/weekly-report-final.docx", 10, 0),
    ]);
    let similar = freally_query::NameSimilarity(&idx);
    let lenses = freally_query::Lenses {
        similarity: Some(&similar),
        ..freally_query::Lenses::default()
    };
    let q = parse("similar:report-final").unwrap();
    let opts = ExecOpts {
        limit: 1,
        ..Default::default()
    };
    let rs = freally_query::execute_with_lenses(&idx, lenses, &q, opts).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert_eq!(rs.stats.total_matches, 3, "the total before the limit");
}

#[test]
fn similar_text_terms_read_the_phonetic_name_too() {
    let idx = idx_with_files(vec![
        create("/vault/文件.txt", 10, 0),
        create("/vault/文件夹.txt", 10, 0),
    ]);
    let similar = freally_query::NameSimilarity(&idx);
    let lenses = freally_query::Lenses {
        similarity: Some(&similar),
        ..freally_query::Lenses::default()
    };
    let opts = || ExecOpts {
        match_mode: MatchMode {
            match_phonetic: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let all = parse("similar:文件").unwrap();
    let found = freally_query::execute_with_lenses(&idx, lenses, &all, opts()).unwrap();
    assert!(!found.rows().is_empty(), "the similar names are found");
    let q = parse("similar:文件 wenjian").unwrap();
    let rs = freally_query::execute_with_lenses(&idx, lenses, &q, opts()).unwrap();
    assert_eq!(
        rs.rows().len(),
        found.rows().len(),
        "`wenjian` is how 文件 is typed"
    );
}

/// The trigram seed takes only what every match must contain (the code
/// review: `|` and `{` ended the literal run and kept it, so a name the
/// other branch or the optional letter matched was never a candidate).
#[test]
fn a_regex_seed_never_drops_a_name_the_pattern_matches() {
    let idx = idx_with_files(vec![
        create("/synth/draft-one.txt", 1, 0),
        create("/synth/final-two.txt", 1, 0),
        create("/synth/abd-1.txt", 1, 0),
        create("/synth/abcd-2.txt", 1, 0),
        create("/synth/other.txt", 1, 0),
    ]);
    assert_eq!(
        names(&idx, "regex:^draft|final", ExecOpts::default()),
        ["draft-one.txt", "final-two.txt"]
    );
    assert_eq!(
        names(&idx, "regex:^abc{0,1}d-", ExecOpts::default()),
        ["abcd-2.txt", "abd-1.txt"]
    );
}

#[test]
fn boolean_and_or_not() {
    let idx = idx_with_files(vec![
        create("/synth/alpha-final.md", 1, 0),
        create("/synth/beta-final.md", 1, 0),
        create("/synth/alpha-draft.md", 1, 0),
        create("/synth/gamma.md", 1, 0),
    ]);
    let q = parse("alpha final").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 1);
    let q = parse("alpha OR beta").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 3);
    let q = parse("alpha !final").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert_eq!(rs.rows()[0].name, "alpha-draft.md");
}

#[test]
fn ext_modifier_filters() {
    let idx = idx_with_files(vec![
        create("/synth/notes.txt", 1, 0),
        create("/synth/notes.md", 1, 0),
        create("/synth/notes.rs", 1, 0),
    ]);
    let q = parse("ext:txt;md").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 2);
}

#[test]
fn size_modifier_filters() {
    let idx = idx_with_files(vec![
        create("/synth/small.bin", 1024, 0),
        create("/synth/medium.bin", 5 * 1024 * 1024, 0),
        create("/synth/large.bin", 200 * 1024 * 1024, 0),
    ]);
    let q = parse("size:>1mb").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"medium.bin"));
    assert!(names.contains(&"large.bin"));
    assert!(!names.contains(&"small.bin"));
}

#[test]
fn date_absolute_modifier() {
    // 2024-01-01 is epoch day 19_723.
    let idx = idx_with_files(vec![
        create_at("/synth/oldest.bin", 1, 19_000),
        create_at("/synth/newest.bin", 1, 20_000),
    ]);
    let q = parse("date:>2024-01-01").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert_eq!(rs.rows()[0].name, "newest.bin");
}

#[test]
fn quick_filter_audio_alone() {
    let idx = idx_with_files(vec![
        create("/synth/song.flac", 1, 0),
        create("/synth/note.txt", 1, 0),
        create("/synth/jingle.mp3", 1, 0),
    ]);
    let q = parse("audio:").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"song.flac"));
    assert!(names.contains(&"jingle.mp3"));
}

#[test]
fn match_path_lets_path_substring_hit() {
    let idx = idx_with_files(vec![
        create("/synth/projects/alpha.md", 1, 0),
        create("/synth/notes/alpha.md", 1, 0),
    ]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            match_path: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("projects").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert!(rs.rows()[0].path.to_string_lossy().contains("projects"));
}

#[test]
fn whole_word_strict() {
    let idx = idx_with_files(vec![
        create("/synth/cat.txt", 1, 0),
        create("/synth/category.txt", 1, 0),
        create("/synth/cat-and-mouse.txt", 1, 0),
    ]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            whole_word: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("cat").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"cat.txt"));
    assert!(names.contains(&"cat-and-mouse.txt"));
    assert!(!names.contains(&"category.txt"));
}

#[test]
fn match_diacritics_default_strips() {
    // Default `match_diacritics: false` strips combining marks at
    // match-time. Phase-5 limitation: the trigram pre-filter is byte-
    // level, so `cafe` does not surface candidates whose lower-cased
    // bytes contain `é`. Phase 13 will store NFKD-folded variants in
    // a parallel index so both arms of the test below converge.
    let idx = idx_with_files(vec![
        create("/synth/cafe.md", 1, 0),
        create("/synth/café.md", 1, 0),
    ]);
    let q = parse("cafe").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"cafe.md"));

    // Searching for "café" finds the diacritic-bearing name when
    // diacritic stripping is *on* — the needle gets stripped to
    // "cafe" and matches "cafe.md" via byte-level inclusion.
    let q = parse("café").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"café.md"));

    // With stripping off, "café" only matches its diacritic-bearing
    // sibling.
    let opts = ExecOpts {
        match_mode: MatchMode {
            match_diacritics: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let rs = execute(&idx, &parse("café").unwrap(), opts).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["café.md"]);
}

#[test]
fn sort_size_desc() {
    let idx = idx_with_files(vec![
        create("/synth/a.bin", 1, 0),
        create("/synth/b.bin", 1024, 0),
        create("/synth/c.bin", 2048, 0),
    ]);
    let opts = ExecOpts {
        sort: SortSpec {
            field: SortField::Size,
            order: SortOrder::Desc,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("*.bin").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    let sizes: Vec<u64> = rs.rows().iter().map(|r| r.size).collect();
    assert_eq!(sizes, vec![2048, 1024, 1]);
}

#[test]
fn first_batch_streams_then_tail() {
    let idx = idx_with_files(
        (0..10)
            .map(|i| create(&format!("/synth/file-{i:02}.bin"), 1, 0))
            .collect(),
    );
    let q = parse("*.bin").unwrap();
    let mut rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let first = rs.first_batch(4);
    assert_eq!(first.len(), 4);
    let tail: Vec<_> = rs.collect();
    assert_eq!(tail.len(), 6);
}

#[test]
fn plan_cache_round_trips_through_executor() {
    let idx = idx_with_files(vec![create("/synth/cached.txt", 1, 0)]);
    let cache = PlanCache::default16();
    let opts = ExecOpts::default();
    let (q1, _p1) = cache.get_or_plan("cached", &opts).unwrap();
    let (q2, _p2) = cache.get_or_plan("cached", &opts).unwrap();
    let rs1 = execute(&idx, &q1, opts).unwrap();
    let rs2 = execute(&idx, &q2, opts).unwrap();
    assert_eq!(rs1.rows().len(), 1);
    assert_eq!(rs2.rows().len(), 1);
    assert_eq!(cache.len(), 1);
}

#[test]
fn unsupported_modifier_fails_loudly() {
    let idx = idx_with_files(vec![create("/synth/tone.flac", 1, 0)]);
    let q = parse("lufs:>-16").unwrap();
    let err = execute(&idx, &q, ExecOpts::default()).unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("lufs"), "got: {msg}");
}

#[test]
fn empty_query_path_is_unreachable() {
    // The parser rejects empty input — execute() therefore can't be
    // reached on it. Belt-and-suspenders: parse must fail.
    assert!(parse("   ").is_err());
}

#[test]
fn plan_cache_survives_match_path_toggle() {
    // The plan is invariant under the query string alone; toggling
    // `match_path` between two callers with the same query must not
    // poison the cached plan. Regression gate for review finding #6.
    let idx = idx_with_files(vec![
        create("/synth/projects/alpha.md", 1, 0),
        create("/synth/notes/projects.md", 1, 0),
    ]);
    let cache = PlanCache::default16();

    // First caller: match_path off → query "projects" hits the file
    // whose *name* contains projects.
    let opts_off = ExecOpts::default();
    let (q1, _) = cache.get_or_plan("projects", &opts_off).unwrap();
    let rs = execute(&idx, &q1, opts_off).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert!(rs.rows()[0].name.contains("projects"));

    // Second caller: same query string, match_path on → must hit
    // both files (one via name, one via path).
    let opts_on = ExecOpts {
        match_mode: MatchMode {
            match_path: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let (q2, _) = cache.get_or_plan("projects", &opts_on).unwrap();
    let rs = execute(&idx, &q2, opts_on).unwrap();
    assert_eq!(
        rs.rows().len(),
        2,
        "match_path on should widen target — got {:?}",
        rs.rows().iter().map(|r| &r.name).collect::<Vec<_>>()
    );
}

// ---------- SRC-M23: ignore punctuation / whitespace -------------------

#[test]
fn ignore_punctuation_matches_across_separators() {
    let idx = idx_with_files(vec![
        create("/synth/foo-bar.txt", 1, 0),
        create("/synth/foo_bar.txt", 1, 0),
        create("/synth/foobar.txt", 1, 0),
        create("/synth/foozbar.txt", 1, 0),
    ]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            ignore_punctuation: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("foobar").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"foo-bar.txt"));
    assert!(names.contains(&"foo_bar.txt"));
    assert!(names.contains(&"foobar.txt"));
    // A letter between the halves is not punctuation — still no match.
    assert!(!names.contains(&"foozbar.txt"));
}

#[test]
fn ignore_punctuation_strips_the_needle_too() {
    // Stripping only the target would make `foobar` find `foo-bar` but
    // leave `foo-bar` unable to find `foobar`, which reads as a bug.
    let idx = idx_with_files(vec![create("/synth/foobar.txt", 1, 0)]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            ignore_punctuation: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("foo-bar").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    assert_eq!(rs.rows().len(), 1);
}

#[test]
fn ignore_whitespace_matches_across_spaces() {
    let idx = idx_with_files(vec![
        create("/synth/my report.txt", 1, 0),
        create("/synth/myreport.txt", 1, 0),
        create("/synth/my-report.txt", 1, 0),
    ]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            ignore_whitespace: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("myreport").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"my report.txt"));
    assert!(names.contains(&"myreport.txt"));
    // Whitespace only — a hyphen is punctuation and stays.
    assert!(!names.contains(&"my-report.txt"));
}

#[test]
fn ignore_punctuation_is_off_by_default() {
    // The flags widen what a query hits, so they must never be implied.
    let idx = idx_with_files(vec![create("/synth/foo-bar.txt", 1, 0)]);
    let q = parse("foobar").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    assert!(rs.rows().is_empty());
}

#[test]
fn ignoring_text_seeds_from_the_stripped_key() {
    // The raw postings are built from the raw name, and `foo-bar` has
    // no `oob` or `oba`, so seeding from them would return nothing at
    // all for the needle `foobar`. Through Build 3 the executor dropped
    // to a whole-index scan here; it now seeds from a parallel set of
    // postings over stripped names, which describes the needle exactly.
    let idx = idx_with_files(vec![create("/synth/foo-bar.txt", 1, 0)]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            ignore_punctuation: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("foobar").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    assert_eq!(
        rs.rows().len(),
        1,
        "ignore_punctuation must not be filtered out by the trigram seed"
    );
    assert!(
        rs.stats.used_seed,
        "the stripped postings should have seeded this, not a full scan"
    );
}

#[test]
fn the_stripped_seed_is_a_superset_for_one_mode_at_a_time() {
    // The stripped key drops punctuation *and* whitespace, while a user
    // may have turned on only one of the two. That is still sound —
    // deleting characters uniformly from both sides preserves "is a
    // contiguous substring" — but it is the property the whole side
    // index rests on, so it gets its own case rather than being implied
    // by the both-on one.
    let idx = idx_with_files(vec![
        create("/synth/my report-final.txt", 1, 0),
        create("/synth/unrelated.txt", 1, 0),
    ]);
    let punct_only = ExecOpts {
        match_mode: MatchMode {
            ignore_punctuation: true,
            ..Default::default()
        },
        ..Default::default()
    };
    // Punctuation dropped, whitespace kept: the space must still match.
    let q = parse("my reportfinal").unwrap();
    let rs = execute(&idx, &q, punct_only).unwrap();
    assert_eq!(rs.rows().len(), 1, "punctuation-only mode lost the row");
    assert_eq!(rs.rows()[0].name, "my report-final.txt");
    assert!(rs.stats.used_seed);

    let space_only = ExecOpts {
        match_mode: MatchMode {
            ignore_whitespace: true,
            ..Default::default()
        },
        ..Default::default()
    };
    // Whitespace dropped, punctuation kept: the hyphen must still match.
    let q = parse("myreport-final").unwrap();
    let rs = execute(&idx, &q, space_only).unwrap();
    assert_eq!(rs.rows().len(), 1, "whitespace-only mode lost the row");
    assert_eq!(rs.rows()[0].name, "my report-final.txt");
    assert!(rs.stats.used_seed);
}

#[test]
fn the_stripped_seed_does_not_widen_what_matches() {
    // A superset filter that let a non-match through would be a bug in
    // the other direction: the candidates still get re-tested under the
    // mode the user asked for.
    let idx = idx_with_files(vec![
        create("/synth/my report-final.txt", 1, 0),
        create("/synth/myreportfinal.txt", 1, 0),
    ]);
    let space_only = ExecOpts {
        match_mode: MatchMode {
            ignore_whitespace: true,
            ..Default::default()
        },
        ..Default::default()
    };
    // Under whitespace-only, `myreportfinal` matches the name that has
    // no hyphen and the one whose only separator is a space — but not a
    // hyphenated one, because the hyphen survives.
    let q = parse("myreportfinal").unwrap();
    let rs = execute(&idx, &q, space_only).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["myreportfinal.txt"]);
}

#[test]
fn the_stripped_seed_keeps_up_with_later_writes() {
    // The map is built lazily, on the first query that needs it, and
    // maintained by `upsert` from then on. A file indexed after that
    // first query has to land in it too.
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[create("/synth/first-one.txt", 1, 0)]).unwrap();
    idx.commit().unwrap();

    let opts = ExecOpts {
        match_mode: MatchMode {
            ignore_punctuation: true,
            ..Default::default()
        },
        ..Default::default()
    };
    // Builds the stripped postings.
    let rs = execute(&idx, &parse("firstone").unwrap(), opts).unwrap();
    assert_eq!(rs.rows().len(), 1);

    idx.apply(&[create("/synth/second-one.txt", 1, 0)]).unwrap();
    idx.commit().unwrap();
    let rs = execute(&idx, &parse("secondone").unwrap(), opts).unwrap();
    assert_eq!(
        rs.rows().len(),
        1,
        "a row written after the map was built is missing from it"
    );
    assert_eq!(rs.rows()[0].name, "second-one.txt");
}

// ---------- SRC-M23: anchored name matching ----------------------------

#[test]
fn name_prefix_anchors_at_the_start() {
    let idx = idx_with_files(vec![
        create("/synth/report-final.md", 1, 0),
        create("/synth/draft-report.md", 1, 0),
        create("/synth/report.md", 1, 0),
    ]);
    let q = parse("name^:report").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert!(names.contains(&"report-final.md"));
    assert!(names.contains(&"report.md"));
    assert!(!names.contains(&"draft-report.md"));
}

#[test]
fn name_suffix_anchors_at_the_end_including_the_extension() {
    let idx = idx_with_files(vec![
        create("/synth/alpha-final.md", 1, 0),
        create("/synth/final-alpha.md", 1, 0),
        create("/synth/beta-final.txt", 1, 0),
    ]);
    // The anchor is the whole name, so the extension is part of it.
    let q = parse("name$:final.md").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["alpha-final.md"]);
}

#[test]
fn anchored_matching_composes_with_ignore_punctuation() {
    let idx = idx_with_files(vec![
        create("/synth/my-report.md", 1, 0),
        create("/synth/summary.md", 1, 0),
    ]);
    let opts = ExecOpts {
        match_mode: MatchMode {
            ignore_punctuation: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let q = parse("name^:myreport").unwrap();
    let rs = execute(&idx, &q, opts).unwrap();
    assert_eq!(rs.rows().len(), 1);
    assert_eq!(rs.rows()[0].name, "my-report.md");
}

#[test]
fn anchored_matching_survives_a_negation() {
    // `name_decidable` has to know about the new variants, or `NOT`
    // over them silently rejects every row.
    let idx = idx_with_files(vec![
        create("/synth/report-a.md", 1, 0),
        create("/synth/draft-b.md", 1, 0),
    ]);
    let q = parse("!name^:report").unwrap();
    let rs = execute(&idx, &q, ExecOpts::default()).unwrap();
    let names: Vec<&str> = rs.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["draft-b.md"]);
}

// ---------- the name pass and the hydrated pass must agree -------------

fn names_for(idx: &Index, query: &str, match_mode: MatchMode) -> Vec<String> {
    let q = parse(query).unwrap();
    let opts = ExecOpts {
        match_mode,
        ..Default::default()
    };
    let rs = execute(idx, &q, opts).unwrap();
    let mut names: Vec<String> = rs.rows().iter().map(|r| r.name.clone()).collect();
    names.sort();
    names
}

#[test]
fn name_modifiers_answer_the_same_with_a_hydrating_modifier_alongside() {
    // Regression: `eval_modifier` evaluated `child:` / `name^:` /
    // `name$:` as a bare `contains` / `starts_with` over the raw name,
    // while the name-index pass routed the same modifiers through
    // `substring_match` / `anchored_match` — which also fold diacritics
    // and apply the SRC-M23 ignore modes. Both passes run on every
    // query, so adding a modifier that forces hydration (`size:` here)
    // handed the decision to the stricter one and the same needle
    // stopped matching.
    let idx = idx_with_files(vec![
        create("/synth/café-notes.txt", 4096, 0),
        create("/synth/my-report.md", 4096, 0),
        create("/synth/my report.md", 4096, 0),
        create("/synth/summary.txt", 4096, 0),
    ]);
    let punct = MatchMode {
        ignore_punctuation: true,
        ..Default::default()
    };
    let space = MatchMode {
        ignore_whitespace: true,
        ..Default::default()
    };
    // The diacritic cases carry a companion literal (`notes`) purely to
    // give the trigram pre-filter a seed it can resolve: the seed is
    // built from the raw needle, so `café` alone surfaces no candidates
    // from a byte-level index. That is the separate, documented Phase-5
    // limitation `match_diacritics_default_strips` describes — it is not
    // what this test is about.
    let cases = [
        ("name^:cafe notes", MatchMode::default()),
        ("name$:notes.txt", MatchMode::default()),
        ("child:cafe notes", MatchMode::default()),
        ("name^:myreport", punct),
        ("name$:myreport.md", punct),
        ("child:myreport", punct),
        ("name^:myreport", space),
        ("child:myreport", space),
    ];
    for (bare, mode) in cases {
        let paired = format!("{bare} size:>1kb");
        let alone = names_for(&idx, bare, mode);
        assert!(
            !alone.is_empty(),
            "`{bare}` matched nothing — the case proves nothing"
        );
        assert_eq!(
            alone,
            names_for(&idx, &paired, mode),
            "`{bare}` and `{paired}` disagree"
        );
    }
}

// ---------- SRC-M23: Match Case ---------------------------------------

#[test]
fn match_case_is_off_by_default_and_matches_either_casing() {
    let idx = idx_with_files(vec![
        create("/synth/Report.txt", 1, 0),
        create("/synth/report.txt", 1, 0),
    ]);
    for q in ["Report", "report"] {
        let names = names_for(&idx, q, MatchMode::default());
        assert_eq!(names, vec!["Report.txt", "report.txt"], "query `{q}`");
    }
}

#[test]
fn match_case_on_matches_only_the_casing_typed() {
    // This shipped answering wrongly in *both* directions, and knowingly:
    // the retired `match_case_lowercase_needle_hits` asserted the broken
    // behaviour and deferred the fix to "Phase 13 widens the name index
    // with a parallel raw-case buffer".
    //
    // No index change was needed in the end. The name index stores
    // lowercased keys, so the pre-filter genuinely cannot answer a cased
    // question — but it does not have to. Match Case now skips that
    // pre-filter, exactly as Match Path already did, and the predicate runs
    // against `FileRow.name`, the one copy that kept its case. The trigram
    // seed still applies: it is built from the lowercased needle, so it
    // selects a superset of the cased answer.
    let idx = idx_with_files(vec![
        create("/synth/Report.txt", 1, 0),
        create("/synth/report.txt", 1, 0),
    ]);
    let cased = MatchMode {
        match_case: true,
        ..Default::default()
    };
    assert_eq!(names_for(&idx, "Report", cased), vec!["Report.txt"]);
    assert_eq!(names_for(&idx, "report", cased), vec!["report.txt"]);
}

#[test]
fn match_case_reaches_the_name_modifiers_too() {
    // `name:Report` has to answer the way the bare term `Report` does —
    // the same inconsistency the anchored modifiers had against `size:`.
    let idx = idx_with_files(vec![
        create("/synth/Report-final.txt", 1, 0),
        create("/synth/report-final.txt", 1, 0),
    ]);
    let cased = MatchMode {
        match_case: true,
        ..Default::default()
    };
    assert_eq!(
        names_for(&idx, "name:Report", cased),
        vec!["Report-final.txt"]
    );
    assert_eq!(
        names_for(&idx, "name^:Report", cased),
        vec!["Report-final.txt"]
    );
    assert_eq!(
        names_for(&idx, "name$:Report-final.txt", cased),
        vec!["Report-final.txt"]
    );
    // And the bare term agrees with all three.
    assert_eq!(names_for(&idx, "Report", cased), vec!["Report-final.txt"]);
}

#[test]
fn match_case_survives_a_hydrating_modifier() {
    // Match Case forces hydration on its own; pairing it with `size:` must
    // not change the answer.
    let idx = idx_with_files(vec![
        create("/synth/Report.txt", 4096, 0),
        create("/synth/report.txt", 4096, 0),
    ]);
    let cased = MatchMode {
        match_case: true,
        ..Default::default()
    };
    assert_eq!(
        names_for(&idx, "Report", cased),
        names_for(&idx, "Report size:>1kb", cased)
    );
}

// ---------- the stripped seed must not narrow the answer --------------

#[test]
fn the_stripped_seed_still_folds_diacritics() {
    // The seed is only a valid pre-filter if it drops at least everything
    // the match-time ladder drops. `seed_key` folded punctuation and
    // whitespace but not diacritics, while the default `match_diacritics:
    // false` folds them on both sides — so `cafe` seeded trigrams `caf`
    // and `afe` against a stored key of `cafénotestxt`, which has no
    // `afe`. Empty intersection, zero hits, on a file that plainly
    // matches. Before the seed existed this query full-scanned and found
    // it, so the optimization had quietly narrowed the answer.
    let idx = idx_with_files(vec![
        create("/synth/Café-Notes.txt", 1, 0),
        create("/synth/unrelated.txt", 1, 0),
    ]);
    let punct = MatchMode {
        ignore_punctuation: true,
        ..Default::default()
    };
    let names = names_for(&idx, "cafe", punct);
    assert_eq!(names, vec!["Café-Notes.txt"]);

    // …and with both ignore modes on, which is the case the superset
    // argument was originally written for.
    let both = MatchMode {
        ignore_punctuation: true,
        ignore_whitespace: true,
        ..Default::default()
    };
    assert_eq!(names_for(&idx, "cafenotes", both), vec!["Café-Notes.txt"]);
}

#[test]
fn a_row_written_while_the_seed_map_was_building_is_still_findable() {
    // The map is snapshotted under a read lock and installed under a write
    // lock. An `upsert` landing in that gap saw no map, so it skipped the
    // seed postings — and it is not in the snapshot either. The row would
    // have been permanently unfindable under an ignore mode, with nothing
    // logged. `ensure_seed_trigrams` catches up on the tail before
    // publishing; this asserts rows either side of the boundary.
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(dir.path()).unwrap();
    idx.apply(&[create("/synth/before-one.txt", 1, 0)]).unwrap();
    idx.commit().unwrap();

    let punct = MatchMode {
        ignore_punctuation: true,
        ..Default::default()
    };
    assert_eq!(names_for(&idx, "beforeone", punct), vec!["before-one.txt"]);

    idx.apply(&[create("/synth/after-one.txt", 1, 0)]).unwrap();
    idx.commit().unwrap();
    assert_eq!(names_for(&idx, "afterone", punct), vec!["after-one.txt"]);
    assert_eq!(names_for(&idx, "beforeone", punct), vec!["before-one.txt"]);
}

#[test]
fn compatibility_decompositions_survive_the_case_fold() {
    // `normalized` folds diacritics before case, because NFKD can emit
    // cased letters from an uncased character: `№` decomposes to `No`.
    // Folding case first left that `N` standing against an already
    // lowercased target, and the term stopped matching.
    //
    // `report` rides along to give the trigram pre-filter a seed it can
    // resolve — the seed is built from the raw needle, and `№`'s bytes
    // share no trigram with `no5`. Same separate, documented limitation
    // `match_diacritics_default_strips` describes.
    let idx = idx_with_files(vec![
        create("/synth/No5-report.txt", 1, 0),
        create("/synth/other-report.txt", 1, 0),
    ]);
    assert_eq!(
        names_for(&idx, "№5 report", MatchMode::default()),
        vec!["No5-report.txt"]
    );
}
