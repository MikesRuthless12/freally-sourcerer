//! Phase-5 perf gate: P50 ≤ 8 ms, P99 ≤ 16 ms on a 5 M-file dataset.
//!
//! Custom timing harness (no `criterion` dep — keeps the dep tree
//! lean for `cargo deny`). Uses the same SplitMix64 seed flow as the
//! `xtask gen-fixture` command so the bench's synthetic index is
//! byte-identical to what users build with `cargo run -p xtask --
//! gen-fixture`.
//!
//! Usage:
//!   cargo bench -p freally-query --bench filename_lens
//!   FREALLY_BENCH_COUNT=5000000 cargo bench ...   # the gate run
//!   FREALLY_BENCH_COUNT=20000   cargo bench ...   # quick local
//!
//! The default count is conservative (50 000) so a developer's laptop
//! finishes in seconds. The gate is enforced by the Phase-5 PR
//! reviewer — they bump `FREALLY_BENCH_COUNT` to 5 000 000 and
//! confirm the printed P50 / P99 land under 8 ms / 16 ms before the
//! merge.
//!
//! # The ladder, and why it exists
//!
//! A single 5 M run was attempted on 2026-08-22 and killed at 85 minutes
//! **without finishing its fixture**. It left nothing behind but a 1.7 GB
//! temp directory: no numbers, no partial answer, and no way to resume.
//!
//! The cost is not in the batch size — rows already go in 5 000 at a time
//! — it is that each additional row costs more than the last, as Tantivy
//! merges segments and the table outgrows SQLite's page cache. Running
//! the bench twenty-five times at 200 000 does **not** add up to 5 M
//! either: every run builds its own fixture and throws it away.
//!
//! So two knobs:
//!
//!   FREALLY_BENCH_LADDER=200000,500000,1000000,2000000,5000000
//!       Grow the fixture to each size in turn and benchmark at every
//!       stop, printing the build time for each leg. The scaling *curve*
//!       is the open question, and this answers it incrementally — a run
//!       that dies at 2 M still tells you most of what you wanted.
//!
//!   FREALLY_BENCH_DIR=D:/freally-bench-5m
//!       Keep the fixture instead of using a temp dir, and record how far
//!       it got in `bench-progress.json` beside it. A later run picks up
//!       where this one stopped. Without it the fixture is a temp dir, as
//!       before.
//!
//! Neither changes the default: with no `LADDER` and no `DIR`, this is
//! exactly the single-size, temp-dir run whose numbers the roadmap
//! records.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use freally_index::Index;
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, Narrowing, execute, execute_narrowing, parse};

const EXTS: &[&str] = &[
    "txt", "md", "rs", "py", "js", "ts", "json", "csv", "yaml", "toml",
];

const COMMIT_BATCH: usize = 5_000;

/// Syllables the generated vocabulary is built from. Three of them make
/// a word, so this table yields 8 000 distinct ones.
///
/// Pronounceable and varied on purpose. A vocabulary of `w00001`,
/// `w00002` … would put the same trigrams in every name in the corpus,
/// and the trigram index — the thing under test — would be measured
/// against a distribution no filesystem produces.
const SYLLABLES: &[&str] = &[
    "ba", "ke", "mi", "zo", "tu", "lan", "dor", "fen", "gil", "hax", "jum", "kor", "lev", "nyx",
    "pod", "qua", "rin", "sol", "vex", "wyn",
];

/// The deliberately **hot** term: 5 % of names carry it, at every corpus
/// size. `literal-hot` and `regex-anchor` search for it.
///
/// Unchanged from the fixed-vocabulary fixture this replaced, and that is
/// deliberate — the point of scaling the vocabulary is not to make the
/// benchmark easier. The hard case stays exactly as hard; what it gains
/// is a *realistic* case beside it.
const HOT_TERM: &str = "report";
const HOT_PERCENT: u64 = 5;

/// A term that appears once per `vocab` names, so it is genuinely rare at
/// any corpus size. `literal-rare` searches for it.
const RARE_TERM: &str = "lighthouse";

/// A directory component with the same rare frequency, for `path-filter`.
const RARE_DIR: &str = "horizon";

/// How many distinct words a corpus of `n` rows draws from.
///
/// **This is the fixture flaw that made the 5 M gate unreadable.** The
/// list it replaced held twenty words whatever the corpus size, so every
/// term appeared in 5 % of names at every size — a "rare" search did not
/// exist, and the candidate count doubled whenever the corpus did. Every
/// scenario was therefore a worst case, and the gate was being judged
/// against a filesystem where one word matches a twentieth of the disk.
///
/// Real corpora follow Heaps' law: distinct terms grow as roughly the
/// square root of the size. Five million rows draw from ~2 200 words
/// here, so a rare term matches ~2 200 names rather than 250 000 — while
/// [`HOT_TERM`] still matches 5 %, and still has to be fast.
fn vocab_size(n: usize) -> usize {
    ((n as f64).sqrt() as usize).clamp(64, SYLLABLES.len().pow(3))
}

/// Word number `i` of the generated vocabulary.
fn vocab_word(i: usize) -> String {
    let n = SYLLABLES.len();
    format!(
        "{}{}{}",
        SYLLABLES[i % n],
        SYLLABLES[(i / n) % n],
        SYLLABLES[(i / (n * n)) % n]
    )
}

/// Draw a stem word: [`HOT_TERM`] at its fixed share, otherwise a word
/// from the scaled vocabulary — of which index 0 is [`RARE_TERM`].
fn draw_word(rng: &mut SplitMix64, vocab: usize, rare: &str) -> String {
    if rng.next() % 100 < HOT_PERCENT {
        return HOT_TERM.to_string();
    }
    match (rng.next() as usize) % vocab {
        0 => rare.to_string(),
        i => vocab_word(i),
    }
}

/// Search-as-you-type: the same needle as `literal-hot`, but reached one
/// character at a time through a [`Narrowing`], and timed on the last
/// keystroke only. Read the two side by side — `literal-hot` is what a
/// keystroke costs walking the index, `typing` is what it costs refining
/// the keystroke before it.
const TYPING: (&str, &str) = ("typing", "report");

/// Read these in pairs. `-hot` scenarios search [`HOT_TERM`], which 5 % of
/// the corpus carries however large it grows; `-rare` scenarios search a
/// term that appears once per [`vocab_size`] names, which is what a
/// specific word on a real filesystem looks like.
///
/// The pairing is the point. Before the vocabulary scaled, *every*
/// scenario was a hot one — twenty words over any number of rows — so the
/// gate was being read off a corpus in which every search matched a
/// twentieth of the disk. Both belong in the table: the rare pair says
/// what a user's typical search costs, the hot pair says what the
/// worst case costs, and neither answers for the other.
const SCENARIOS: &[(&str, &str)] = &[
    ("literal-hot", "report"),
    ("literal-rare", "lighthouse"),
    ("wildcard", "*.rs"),
    ("modifier", "ext:json"),
    ("compound", "report ext:pdf size:>1mb"),
    ("regex-anchor", r"regex:^report-"),
    // The shape of Everything's "Audio" preset: a union of many
    // extensions matching a large slice of the whole index. It gets no
    // trigram seed — seeding on one arm of a union would drop the other
    // arm's matches — so it walks every live row.
    ("ext-union", "ext:json;csv"),
    // Change 4: the path prefix table lets these reject candidates during
    // the walk instead of hydrating each one to look at its path.
    ("path-hot", "report path:report"),
    ("path-rare", "report path:horizon"),
];

fn main() {
    let count = std::env::var("FREALLY_BENCH_COUNT")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(50_000);
    let seed: u64 = std::env::var("FREALLY_BENCH_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0xC0FFEE);
    // Each rung must be larger than the one before it: the fixture only
    // grows, so a smaller target would silently measure the previous size.
    let ladder = match std::env::var("FREALLY_BENCH_LADDER") {
        Ok(spec) => {
            let rungs: Vec<usize> = spec
                .split(',')
                .filter_map(|s| s.trim().parse::<usize>().ok())
                .collect();
            assert!(!rungs.is_empty(), "FREALLY_BENCH_LADDER parsed to nothing");
            assert!(
                rungs.windows(2).all(|w| w[0] < w[1]),
                "FREALLY_BENCH_LADDER must ascend; the fixture only grows"
            );
            rungs
        }
        Err(_) => vec![count],
    };
    let persist = std::env::var("FREALLY_BENCH_DIR").ok().map(PathBuf::from);

    println!("Phase-5 filename-lens bench");
    if ladder.len() > 1 {
        let rungs: Vec<String> = ladder.iter().map(|n| n.to_string()).collect();
        println!("  ladder:       {}", rungs.join(" -> "));
    } else {
        println!("  fixture rows: {}", ladder[0]);
    }
    println!("  seed:         {seed}");
    match &persist {
        Some(p) => println!("  fixture:      {} (kept, resumable)", p.display()),
        None => println!("  fixture:      temporary"),
    }
    println!();

    // Held for the lifetime of the run so a temp fixture is not deleted
    // out from under the index.
    let tmp;
    let root: PathBuf = match &persist {
        Some(p) => {
            std::fs::create_dir_all(p).expect("create the fixture directory");
            p.clone()
        }
        None => {
            tmp = tempfile::tempdir().unwrap();
            tmp.path().to_path_buf()
        }
    };

    let idx = Index::open(&root).expect("Index::open for bench");
    // Fixed by the ladder's largest rung, not by the rung being built:
    // the vocabulary has to be the same at row 1 and row 5 000 000, or
    // growing a fixture would rewrite the corpus underneath the sizes
    // already measured. `Progress` records it and refuses a mismatch.
    let vocab = vocab_size(*ladder.last().expect("ladder is non-empty"));
    let mut built = Progress::load(&root, seed, vocab);
    let mut rng = SplitMix64::new(seed);
    println!("  vocabulary:   {vocab} words");
    if built > 0 {
        // Replay the generator without indexing anything. The number of
        // `next()` calls per row varies with the synthesized path depth,
        // so the stream cannot be seeked — only re-run. It is pure string
        // work and costs seconds even at millions of rows.
        let t0 = Instant::now();
        for _ in 0..built {
            let _ = synth_row(&mut rng, vocab);
        }
        println!(
            "  resuming at {built} rows (generator replayed in {:.1?})",
            t0.elapsed()
        );
    }

    let mut all_passed = true;

    for (rung, &target) in ladder.iter().enumerate() {
        if target > built {
            let before = built;
            let t0 = Instant::now();
            grow_fixture(&idx, &mut rng, &mut built, target, &root, seed, vocab);
            println!(
                "  built {target} rows (+{} in {:.1?})",
                target - before,
                t0.elapsed()
            );
        } else {
            println!("  {target} rows already present");
        }

        // Warm the trigram index at this size.
        let _ = execute(&idx, &parse("alpha").unwrap(), ExecOpts::default()).unwrap();

        if ladder.len() > 1 {
            println!("  --- {target} rows ---");
        }
        if !run_scenarios(&idx, ladder.len() > 1) {
            all_passed = false;
        }
        if rung + 1 < ladder.len() {
            println!();
        }
    }

    println!();
    if !all_passed {
        // Build-Guide §"Bench gate": CI fails the phase PR if the
        // bench regresses. Honoring it: a non-zero exit code surfaces
        // through cargo bench → CI.
        eprintln!(
            "Phase-5 perf gate: at least one scenario regressed past P50 ≤ 8 ms / P99 ≤ 16 ms."
        );
        if std::env::var("FREALLY_BENCH_GATE").as_deref() == Ok("1") {
            std::process::exit(2);
        }
    } else {
        println!("Phase-5 perf gate: all scenarios within budget.");
    }
}

/// Run every scenario against the index as it stands. Returns whether
/// all of them met the gate.
fn run_scenarios(idx: &Arc<Index>, in_ladder: bool) -> bool {
    let p50_target = Duration::from_millis(8);
    let p99_target = Duration::from_millis(16);
    let mut all_passed = true;
    for (label, q) in SCENARIOS.iter().chain(std::iter::once(&TYPING)) {
        let summary = if *label == TYPING.0 {
            bench_typing(idx, q, 200)
        } else {
            bench_query(idx, q, 200)
        };
        let p50_str = if summary.p50 <= p50_target {
            "OK"
        } else {
            all_passed = false;
            "FAIL"
        };
        let p99_str = if summary.p99 <= p99_target {
            "OK"
        } else {
            all_passed = false;
            "FAIL"
        };
        let indent = if in_ladder { "    " } else { "  " };
        println!(
            "{indent}{label:<14} P50 {:>8.2?} [{p50_str}]  P99 {:>8.2?} [{p99_str}]  hits {:>6}  cand {:>8}  surv {:>7}  seed {}",
            summary.p50,
            summary.p99,
            summary.hits,
            summary.candidates,
            summary.survivors,
            if summary.used_seed { "yes" } else { "NO" }
        );
    }
    all_passed
}

/// How many rows the fixture in `dir` already holds, and under which
/// seed.
///
/// Recorded rather than counted from the index, because `synth_path` can
/// collide and an upsert then leaves fewer rows than were emitted —
/// resuming from the row *count* would replay part of the stream and
/// produce a different fixture. The emitted count is the only number that
/// reproduces the generator exactly.
struct Progress;

impl Progress {
    fn path(dir: &std::path::Path) -> PathBuf {
        dir.join("bench-progress.json")
    }

    fn load(dir: &std::path::Path, seed: u64, vocab: usize) -> usize {
        let Ok(raw) = std::fs::read_to_string(Self::path(dir)) else {
            return 0;
        };
        let v: serde_json::Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(_) => return 0,
        };
        let recorded_seed = v.get("seed").and_then(|s| s.as_u64()).unwrap_or(0);
        // Two seeds in one directory would interleave two different
        // corpora into one index, and every number after that would be
        // measuring a fixture nobody can reproduce.
        assert_eq!(
            recorded_seed,
            seed,
            "fixture at {} was built with seed {recorded_seed}; refusing to extend it with seed {seed}",
            dir.display()
        );
        // Same reasoning as the seed, one level up: the vocabulary is
        // derived from the ladder's largest rung, so extending a fixture
        // built for 1 M up to 5 M would draw the new rows from a wider
        // word list than the old ones. The corpus would be two corpora,
        // and the sizes already measured would no longer describe it.
        let recorded_vocab = v.get("vocab").and_then(|s| s.as_u64()).unwrap_or(0) as usize;
        assert_eq!(
            recorded_vocab,
            vocab,
            "fixture at {} was built for a {recorded_vocab}-word vocabulary; \
             refusing to extend it with {vocab}. Delete it, or run the same ladder.",
            dir.display()
        );
        v.get("emitted").and_then(|e| e.as_u64()).unwrap_or(0) as usize
    }

    fn save(dir: &std::path::Path, seed: u64, emitted: usize, vocab: usize) {
        let body = serde_json::json!({ "seed": seed, "emitted": emitted, "vocab": vocab });
        let _ = std::fs::write(Self::path(dir), body.to_string());
    }
}

struct Summary {
    p50: Duration,
    p99: Duration,
    hits: usize,
    /// Rows the name index handed the filter. A FAIL is unactionable
    /// without this: it separates "the seed did not narrow anything" from
    /// "the seed narrowed fine and the work after it is slow".
    candidates: usize,
    survivors: usize,
    used_seed: bool,
}

fn bench_query(idx: &Arc<Index>, q: &str, samples: usize) -> Summary {
    let parsed = parse(q).expect("bench query parses");
    let mut hits = 0usize;
    let mut candidates = 0usize;
    let mut survivors = 0usize;
    let mut used_seed = false;
    let mut samples_v: Vec<Duration> = Vec::with_capacity(samples);
    for _ in 0..samples {
        let opts = ExecOpts::default();
        let t0 = Instant::now();
        let rs = execute(idx, &parsed, opts).expect("bench execute");
        let elapsed = t0.elapsed();
        hits = rs.rows().len();
        candidates = rs.stats.candidates;
        survivors = rs.stats.name_survivors;
        used_seed = rs.stats.used_seed;
        samples_v.push(elapsed);
    }
    samples_v.sort();
    let p50 = samples_v[samples / 2];
    let p99 = samples_v[(samples * 99 / 100).min(samples_v.len() - 1)];
    Summary {
        p50,
        p99,
        hits,
        candidates,
        survivors,
        used_seed,
    }
}

/// Time the final keystroke of typing `q` one character at a time.
///
/// The whole word is re-typed for every sample, so each measurement is a
/// full `r` → `re` → … sequence and the timed keystroke always refines a
/// set built by this same run. Timing a cache the previous *sample* left
/// behind would measure a repeated query, which is not what anybody does.
fn bench_typing(idx: &Arc<Index>, q: &str, samples: usize) -> Summary {
    let prefixes: Vec<_> = (1..=q.len())
        .map(|end| parse(&q[..end]).expect("bench prefix parses"))
        .collect();
    let (last, lead) = prefixes.split_last().expect("a non-empty query");
    let mut hits = 0usize;
    let mut candidates = 0usize;
    let mut survivors = 0usize;
    let mut narrowed = false;
    let mut samples_v: Vec<Duration> = Vec::with_capacity(samples);
    for _ in 0..samples {
        let mut narrowing = Narrowing::new();
        for p in lead {
            let _ = execute_narrowing(idx, None, &mut narrowing, p, ExecOpts::default())
                .expect("bench execute");
        }
        let t0 = Instant::now();
        let rs = execute_narrowing(idx, None, &mut narrowing, last, ExecOpts::default())
            .expect("bench execute");
        let elapsed = t0.elapsed();
        hits = rs.rows().len();
        candidates = rs.stats.candidates;
        survivors = rs.stats.name_survivors;
        narrowed = rs.stats.narrowed;
        samples_v.push(elapsed);
    }
    samples_v.sort();
    Summary {
        p50: samples_v[samples / 2],
        p99: samples_v[(samples * 99 / 100).min(samples_v.len() - 1)],
        hits,
        candidates,
        survivors,
        // The seed column reads "yes" when the row came from somewhere
        // other than a full scan, and a refinement is the strongest form
        // of that — it did not read the index at all.
        used_seed: narrowed,
    }
}

/// One synthetic row, drawn from `rng` in a fixed order.
///
/// Split out so the resume path can replay the generator without
/// indexing: `synth_path` consumes a variable number of `next()` calls
/// (the path depth is itself drawn from the stream), so the sequence
/// cannot be seeked, only re-run.
fn synth_row(rng: &mut SplitMix64, vocab: usize) -> JournalEvent {
    let path = synth_path(rng, vocab);
    let size = rng.next() % (50 * 1024 * 1024);
    let mtime_ns = synth_mtime_ns(rng);
    JournalEvent::Create {
        path,
        size,
        mtime_ns,
        ctime_ns: mtime_ns,
        attrs: 0,
    }
}

/// Extend the fixture from `*built` rows up to `target`.
///
/// Progress is recorded after every commit, so a killed run loses at most
/// one `COMMIT_BATCH` rather than the whole fixture — which is what the
/// 85-minute 5 M attempt lost.
#[allow(clippy::too_many_arguments)]
fn grow_fixture(
    idx: &Arc<Index>,
    rng: &mut SplitMix64,
    built: &mut usize,
    target: usize,
    dir: &std::path::Path,
    seed: u64,
    vocab: usize,
) {
    let mut batch: Vec<JournalEvent> = Vec::with_capacity(COMMIT_BATCH);
    while *built < target {
        batch.push(synth_row(rng, vocab));
        *built += 1;
        if batch.len() >= COMMIT_BATCH {
            idx.apply(&batch).expect("apply batch");
            batch.clear();
            idx.commit().expect("commit");
            Progress::save(dir, seed, *built, vocab);
        }
    }
    if !batch.is_empty() {
        idx.apply(&batch).expect("apply tail");
        idx.commit().expect("commit tail");
        Progress::save(dir, seed, *built, vocab);
    }
}

fn synth_path(rng: &mut SplitMix64, vocab: usize) -> PathBuf {
    let depth = (rng.next() % 4) + 2;
    let mut p = if cfg!(windows) {
        PathBuf::from("C:\\synth")
    } else {
        PathBuf::from("/synth")
    };
    for _ in 0..depth {
        // Directories draw from the same vocabulary, so `path:` has a
        // term of known frequency to search for rather than one of twenty
        // nouns that a twentieth of the disk sits under.
        p.push(draw_word(rng, vocab, RARE_DIR));
    }
    let stem = format!(
        "{}-{}-{:05}",
        draw_word(rng, vocab, RARE_TERM),
        draw_word(rng, vocab, RARE_DIR),
        rng.next() % 100_000
    );
    let ext = EXTS[(rng.next() as usize) % EXTS.len()];
    p.push(format!("{stem}.{ext}"));
    p
}

fn synth_mtime_ns(rng: &mut SplitMix64) -> i128 {
    const ANCHOR_NS: i128 = 1_704_067_200 * 1_000_000_000;
    const SPREAD_NS: i128 = 2 * 365 * 86_400 * 1_000_000_000;
    let off = (rng.next() % SPREAD_NS as u64) as i128;
    ANCHOR_NS + off
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(0x9E37_79B9_7F4A_7C15),
        }
    }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
