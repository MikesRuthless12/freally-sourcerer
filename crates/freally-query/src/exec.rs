//! Phase-5 filename-lens executor.
//!
//! Pipeline:
//!
//! 1. Plan the query (extract a trigram seed; classify which atoms are
//!    name-only vs. need full `FileRow` hydration).
//! 2. Stream `(file_id, name_lower)` candidates from the custom name
//!    index — either the trigram pre-filter or the live-row scan
//!    fall-back when there's no usable seed.
//! 3. Apply name-only predicates (literal / wildcard / regex) and the
//!    quick-filter extension test that doesn't need SQLite.
//! 4. Hydrate the survivors via `Store::get_many` (one statement per
//!    ~250 file_ids).
//! 5. Apply the rest of the predicates (size / date / path / parent /
//!    child / attrib / `ext:` modifier).
//! 6. Sort by `SortSpec`.
//!
//! `ResultSet` exposes both batch APIs (`first_batch` for the 16 ms
//! gate, `collect` for the tail) and an iterator. Phase-11's UI will
//! adopt streaming directly.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use std::borrow::Cow;
use std::cell::OnceCell;

use freally_audio::{AudioAttributes, AudioAttributesProvider};
use freally_index::{ContentHashes, DirStats, FileRow, Hashed, Index};
use freally_properties::{PropertyMap, PropertyProvider};
use freally_similarity::{SimilarNames, SimilarityOpts};

use crate::ast::{
    AudioPredicate, DateBound, DupeKey, EmptyKind, LensKind, ModifierKind, ModifierPredicate,
    PropertyPredicate, PropertyTest, Query, QueryNode, SizeOp, TextPattern,
};
use crate::error::QueryError;
use crate::narrowing::Narrowing;
use crate::opts::{ExecOpts, MatchMode, SortField, SortOrder, SortSpec};
use crate::parser;

const NS_PER_DAY: i64 = 86_400 * 1_000_000_000;

/// Plan summary — what the optimizer chose. Cached by the plan cache
/// (`PlanCache`) and surfaced in `ExecStats`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecPlan {
    /// Trigram seed (lowercase). Empty string means "no usable seed —
    /// scan every live row".
    pub seed: String,
    /// True if any predicate beyond name-only matching needs SQLite.
    pub needs_hydration: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecStats {
    pub candidates: usize,
    pub name_survivors: usize,
    pub final_hits: usize,
    pub used_seed: bool,
    /// How many rows matched, in total — not how many were returned.
    ///
    /// This is the number a status bar shows: Everything's "531,129
    /// objects" beside a first page of twenty-five rows. It counts every
    /// survivor the walk saw, whether or not the row was kept for the
    /// page.
    ///
    /// Exact unless [`ExecStats::truncated`] says otherwise.
    pub total_matches: usize,
    /// True when the candidate cap stopped the walk before it ran out of
    /// rows, so `total_matches` is a floor rather than a count. A caller
    /// showing it should render "100 000+" rather than a number it cannot
    /// stand behind.
    pub truncated: bool,
    /// True when the candidates came from the previous keystroke's
    /// survivors rather than from the index — see [`crate::Narrowing`].
    /// `candidates` then counts rows re-tested, not rows read out of the
    /// trigram postings.
    pub narrowed: bool,
    /// SRC-N22, `dupe:content`: how many files had another of their size
    /// to be compared with.
    pub content_candidates: usize,
    /// …and how many of them this pass ran out of time for. Asking again
    /// carries on; a file that cannot be read is never counted here.
    pub content_pending: usize,
}

#[derive(Debug, Clone)]
pub struct Hit {
    pub row: FileRow,
}

/// What a duplicate cluster has in common. Carries the *values*, not a
/// rendered string: the header row is localised and byte-formatted by
/// the UI (every other number in the app is), and the executor has no
/// business owning presentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DupeGroupKey {
    /// Shared file name, when the query grouped by name.
    pub name: Option<String>,
    /// Shared byte size, when the query grouped by size (or by content,
    /// which is never without it).
    pub size: Option<u64>,
    /// True when the members hold the same bytes (`dupe:content`).
    pub content: bool,
}

/// One cluster of duplicates (SRC-M07). Members are contiguous in
/// [`ResultSet::rows`], so the UI can render a header row followed by
/// `len` result rows without re-grouping client-side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DupeGroup {
    /// What the members share.
    pub key: DupeGroupKey,
    /// Index of the group's first row in [`ResultSet::rows`].
    pub start: usize,
    /// How many rows belong to this group.
    pub len: usize,
}

#[derive(Debug)]
pub struct ResultSet {
    rows: Vec<FileRow>,
    cursor: usize,
    pub plan: ExecPlan,
    pub stats: ExecStats,
    /// Duplicate clusters, when the query used the `dupe:` family.
    /// Empty for every other query.
    pub dupe_groups: Vec<DupeGroup>,
}

impl ResultSet {
    pub fn total(&self) -> usize {
        self.rows.len()
    }

    pub fn rows(&self) -> &[FileRow] {
        &self.rows
    }

    /// First-batch helper — returns up to `n` results then advances
    /// the cursor. Subsequent calls drain the tail. Phase 11's UI uses
    /// this to render the 16ms first-batch gate while streaming the
    /// rest into the same list.
    pub fn first_batch(&mut self, n: usize) -> Vec<FileRow> {
        let end = (self.cursor + n).min(self.rows.len());
        let out = self.rows[self.cursor..end].to_vec();
        self.cursor = end;
        out
    }

    /// Drain everything past the current cursor — pairs with
    /// [`first_batch`] for the streaming pattern. The unread tail is
    /// what the caller usually wants; `into_all_rows` is the escape
    /// hatch when the cursor doesn't matter.
    pub fn collect(mut self) -> Vec<FileRow> {
        let tail = self.rows.split_off(self.cursor);
        self.cursor = self.rows.len();
        tail
    }

    /// Return every hit regardless of cursor position. Equivalent to
    /// `rs.rows().to_vec()` minus the clone.
    pub fn into_all_rows(self) -> Vec<FileRow> {
        self.rows
    }
}

impl Iterator for ResultSet {
    type Item = FileRow;
    fn next(&mut self) -> Option<FileRow> {
        if self.cursor >= self.rows.len() {
            return None;
        }
        let r = self.rows[self.cursor].clone();
        self.cursor += 1;
        Some(r)
    }
}

/// Build an [`ExecPlan`] for a parsed query. Pure — no Index access —
/// so it can be cached (Build-Guide spec: 16-entry plan cache).
pub fn plan(q: &Query, _opts: &ExecOpts) -> ExecPlan {
    let seed = pick_seed(q.root());
    ExecPlan {
        seed,
        needs_hydration: needs_hydration(q.root()),
    }
}

/// Whether the only thing forcing this query to hydrate is a `path:`
/// the name index can answer from its own prefix table.
///
/// `path:` is a pre-filter rather than an answer, because a row whose
/// path did not decompose into prefix + name has no prefix and is waved
/// through for the hydrated pass to judge. But if a query's *only*
/// hydrating modifier is `path:`, and every row it actually kept did
/// decompose, then the name pass already answered it exactly — and
/// fetching those rows out of SQLite to re-derive the same answer is
/// wasted I/O. On the 1M-row bench that was 10 301 rows fetched to show
/// 1 000, and 14 ms of a 33 ms query.
///
/// Whether the survivors all decomposed is not known until the walk has
/// run, so this only reports that the *shape* of the query allows it;
/// [`execute_full`] makes the decision afterwards from the rows it saw.
/// Deciding from the rows rather than from an index-wide flag is what
/// makes it safe: a file indexed while the query was running cannot
/// change an answer about rows the query already looked at.
///
/// A `Not` anywhere disqualifies the query. `eval_name` waves a negation
/// of an undecidable modifier straight through, so hydration is what
/// really answers it, and working out which negations are exceptions is
/// not worth the chance of getting one wrong: declining here costs a
/// hydration that used to happen unconditionally.
fn hydration_is_only_path(node: &QueryNode) -> bool {
    fn walk(node: &QueryNode, saw_path: &mut bool) -> bool {
        match node {
            QueryNode::Not(_) => false,
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Path(_) => {
                    *saw_path = true;
                    true
                }
                _ => !needs_hydration(node),
            },
            QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().all(|p| walk(p, saw_path)),
            QueryNode::Lens { inner, .. } => walk(inner, saw_path),
            QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => true,
        }
    }
    let mut saw_path = false;
    walk(node, &mut saw_path) && saw_path
}

fn needs_hydration(node: &QueryNode) -> bool {
    match node {
        QueryNode::Modifier(m) => match &m.kind {
            ModifierKind::Path(_) | ModifierKind::Parent(_) => true,
            // The name index carries the extension, size, mtime and
            // attribute bits alongside every name, so these four are
            // decided during the candidate walk from the same values
            // SQLite would have returned. Before the columns existed
            // they forced a hydration of *every* survivor: `ext:json`
            // fetched 20 057 rows out of the store to show 1 000 of
            // them, which is why it benchmarked an order of magnitude
            // slower than a bare literal over the same corpus.
            ModifierKind::Size { .. }
            | ModifierKind::Date(_)
            | ModifierKind::Attrib(_)
            | ModifierKind::Ext(_) => false,
            // SRC-M23 — anchored on the filename, which the name index
            // already carries, so no hydration either.
            ModifierKind::Child(_) | ModifierKind::NamePrefix(_) | ModifierKind::NameSuffix(_) => {
                false
            }
            ModifierKind::Similar(_) => false,
            // Audio predicates need the FileRow's path + mtime_ns to
            // hit the AudioAttributesProvider.
            ModifierKind::Audio(_) => true,
            // SRC-N01 property predicates need the same two fields, for
            // the same reason.
            ModifierKind::Property(_) => true,
            // SRC-M07/M08 need the row's path (to key into `DirStats`),
            // size, and attrs — none of which the name index carries.
            ModifierKind::Empty(_)
            | ModifierKind::ChildCount { .. }
            | ModifierKind::DescendantCount { .. }
            | ModifierKind::Dupe(_) => true,
            // SRC-M14: the volume id lives on the SQLite row, not in
            // the name buffer.
            ModifierKind::Volume(_) => true,
            // Build 8: answered by the row's path, which the name index
            // does not carry.
            ModifierKind::Tag(_)
            | ModifierKind::Note(_)
            | ModifierKind::Collection(_)
            | ModifierKind::Snapshot(_) => true,
            // Build 9: a whole-set pass over hydrated rows (path, size).
            ModifierKind::Checksum { .. } => true,
            ModifierKind::Reserved { .. } => true,
        },
        // Quick filter shortcuts to `ext:` so it doesn't need full
        // hydration when used alone — the name index has the lower
        // name including its extension.
        QueryNode::QuickFilter(_) => false,
        QueryNode::Text(_) => false,
        QueryNode::True => false,
        QueryNode::Not(inner) => needs_hydration(inner),
        QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().any(needs_hydration),
        // Lens scopes are transparent for hydration — recurse into
        // the inner sub-query. `Content` is rejected at
        // `validate_supported`, so we never reach this for it.
        QueryNode::Lens { inner, .. } => needs_hydration(inner),
    }
}

/// The longest literal run a wildcard pattern requires.
///
/// `*` and `?` are the only metacharacters, and every segment between
/// them must appear verbatim in a matching name — so the longest one is a
/// sound trigram seed. `*report*.txt` yields `report`; `*.rs` yields
/// `.rs`, which is under three bytes and so seeds nothing, correctly.
fn wildcard_literal(raw: &str) -> String {
    trigram_sized(
        raw.split(['*', '?'])
            .max_by_key(|seg| seg.len())
            .unwrap_or(""),
    )
}

/// A seed the trigram index can actually use, or nothing.
///
/// Under three bytes there are no trigrams to intersect and
/// `emit_candidates` falls back to walking every live row — so a short
/// seed buys nothing *and* makes `ExecStats::used_seed` report `yes` for
/// a query that is really still scanning. Returning empty keeps that
/// statistic honest, which matters because it is the number the bench
/// prints and the one that says which scenarios still need work.
fn trigram_sized(s: &str) -> String {
    let lowered = s.to_lowercase();
    if lowered.len() < 3 {
        return String::new();
    }
    lowered
}

/// The literal prefix an anchored regex requires, if any.
///
/// Deliberately a small, conservative subset: a leading `^` followed by
/// characters that carry no regex meaning. Anything else ends the run.
/// Over-reading here would not produce a slow query, it would produce a
/// **wrong** one — the seed is a filter, so claiming a literal the
/// pattern does not actually require silently drops matching rows.
///
/// Two subtleties that make this correct rather than nearly correct:
///
/// - A quantifier makes the character before it optional (`^abc*` needs
///   only `ab`), so the run gives that character back before stopping.
///   `+` is the exception — one occurrence is still required.
/// - A backslash ends the run rather than being decoded. An escape can be
///   a character class or a literal, and telling them apart is exactly
///   the kind of cleverness that turns a fast path into a wrong answer.
/// - An alternation anywhere means the run may not be required at all
///   (`^draft|final` finds `final-two`), so there is no seed. Counting the
///   `|` inside a class or an escape too only costs a scan, never a row.
fn regex_literal_prefix(raw: &str) -> String {
    let Some(body) = raw.strip_prefix('^') else {
        return String::new();
    };
    if body.contains('|') {
        return String::new();
    }
    let mut lit = String::new();
    for ch in body.chars() {
        match ch {
            // No regex meaning, and common in file names.
            'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '-' | ' ' | '/' => lit.push(ch),
            // The preceding character can occur zero times (`{0,1}` as
            // much as `*`), so it is not required at all — hand it back.
            '*' | '?' | '{' => {
                lit.pop();
                break;
            }
            // One occurrence is still required, so keep what we have.
            '+' => break,
            // Every other character — including the escape — ends it.
            _ => break,
        }
    }
    trigram_sized(&lit)
}

/// Pick the longest substring every matching name must contain, for the
/// trigram pre-filter. An empty result means "no usable seed" and the
/// executor falls through to walking every live row.
///
/// Every contributor here has to be a substring the query *requires*, not
/// merely one it often has: a seed is a filter, so a literal the pattern
/// does not really demand silently drops matching rows. Wildcards and
/// anchored regexes contribute through `wildcard_literal` and
/// `regex_literal_prefix`, which take that obligation seriously.
fn pick_seed(node: &QueryNode) -> String {
    fn collect(node: &QueryNode, out: &mut Vec<String>) {
        match node {
            QueryNode::Text(TextPattern::Literal(l)) => out.push(l.to_lowercase()),
            // A wildcard's literal segments and an anchored regex's
            // literal prefix are both required substrings of any name
            // that matches, so they seed trigrams exactly as a bare
            // literal does. Without this, `*.rs` and `regex:^report-`
            // walked every live row in the index.
            QueryNode::Text(TextPattern::Wildcard { raw, .. }) => out.push(wildcard_literal(raw)),
            QueryNode::Text(TextPattern::Regex { raw, .. }) => out.push(regex_literal_prefix(raw)),
            QueryNode::And(parts) => parts.iter().for_each(|p| collect(p, out)),
            QueryNode::Or(_) => {
                // OR breaks the seed monotonicity — bail on a seed and
                // let the executor scan. A smarter optimizer (Phase 13)
                // unions per-disjunct candidate sets; Phase 5 keeps it
                // simple to ship the gate.
            }
            QueryNode::Modifier(m) => match &m.kind {
                // SRC-M23 — an anchored needle is still a literal
                // substring of the name, so it seeds trigrams just as
                // well as `name:` does.
                ModifierKind::Child(c)
                | ModifierKind::NamePrefix(c)
                | ModifierKind::NameSuffix(c) => out.push(c.to_lowercase()),
                // `ext:json` means the name ends in `.json`, so the
                // dotted extension is a required substring and seeds
                // trigrams. This is the scenario that gained most: `ext:`
                // needs hydration, so before this it hydrated every one
                // of the candidates it had no way to narrow.
                //
                // **Exactly one** extension. `ext:json;txt` is a union,
                // and seeding on either half would filter out the other
                // half's matches — a wrong answer, not a slow one.
                ModifierKind::Ext(exts) if exts.len() == 1 => {
                    out.push(format!(".{}", exts[0].to_ascii_lowercase()))
                }
                _ => {}
            },
            QueryNode::QuickFilter(_) | QueryNode::True | QueryNode::Not(_) => {}
            // Lens scopes are transparent for seed picking — the
            // inner literal (if any) still drives trigram routing.
            QueryNode::Lens { inner, .. } => collect(inner, out),
        }
    }
    let mut cands = Vec::new();
    collect(node, &mut cands);
    cands
        .into_iter()
        .max_by_key(|s| s.len())
        .unwrap_or_default()
}

/// Run a parsed query against an open index. The Build Guide's
/// Phase-5 contract: emit the first 32 hits within 16ms on a 5M-file
/// dataset; stream the tail in the same `ResultSet` until `limit`.
///
/// This entry-point does not provide a similarity index. Queries that
/// reference a `similar:` modifier surface
/// `QueryError::SimilarityIndexUnavailable` so callers see a typed
/// error rather than empty results. Use [`execute_with`] to wire a
/// `SimilarityIndex` in. Audio-bearing queries surface
/// `QueryError::AudioProviderUnavailable` for the same reason; use
/// [`execute_with_audio`] to supply an `AudioAttributesProvider`.
pub fn execute(idx: &Index, q: &Query, opts: ExecOpts) -> Result<ResultSet, QueryError> {
    execute_with(idx, None, q, opts)
}

/// Run a parsed query with an optional similarity-index reference.
/// Mirrors [`execute`] for the filename-only case; routes any query
/// containing a top-level `similar:` modifier through the supplied
/// `SimilarityIndex`. Phase 6's surface — Phase 11's UI calls this
/// directly with `Some(sim_idx)` so the magic-moment lens grouping
/// works.
pub fn execute_with(
    idx: &Index,
    similarity: Option<&dyn SimilarNames>,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    execute_with_audio(idx, similarity, None, q, opts)
}

/// Phase-9 entry point. Adds an optional [`AudioAttributesProvider`]
/// so audio-bearing queries (`lufs:` / `codec:` / `length:` / `rate:` /
/// `silence:` / `dr:`) filter against the audio cache. When the AST
/// has no audio modifier the parameter is ignored — there is no
/// performance penalty for a non-audio query.
pub fn execute_with_audio(
    idx: &Index,
    similarity: Option<&dyn SimilarNames>,
    audio: Option<&dyn AudioAttributesProvider>,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    execute_with_catalogs(idx, similarity, audio, None, q, opts)
}

/// Everything the executor can be handed beyond the index itself.
///
/// One borrow bundle rather than four positional parameters. SRC-N01
/// is the fourth provider, and `execute_full(idx, sim, audio, props,
/// catalogs, narrow, q, opts)` is a signature nobody can read — the
/// three-`None` call sites in the daemon were already a place to put an
/// argument in the wrong slot and have it compile.
///
/// `Default` is "no lens wired", which is what the filename-only
/// entry points pass.
#[derive(Clone, Copy, Default)]
pub struct Lenses<'a> {
    /// Phase 6 — LSH near-duplicate index for `similar:`.
    pub similarity: Option<&'a dyn SimilarNames>,
    /// Phase 9 — the audio attribute cache for `lufs:` and friends.
    pub audio: Option<&'a dyn AudioAttributesProvider>,
    /// SRC-N01 — the property cache for `width:`, `author:`, …
    pub properties: Option<&'a dyn PropertyProvider>,
    /// SRC-M14 — the catalog registry, so `volume:` can be typed as a
    /// drive's name rather than as its id.
    pub catalogs: Option<&'a dyn VolumeCatalogs>,
    /// SRC-N22 — the content hashes, for `dupe:content`.
    pub content: Option<&'a dyn ContentHashes>,
    /// Build 8 — what a person gave their files, for `tag:`, `note:` and
    /// `collection:`. `None` reads the index's own, once per search.
    pub annotations: Option<&'a freally_index::Annotations>,
    /// Build 9 (TASK-051) — the files each snapshot a search names holds,
    /// for `snapshot:`. `None` reads the index's own, once per search.
    pub snapshots: Option<&'a freally_index::SnapshotPaths>,
}

/// SRC-N01 entry point — the widest one. Everything else in this module
/// delegates here with the lenses it was given.
pub fn execute_with_lenses(
    idx: &Index,
    lenses: Lenses<'_>,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    execute_full(idx, lenses, None, q, opts)
}

/// [`execute_narrowing`] with lenses. The daemon's search-as-you-type
/// path: a property query is usually the previous keystroke plus a
/// character, and it should get the narrowing cache like every other
/// query rather than falling off it because it mentions `width:`.
pub fn execute_narrowing_with_lenses(
    idx: &Index,
    lenses: Lenses<'_>,
    narrow: &mut Narrowing,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    execute_full(idx, lenses, Some(narrow), q, opts)
}

/// SRC-M14 entry point. Adds the catalog registry so `volume:` can be
/// written the way a person thinks about a drive — `volume:orange` for
/// "Orange WD 4TB" — instead of only as the internal volume id.
///
/// Without a registry the modifier still works, matching the needle
/// against the row's volume id directly; that is the shape the CLI and
/// the test harnesses use.
pub fn execute_with_catalogs(
    idx: &Index,
    similarity: Option<&dyn SimilarNames>,
    audio: Option<&dyn AudioAttributesProvider>,
    catalogs: Option<&dyn VolumeCatalogs>,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    execute_with_lenses(
        idx,
        Lenses {
            similarity,
            audio,
            catalogs,
            ..Lenses::default()
        },
        q,
        opts,
    )
}

/// Search-as-you-type entry point. Carries a [`Narrowing`] across
/// keystrokes so a query that only extends the previous one re-tests its
/// survivors instead of walking the index again.
///
/// Identical results to [`execute`] — the narrowing is a cache, and
/// every query it cannot prove is a narrowing falls through to the normal
/// path. Callers that hold one per search session get the speedup;
/// callers that do not are unaffected.
pub fn execute_narrowing(
    idx: &Index,
    catalogs: Option<&dyn VolumeCatalogs>,
    narrow: &mut Narrowing,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    execute_narrowing_with_lenses(
        idx,
        Lenses {
            catalogs,
            ..Lenses::default()
        },
        narrow,
        q,
        opts,
    )
}

fn execute_full(
    idx: &Index,
    lenses: Lenses<'_>,
    mut narrow: Option<&mut Narrowing>,
    q: &Query,
    opts: ExecOpts,
) -> Result<ResultSet, QueryError> {
    // Build 8: one snapshot of the index's annotations for the whole
    // search, taken only when the search asks about them.
    let notes;
    let lenses = if lenses.annotations.is_none() && has_annotation_anywhere(q.root()) {
        notes = idx.annotations().snapshot();
        Lenses {
            annotations: Some(&notes),
            ..lenses
        }
    } else {
        lenses
    };
    // Build 9 (TASK-051): the snapshots the search names, read once.
    let held;
    let lenses = match snapshot_names(q.root()) {
        names if lenses.snapshots.is_none() && !names.is_empty() => {
            held = idx.snapshots().paths_of(names.iter().map(String::as_str));
            Lenses {
                snapshots: Some(&held),
                ..lenses
            }
        }
        _ => lenses,
    };
    // Resolved once per query, not per row: a needle maps to the same
    // handful of volume ids for every candidate.
    let volumes = resolve_volume_needles(q.root(), lenses.catalogs);
    validate_supported(q)?;
    // Phase 10: optimize the AST before planning so the executor's
    // AND iter().all() short-circuit picks up the cheap predicates
    // first. The original `q` is not mutated; the executor uses the
    // optimized clone for the rest of the pipeline.
    let optimized = crate::optimizer::optimize(q);
    // SRC-N05: `length:` asks about a file's duration, and two lenses
    // can answer that. Rewriting the tree once here is what keeps every
    // walk below — the provider gates, `needs_hydration`, the per-row
    // evaluator — free of a special case for it.
    let optimized = alias_length(&optimized, lenses);
    let q = &optimized;
    if has_audio_anywhere(q.root()) && lenses.audio.is_none() {
        return Err(QueryError::AudioProviderUnavailable);
    }
    if has_property_anywhere(q.root()) && lenses.properties.is_none() {
        return Err(QueryError::PropertyProviderUnavailable);
    }
    // `similar:` ranks names near one word; the dupe family groups the
    // whole result. The similarity route has no grouping pass, so the
    // dupe nodes would reach the per-row evaluator (found 2026-11-22).
    if groups_duplicates(q) && has_similar_anywhere(q.root()) {
        return Err(QueryError::DupeWithSimilar);
    }
    // A checksum is a whole-set pass too, and the similarity route has
    // none: beside `similar:` it reached the per-row matcher, a debug
    // assertion and a silent miss in a release build (Gemini's review,
    // B-36).
    if has_similar_anywhere(q.root()) && !collect_checksums(q.root()).is_empty() {
        return Err(QueryError::ChecksumWithSimilar);
    }
    if let Some(needle) = top_level_similar(q.root()) {
        return execute_similar(idx, lenses, q, &opts, needle, &volumes);
    }
    if has_similar_anywhere(q.root()) {
        // Phase 6 only routes Similar in the root or as a direct child
        // of a top-level AND. Anywhere else (NOT, OR, deeper nesting)
        // is rejected loudly so the UI can surface the limitation.
        return Err(QueryError::UnsupportedSimilarPosition);
    }
    // SRC-M07 carries the same positional rule for the same reason: the
    // dupe family is resolved as a whole-set post-pass, so a `dupe:`
    // buried under OR / NOT would silently mean something other than
    // what it reads like.
    let dupe_keys = collect_dupe_keys(q.root());
    // Count, don't just detect: `dupe:name !size-dupe:` collects one
    // top-level key, so an `is_empty()` guard would wave the buried one
    // through — and `strip_dupe_nodes` would then rewrite it to `True`,
    // silently returning zero hits with no error.
    if count_dupe_nodes(q.root()) != dupe_keys.len() {
        return Err(QueryError::UnsupportedDupePosition);
    }
    // Build 9 (TASK-053): checksums are a whole-set pass too, under the
    // same positional rule.
    let checks = collect_checksums(q.root());
    if misplaced_checksums(q.root()) {
        return Err(QueryError::UnsupportedChecksumPosition);
    }
    if (dupe_keys.contains(&DupeKey::Content) || !checks.is_empty()) && lenses.content.is_none() {
        return Err(QueryError::ContentHashesUnavailable);
    }
    // With the keys harvested, the `dupe:` nodes have said everything
    // they have to say; strip them so the per-row evaluator never sees
    // a predicate it cannot answer.
    // `strip_dupe_nodes` already rebuilds the tree, and so does
    // `normalize_needles`; borrowing between them keeps it to one clone
    // on the common path instead of two.
    let stripped;
    let base = if dupe_keys.is_empty() && checks.is_empty() {
        q.root()
    } else {
        stripped = strip_dupe_nodes(q.root());
        &stripped
    };
    // Both per-row passes read needles off this tree, so the ladder runs
    // here once rather than inside the matchers once per row.
    let per_row_root = normalize_needles(base, &opts.match_mode);
    let plan = plan(q, &opts);
    // `match_path` widens the search target from the lowercased
    // filename to the full path. The name index only has filenames, so
    // a trigram seed extracted from the query text would silently miss
    // path-only hits ("projects" hitting `/synth/projects/alpha.md`).
    // Phase 13 adds a path-trigram side index; for Phase 5 we drop down
    // to the live-row scan when the toggle is on. We deliberately do
    // NOT mutate `plan.seed` here — the plan is shared via `PlanCache`
    // and must stay invariant under the query string alone, so that
    // toggling `match_path` between two callers with the same query
    // doesn't poison each other's cached plan.
    // SRC-M23 had the same problem for a different reason: ignoring
    // punctuation or whitespace rewrites the text before comparing, so
    // the trigrams of the *raw* name no longer describe what the needle
    // asks for. Those modes now seed from a parallel set of postings
    // built over stripped names instead of dropping to a full scan —
    // see `NameIndex::for_each_seed_candidate_named`.
    let seedable = !plan.seed.is_empty() && !opts.match_mode.match_path;
    let use_stripped_seed = seedable && opts.match_mode.rewrites_text();
    // Hydration is needed when any predicate beyond name-only matching
    // applies (size / date / path / parent / attrib / ext / audio
    // modifier) or when `match_path` widens the target to the full path.
    // Match Case needs `FileRow.name`, which only hydration provides —
    // the name buffer is lowercased.
    let needs_full =
        plan.needs_hydration || opts.match_mode.match_path || opts.match_mode.match_case;
    // Limit pushdown. When nothing after the name pass can drop a row and
    // the sort reads the one column the name buffer already carries, the
    // page that survives the sort can be picked *before* hydrating — a
    // thousand rows instead of every survivor. Which fields qualify is
    // `name_order_serves`'s answer, not a second list here.
    // `path:` may turn out to have been decided during the walk — see
    // [`hydration_is_only_path`]. That is not known yet, so the survivor
    // names are collected on the chance of it and the decision is made
    // below, once the walk can say whether every survivor had a prefix.
    // The two modes below are also the two that set `skip_name_filter`,
    // which would leave the survivors unfiltered and the walk with no
    // opinion to hold. Its third cause, an audio-only route, carries an
    // audio modifier — and that hydrates, so `hydration_is_only_path`
    // has already said no.
    let path_may_decide = needs_full
        && !opts.match_mode.match_path
        && !opts.match_mode.match_case
        && hydration_is_only_path(&per_row_root);
    let may_push = (!needs_full || path_may_decide)
        && dupe_keys.is_empty()
        && checks.is_empty()
        && opts.limit > 0
        && name_order_serves(opts.sort.field);
    // Set when a surviving row had no path prefix, so `path:` could not
    // be decided for it and the hydrated pass has to run after all.
    let mut path_undecided = false;
    let mut survivors_ids: Vec<u64> = Vec::new();
    // Survivor names, for the pushdown only — nothing else pays for them.
    //
    // One flat buffer with an end offset per name, not a `String` each.
    //
    // **Contiguous is the load-bearing word, and it has now cost two
    // rewrites to learn.** Both replacements looked strictly better on
    // paper and both benchmarked worse, for the same reason:
    //
    // * A bounded top-`limit` **heap** built during the walk — one
    //   comparison per survivor instead of a partitioning pass, and a
    //   name copied only when it earns a place. Its thousand `String`s
    //   are scattered, so every comparison chases a pointer. Survivor-side
    //   cost 3.6 ms → 4.2 ms at a million rows.
    // * **Row ids** with the comparator reading names out of the packed
    //   heap in place — no copy at all. But `select_nth` runs ~2.5
    //   comparisons per element and each one gathers *two* names at random
    //   row ids, so a 97 000-survivor query took a quarter of a million
    //   random reads across a 28 MB working set. `literal-hot` went
    //   22.3 ms → 41.6 ms at a million rows; every scenario with more
    //   survivors than `limit` regressed and every scenario with fewer
    //   did not, which is the signature that names the comparator.
    //
    // The copy is not the expensive part. The *access pattern* is: this
    // buffer is written once in survivor order and then read sequentially,
    // and neither replacement could say that. Do not re-derive either.
    let mut names_buf = String::new();
    let mut names_end: Vec<u32> = Vec::new();
    let mut stats = ExecStats {
        used_seed: seedable,
        ..ExecStats::default()
    };

    // The dupe family decides membership from the whole set: a file
    // whose only partner falls past the cap is not truncated, it is
    // reclassified as a singleton and dropped. Truncating the *output*
    // (via `opts.limit`) is fine; truncating the input is not.
    let cap = if opts.candidate_cap == 0 || !dupe_keys.is_empty() {
        usize::MAX
    } else {
        opts.candidate_cap
    };

    let evaluator = NameEvaluator::new(&per_row_root, &opts);

    // Phase 10 lens routing: an audio-only / similarity-only query
    // has no name-side predicate to filter by, so the per-row name
    // evaluation is a no-op. We skip it entirely — the per-row test
    // would still return `true`, but the call cost is non-zero. The
    // optimizer's `is_audio_only_route` hands us this hint.
    // Match Case joins the list for a structural reason: the name index
    // stores lowercased keys and nothing else, so the pre-filter has no
    // cased text to test against. Left in, it rejected every row before
    // hydration could look at the real name — `Report` with Match Case on
    // returned nothing at all. The trigram seed still applies, because it
    // is built from the lowercased needle and so selects a superset of
    // the cased answer; only the per-row test has to wait.
    let skip_name_filter = opts.match_mode.match_case
        || opts.match_mode.match_path
        || crate::optimizer::is_audio_only_route(q.root());

    // Change 2 — incremental narrowing. A query this run can seed the
    // *next* keystroke with, and possibly answer from the last one. Both
    // directions need the same three facts: the query is one bare
    // literal, the name pass actually filtered on it, and Whole Word is
    // off. See `crate::narrowing` for why each matters.
    let sole = sole_literal(&per_row_root)
        .filter(|_| narrow.is_some() && !skip_name_filter && !opts.match_mode.whole_word);
    let generation = idx.mutation_generation();
    // Survivor keys, kept only when this run can seed the next keystroke.
    let mut keys_buf: Vec<u8> = Vec::new();
    let mut keys_end: Vec<u32> = Vec::new();
    // Whether the candidate walk stopped at the cap. A truncated set is
    // a sample, so it must not be cached — see `crate::narrowing`.
    let mut truncated = false;
    let refined = sole.and_then(|needle| {
        narrow
            .as_deref_mut()?
            .take_refinable(needle, &opts.match_mode, generation)
    });

    if let Some(prev) = refined {
        let needle = sole.expect("refined implies a sole literal");
        let mm = &opts.match_mode;
        // The guard proved the query is one literal, so the re-test is
        // that literal and nothing else. This is `eval_name`'s
        // `QueryNode::Text` arm with the pattern already destructured —
        // going back through the evaluator would need the index columns,
        // which the cache does not keep and does not need to.
        let hit =
            |bytes: &[u8]| std::str::from_utf8(bytes).is_ok_and(|t| literal_match(t, needle, mm));
        for (i, &fid) in prev.ids.iter().enumerate() {
            stats.candidates += 1;
            let key = prev.key_at(i);
            let (name, phonetic) = split_phonetic(key);
            let phon = if mm.match_phonetic { phonetic } else { None };
            if hit(name) || phon.is_some_and(hit) {
                survivors_ids.push(fid);
                if may_push {
                    names_buf.push_str(&String::from_utf8_lossy(name));
                    names_end.push(names_buf.len() as u32);
                }
                keys_buf.extend_from_slice(key);
                keys_end.push(keys_buf.len() as u32);
            }
        }
        stats.narrowed = true;
        // The rows came from the cache, not the postings.
        stats.used_seed = false;
    } else if seedable {
        let mut collect = |row: freally_index::name_index::NameRow<'_>| {
            stats.candidates += 1;
            // The stored key may carry SRC-M12 readings; only the
            // name half is the row's identity, so that is what
            // sorting and hydration see.
            let cand = NameCand::from_row(row);
            if skip_name_filter || evaluator.matches(&cand) {
                survivors_ids.push(row.file_id);
                if path_may_decide && row.prefix().is_none() {
                    path_undecided = true;
                }
                if may_push {
                    names_buf.push_str(&String::from_utf8_lossy(cand.name));
                    names_end.push(names_buf.len() as u32);
                }
                if sole.is_some() {
                    keys_buf.extend_from_slice(row.key);
                    keys_end.push(keys_buf.len() as u32);
                }
            }
        };
        if use_stripped_seed {
            let seed = freally_index::name_index::seed_key(&plan.seed);
            idx.name_index()
                .for_each_seed_candidate_named(&seed, cap, &mut collect);
        } else {
            idx.name_index()
                .for_each_candidate_named(&plan.seed, cap, &mut collect);
        }
        // The seeded walk caps *candidates* and does not report having
        // stopped, so reaching the cap is the only signal there is. It
        // over-reports by one walk in the rare case the postings held
        // exactly `cap` rows, which costs a slower keystroke and cannot
        // be wrong.
        truncated = stats.candidates >= cap;
    } else if let Some(exts) = (!seedable)
        .then(|| required_extensions(&per_row_root))
        .flatten()
    {
        // No trigram seed, but the query cannot match outside this
        // extension set — so read the extension column instead of every
        // row.
        //
        // `cap` still applies, and for a filter like Everything's Audio it
        // bites: a union matching a fifth of the disk reaches 100 000
        // candidates long before it runs out of rows, so the count the UI
        // shows is the cap rather than the truth. Everything reports the
        // real total — 531 129 objects in the user's screenshot — because
        // it keeps its result set as indices and never materialises names.
        // Matching that means separating "how many matched" from "which
        // page to show", which the executor does not do yet.
        let mut collect = |row: freally_index::name_index::NameRow<'_>| {
            stats.candidates += 1;
            let cand = NameCand::from_row(row);
            if skip_name_filter || evaluator.matches(&cand) {
                survivors_ids.push(row.file_id);
                if path_may_decide && row.prefix().is_none() {
                    path_undecided = true;
                }
                if may_push {
                    names_buf.push_str(&String::from_utf8_lossy(cand.name));
                    names_end.push(names_buf.len() as u32);
                }
                if sole.is_some() {
                    keys_buf.extend_from_slice(row.key);
                    keys_end.push(keys_buf.len() as u32);
                }
            }
        };
        idx.name_index().for_each_with_ext(&exts, cap, &mut collect);
        truncated = cap != 0 && stats.candidates >= cap;
    } else {
        let mut emitted = 0usize;
        idx.name_index().for_each_live(|row| {
            stats.candidates += 1;
            if emitted >= cap {
                truncated = true;
                return false;
            }
            let cand = NameCand::from_row(row);
            if skip_name_filter || evaluator.matches(&cand) {
                survivors_ids.push(row.file_id);
                if path_may_decide && row.prefix().is_none() {
                    path_undecided = true;
                }
                if may_push {
                    names_buf.push_str(&String::from_utf8_lossy(cand.name));
                    names_end.push(names_buf.len() as u32);
                }
                if sole.is_some() {
                    keys_buf.extend_from_slice(row.key);
                    keys_end.push(keys_buf.len() as u32);
                }
                emitted += 1;
            }
            true
        });
    }
    stats.name_survivors = survivors_ids.len();
    // What a status bar shows. Distinct from `final_hits`, which is the
    // size of the page, and from `candidates`, which counts rows looked
    // at rather than rows that matched. Counted again below when the
    // hydrated pass or `dupe:` can drop survivors.
    stats.total_matches = survivors_ids.len();
    stats.truncated = truncated;

    // Every survivor had a prefix, so the name pass answered `path:`
    // exactly and the hydrated pass has nothing to add.
    let path_decided = path_may_decide && !path_undecided;
    let needs_full = needs_full && !path_decided;
    let push_limit = may_push && !needs_full;

    // Seed the next keystroke. Only a complete set is cacheable: one cut
    // short by the cap would hand its missing rows to every query that
    // narrows from it.
    if let (Some(needle), Some(n)) = (sole, narrow)
        && !truncated
    {
        n.store(crate::narrowing::State {
            needle: needle.clone(),
            mode: opts.match_mode,
            generation,
            ids: survivors_ids.clone(),
            keys: keys_buf,
            ends: keys_end,
        });
    }

    // Hydrate via SQLite — every survivor, or under the pushdown only the
    // page the name sort keeps. `select_nth_unstable_by` partitions
    // instead of sorting, so picking that page costs O(n) comparisons
    // rather than the O(n log n) the full sort spent on ten times as many
    // rows, each of them an order of magnitude wider than an index.
    let i64_ids: Vec<i64> = if push_limit && survivors_ids.len() > opts.limit {
        // `names_end` holds one end offset per name, so a name starts
        // where the previous one ended. The buffer is only ever appended
        // to, so every slice is on a char boundary.
        let name_at = |i: usize| -> &str {
            let start = if i == 0 { 0 } else { names_end[i - 1] as usize };
            &names_buf[start..names_end[i] as usize]
        };
        // The same `name_order` `sort_rows` uses, read off the lowercased
        // names the name index already holds. One definition, so the page
        // this picks is the page that sort would have kept.
        let cmp = |&a: &usize, &b: &usize| {
            name_order(
                (name_at(a), survivors_ids[a] as i64),
                (name_at(b), survivors_ids[b] as i64),
                opts.sort,
            )
        };
        let mut order: Vec<usize> = (0..survivors_ids.len()).collect();
        order.select_nth_unstable_by(opts.limit - 1, cmp);
        order.truncate(opts.limit);
        order.iter().map(|&i| survivors_ids[i] as i64).collect()
    } else {
        survivors_ids.iter().map(|&u| u as i64).collect()
    };
    let mut rows: Vec<FileRow> = idx.store().get_many(&i64_ids)?;
    let dirs = dir_stats_for(idx, q.root())?;
    if needs_full {
        // Phase 9: collect audio rows that survive the non-audio
        // predicates first, then loop one more time to apply audio
        // predicates. Splitting the work keeps the hot path
        // (filename-only queries) free of audio-cache lookups, and
        // means audio-only queries pay one cache lookup per surviving
        // row rather than per-candidate.
        rows = filter_hydrated(
            rows,
            &per_row_root,
            &opts.match_mode,
            lenses,
            &dirs,
            &volumes,
        )?;
    }

    // SRC-M07: the dupe family is a set predicate, so it resolves after
    // every per-row predicate has narrowed the candidates. Grouping
    // supplies its own ordering (members contiguous under their
    // cluster), which is why it replaces `sort_rows` rather than
    // running before it.
    // Build 9 (TASK-053): checksums read last, over what every other
    // predicate kept.
    if let (false, Some(hashes)) = (checks.is_empty(), lenses.content) {
        keep_checksums(
            &mut rows,
            &checks,
            hashes,
            opts.wide_checksums_ok,
            &mut stats,
        )?;
    }
    let dupe_groups = if dupe_keys.is_empty() {
        sort_rows(&mut rows, opts.sort);
        Vec::new()
    } else {
        group_duplicates(&mut rows, &dupe_keys, opts.sort, lenses.content, &mut stats)
    };
    // Without the pushdown every survivor was hydrated, so what is left
    // is what every predicate kept. ⛔ Not the name pass's count: found
    // 2026-11-18, `srcfx loop:yes` showed one row and "21 results".
    if !push_limit {
        stats.total_matches = rows.len();
    }

    if opts.limit > 0 && rows.len() > opts.limit {
        rows.truncate(opts.limit);
    }
    let dupe_groups = clamp_groups(dupe_groups, rows.len());
    stats.final_hits = rows.len();

    Ok(ResultSet {
        rows,
        cursor: 0,
        plan,
        stats,
        dupe_groups,
    })
}

/// Does any modifier in the tree satisfy `pred`? One walk for every
/// "is this kind of predicate present" question the executor asks.
fn any_modifier(node: &QueryNode, pred: &dyn Fn(&ModifierKind) -> bool) -> bool {
    match node {
        QueryNode::Modifier(m) => pred(&m.kind),
        QueryNode::Not(inner) => any_modifier(inner, pred),
        QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().any(|p| any_modifier(p, pred)),
        QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => false,
        QueryNode::Lens { inner, .. } => any_modifier(inner, pred),
    }
}

/// The index-wide directory shape — derived (and memoized on the index)
/// only when the parsed query asks an emptiness question. Every other
/// query gets the empty shape, whose `counts()` reports zeroes and which
/// nothing will consult.
fn dir_stats_for(idx: &Index, root: &QueryNode) -> Result<Arc<DirStats>, QueryError> {
    if !needs_dir_stats(root) {
        return Ok(Arc::new(DirStats::default()));
    }
    Ok(idx.dir_stats()?)
}

fn needs_dir_stats(node: &QueryNode) -> bool {
    any_modifier(node, &|k| {
        matches!(
            k,
            ModifierKind::Empty(_)
                | ModifierKind::ChildCount { .. }
                | ModifierKind::DescendantCount { .. }
        )
    })
}

/// Collect the `dupe:` keys that sit at the root or as direct children
/// of a top-level AND — the only positions [`validate_supported`]
/// allows. Multiple keys compose (`dupe:name size-dupe:` keeps rows
/// that share both).
/// Build 9 (TASK-053): past this many files, or this many bytes, the rest of
/// the search leaves to read for a checksum, the person is asked first.
pub const WIDE_CHECKSUM_FILES: usize = 10_000;
pub const WIDE_CHECKSUM_BYTES: u64 = 10 * 1024 * 1024 * 1024;

/// The checksum terms at the root or as a top-level AND child, each once.
fn collect_checksums(node: &QueryNode) -> Vec<(freally_index::Algorithm, String)> {
    let mut out: Vec<(freally_index::Algorithm, String)> = Vec::new();
    let mut push = |m: &ModifierPredicate| {
        if let ModifierKind::Checksum { algorithm, prefix } = &m.kind {
            let term = (*algorithm, prefix.clone());
            if !out.contains(&term) {
                out.push(term);
            }
        }
    };
    match node {
        QueryNode::Modifier(m) => push(m),
        QueryNode::And(parts) => {
            for p in parts {
                if let QueryNode::Modifier(m) = p {
                    push(m);
                }
            }
        }
        _ => {}
    }
    out
}

/// Whether a checksum node stands anywhere but where [`collect_checksums`]
/// reads them (the root, or a top-level AND child): every node in the tree
/// counted against those placed, so one buried under OR or NOT is refused
/// rather than quietly stripped.
fn misplaced_checksums(node: &QueryNode) -> bool {
    fn anywhere(node: &QueryNode) -> usize {
        match node {
            QueryNode::Modifier(m) => usize::from(matches!(m.kind, ModifierKind::Checksum { .. })),
            QueryNode::Not(inner) | QueryNode::Lens { inner, .. } => anywhere(inner),
            QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().map(anywhere).sum(),
            QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => 0,
        }
    }
    fn is_checksum(node: &QueryNode) -> bool {
        matches!(node, QueryNode::Modifier(m) if matches!(m.kind, ModifierKind::Checksum { .. }))
    }
    let placed = match node {
        QueryNode::And(parts) => parts.iter().filter(|p| is_checksum(p)).count(),
        other => usize::from(is_checksum(other)),
    };
    anywhere(node) != placed
}

/// Build 9 (TASK-053): keep the rows whose checksums start as asked. Only
/// files with bytes, on this machine (never a folder, an empty file, a cloud
/// placeholder or a link), in path order so a pass that runs out of time
/// carries on with the same files; what it did not reach is counted in
/// [`ExecStats::content_pending`] and left out until the next pass.
fn keep_checksums(
    rows: &mut Vec<FileRow>,
    checks: &[(freally_index::Algorithm, String)],
    hashes: &dyn ContentHashes,
    wide_ok: bool,
    stats: &mut ExecStats,
) -> Result<(), QueryError> {
    rows.retain(|r| {
        !is_directory(r) && r.size > 0 && freally_index::content_hash::readable_here(r.attrs)
    });
    let bytes: u64 = rows.iter().map(|r| r.size).sum();
    if !wide_ok && (rows.len() > WIDE_CHECKSUM_FILES || bytes > WIDE_CHECKSUM_BYTES) {
        return Err(QueryError::ChecksumTooWide {
            files: rows.len(),
            bytes,
        });
    }
    rows.sort_by(|a, b| a.path.cmp(&b.path));
    stats.content_candidates += rows.len();
    let deadline = Instant::now() + CONTENT_PASS_BUDGET;
    let mut pending = 0usize;
    rows.retain(|r| {
        let mut keep = true;
        for (algorithm, prefix) in checks {
            match hashes.checksum(&r.path, r.size, r.mtime_ns, *algorithm, deadline) {
                freally_index::Checked::Done(hex) if hex.starts_with(prefix.as_str()) => {}
                freally_index::Checked::Later => {
                    pending += 1;
                    return false;
                }
                _ => keep = false,
            }
        }
        keep
    });
    stats.content_pending += pending;
    Ok(())
}

fn collect_dupe_keys(node: &QueryNode) -> Vec<DupeKey> {
    let mut out = Vec::new();
    let mut push = |k: DupeKey| {
        if !out.contains(&k) {
            out.push(k);
        }
    };
    match node {
        QueryNode::Modifier(m) => {
            if let ModifierKind::Dupe(k) = &m.kind {
                push(*k);
            }
        }
        QueryNode::And(parts) => {
            for p in parts {
                if let QueryNode::Modifier(m) = p
                    && let ModifierKind::Dupe(k) = &m.kind
                {
                    push(*k);
                }
            }
        }
        _ => {}
    }
    out
}

/// Whether the query groups duplicates (any of the `dupe:` family,
/// anywhere): a whole-set question, which some routes cannot answer.
pub fn groups_duplicates(q: &Query) -> bool {
    count_dupe_nodes(q.root()) > 0
}

/// How many `dupe:` nodes the tree holds, anywhere. Compared against
/// the count [`collect_dupe_keys`] could reach so a node in an
/// unsupported position is rejected rather than quietly stripped.
fn count_dupe_nodes(node: &QueryNode) -> usize {
    match node {
        QueryNode::Modifier(m) => usize::from(matches!(m.kind, ModifierKind::Dupe(_))),
        QueryNode::Not(inner) => count_dupe_nodes(inner),
        QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().map(count_dupe_nodes).sum(),
        QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => 0,
        QueryNode::Lens { inner, .. } => count_dupe_nodes(inner),
    }
}

/// Replace every `dupe:` node with [`QueryNode::True`].
///
/// The dupe family is resolved as a whole-set post-pass, so the per-row
/// evaluator must not see it — and "not per-row" is better expressed by
/// the AST node that already means identity than by a `=> true` arm
/// buried in `eval_modifier`. With this rewrite, `eval_modifier` can
/// fail loud on a `Dupe` the way it already does for `Similar` and
/// `Reserved`.
fn strip_dupe_nodes(node: &QueryNode) -> QueryNode {
    match node {
        QueryNode::Modifier(m)
            if matches!(
                m.kind,
                ModifierKind::Dupe(_) | ModifierKind::Checksum { .. }
            ) =>
        {
            QueryNode::True
        }
        QueryNode::Not(inner) => QueryNode::Not(Box::new(strip_dupe_nodes(inner))),
        QueryNode::And(parts) => QueryNode::And(parts.iter().map(strip_dupe_nodes).collect()),
        QueryNode::Or(parts) => QueryNode::Or(parts.iter().map(strip_dupe_nodes).collect()),
        QueryNode::Lens { kind, inner } => QueryNode::Lens {
            kind: *kind,
            inner: Box::new(strip_dupe_nodes(inner)),
        },
        other => other.clone(),
    }
}

/// SRC-N22: how long one pass of `dupe:content` may read. What it does
/// not reach is counted in [`ExecStats::content_pending`], and the next
/// pass carries on from the kept hashes, so the app asks again until
/// nothing is left (its status bar shows how far it has got).
pub const CONTENT_PASS_BUDGET: Duration = Duration::from_millis(1_500);

/// Keep only rows that share their key with at least one other row, and
/// reorder them so each cluster is contiguous. Directories are dropped:
/// two folders with the same name and a meaningless `size` are not
/// duplicate *files*, and reporting them would bury the real hits.
fn group_duplicates(
    rows: &mut Vec<FileRow>,
    keys: &[DupeKey],
    sort: SortSpec,
    content: Option<&dyn ContentHashes>,
    stats: &mut ExecStats,
) -> Vec<DupeGroup> {
    let shape = DupeShape::of(keys);
    let mut buckets: HashMap<String, Vec<FileRow>> = HashMap::new();
    for row in rows.drain(..) {
        if is_directory(&row) {
            continue;
        }
        // SRC-N22: bytes are compared only where there are some, on this
        // machine: never an empty file, a cloud placeholder or a link.
        if shape.by_content
            && (row.size == 0 || !freally_index::content_hash::readable_here(row.attrs))
        {
            continue;
        }
        buckets.entry(shape.key_of(&row)).or_default().push(row);
    }

    // Singletons aren't duplicates. Ordering the survivors by key is
    // what makes the output stable for a given input — insertion order
    // would depend on the candidate stream.
    let mut order: Vec<String> = buckets
        .iter()
        .filter(|(_, members)| members.len() > 1)
        .map(|(k, _)| k.clone())
        .collect();
    order.sort();

    let mut clusters: Vec<Vec<FileRow>> = order
        .into_iter()
        .map(|key| buckets.remove(&key).expect("key came from `buckets`"))
        .collect();
    if shape.by_content
        && let Some(hashes) = content
    {
        let deadline = Instant::now() + CONTENT_PASS_BUDGET;
        clusters = clusters
            .into_iter()
            .flat_map(|members| split_by_content(members, hashes, deadline, stats))
            .collect();
    }

    let mut groups = Vec::with_capacity(clusters.len());
    for mut members in clusters {
        sort_rows(&mut members, sort);
        groups.push(DupeGroup {
            key: shape.describe(&members[0]),
            start: rows.len(),
            len: members.len(),
        });
        rows.append(&mut members);
    }
    groups
}

/// SRC-N22: one cluster of same-size files split into the groups whose
/// bytes are the same: by the hash of their first 64 KiB, then, for the
/// heads that agree, by the whole file's (a file no bigger than its head
/// was read whole already). The same files are asked first on every pass.
fn split_by_content(
    mut members: Vec<FileRow>,
    hashes: &dyn ContentHashes,
    deadline: Instant,
    stats: &mut ExecStats,
) -> Vec<Vec<FileRow>> {
    use freally_index::content_hash::HEAD_BYTES;
    stats.content_candidates += members.len();
    members.sort_by(|a, b| a.path.cmp(&b.path));
    let size = members[0].size;
    let mut out = Vec::new();
    let heads = by_hash(
        members,
        |r| hashes.head(&r.path, r.size, r.mtime_ns, deadline),
        &mut stats.content_pending,
    );
    for same_head in heads.into_values().filter(|g| g.len() > 1) {
        if size <= HEAD_BYTES {
            out.push(same_head);
            continue;
        }
        let wholes = by_hash(
            same_head,
            |r| hashes.full(&r.path, r.size, r.mtime_ns, deadline),
            &mut stats.content_pending,
        );
        out.extend(wholes.into_values().filter(|g| g.len() > 1));
    }
    out
}

/// Rows by their hash, in hash order. A row the time ran out for is
/// counted in `pending`; one that cannot be read is left out.
fn by_hash(
    rows: Vec<FileRow>,
    mut hash: impl FnMut(&FileRow) -> Hashed,
    pending: &mut usize,
) -> std::collections::BTreeMap<freally_index::Digest, Vec<FileRow>> {
    let mut out: std::collections::BTreeMap<freally_index::Digest, Vec<FileRow>> =
        Default::default();
    for row in rows {
        match hash(&row) {
            Hashed::Done(digest) => out.entry(digest).or_default().push(row),
            Hashed::Later => *pending += 1,
            Hashed::Unreadable => {}
        }
    }
    out
}

/// Which components a `dupe:` query groups by, resolved once per query
/// rather than re-walking `keys` for every row.
#[derive(Debug, Clone, Copy)]
struct DupeShape {
    by_name: bool,
    by_size: bool,
    /// SRC-N22: the same bytes, which also means the same size.
    by_content: bool,
}

impl DupeShape {
    fn of(keys: &[DupeKey]) -> Self {
        Self {
            by_name: keys
                .iter()
                .any(|k| matches!(k, DupeKey::Name | DupeKey::NameSize)),
            by_size: keys
                .iter()
                .any(|k| matches!(k, DupeKey::Size | DupeKey::NameSize)),
            by_content: keys.contains(&DupeKey::Content),
        }
    }

    /// Rows land in the same cluster when every requested component
    /// matches. `\u{0}` separates the components so a name ending in
    /// digits can't collide with a name plus a size.
    fn key_of(self, row: &FileRow) -> String {
        use std::fmt::Write as _;
        let mut key = String::with_capacity(row.name_lower.len() + 24);
        if self.by_name {
            key.push_str(&row.name_lower);
        }
        key.push('\u{0}');
        if self.by_size || self.by_content {
            let _ = write!(key, "{}", row.size);
        }
        key
    }

    fn describe(self, sample: &FileRow) -> DupeGroupKey {
        DupeGroupKey {
            name: self.by_name.then(|| sample.name.clone()),
            size: (self.by_size || self.by_content).then_some(sample.size),
            content: self.by_content,
        }
    }
}

/// Drop or shorten groups that fall past `len` after the `limit`
/// truncation, so every `DupeGroup` still describes a real slice of the
/// row vector.
fn clamp_groups(groups: Vec<DupeGroup>, len: usize) -> Vec<DupeGroup> {
    groups
        .into_iter()
        .filter_map(|mut g| {
            if g.start >= len {
                return None;
            }
            g.len = g.len.min(len - g.start);
            Some(g)
        })
        .collect()
}

/// The `SortField::Name` ordering, over a lowercased name and the row id
/// that breaks its ties.
///
/// Called from two places that **must** agree: `sort_rows`, which orders
/// hydrated rows, and the limit pushdown in `execute_with_catalogs`,
/// which picks the page to hydrate from the name index's own keys. If
/// they disagree the pushdown keeps a different set of tied rows than the
/// sort would have — a silently wrong result page, not an error.
///
/// The id is an `i64` because `FileRow::file_id` is: a file id is a
/// 64-bit **hash**, so roughly half of them are negative, and comparing
/// the `u64` the name index stores sends exactly those to the top.
/// Writing this twice is how that got in the first time.
///
/// Direction is applied last, after the tie-break, because `sort_rows`
/// reverses its whole comparator for `Desc` — including the tie-break.
fn name_order(a: (&str, i64), b: (&str, i64), spec: SortSpec) -> Ordering {
    let text = if spec.natural {
        crate::natural::natural_cmp(a.0, b.0)
    } else {
        a.0.cmp(b.0)
    };
    let o = text.then_with(|| a.1.cmp(&b.1));
    match spec.order {
        SortOrder::Asc => o,
        SortOrder::Desc => o.reverse(),
    }
}

/// Whether [`name_order`] alone can decide this sort — i.e. whether the
/// limit pushdown is possible at all. Kept next to it so "which fields
/// the name buffer can serve" has one answer rather than two.
fn name_order_serves(field: SortField) -> bool {
    matches!(field, SortField::Name | SortField::Relevance)
}

fn sort_rows(rows: &mut [FileRow], spec: SortSpec) {
    // SRC-M24 — every string column goes through the same comparator, so
    // "sort by natural order" does not quietly mean "only the name
    // column".
    let text = |a: &str, b: &str| -> Ordering {
        if spec.natural {
            crate::natural::natural_cmp(a, b)
        } else {
            a.cmp(b)
        }
    };
    let cmp = |a: &FileRow, b: &FileRow| -> Ordering {
        match spec.field {
            // `Relevance` is only meaningful inside the similarity-lens
            // path (which sorts by Jaccard before calling here). On the
            // generic Phase-5 path it degrades to Name — matches the
            // Phase 11 UI's "Sort by Relevance" fallback for non-
            // similarity queries.
            // Delegated so the pushdown and this cannot drift; the
            // direction is re-applied by `name_order` and unwound here,
            // because every other arm below gets its direction from the
            // single reversal at the bottom of this function.
            SortField::Name | SortField::Relevance => {
                let o = name_order(
                    (&a.name_lower, a.file_id),
                    (&b.name_lower, b.file_id),
                    spec,
                );
                return match spec.order {
                    SortOrder::Asc => o,
                    SortOrder::Desc => o.reverse(),
                };
            }
            // With natural sort off this stays `PathBuf::cmp`, which
            // orders by component rather than by byte — the ordering
            // this column has always had. Natural sort has to read the
            // path as text to see the digit runs at all, so the two
            // branches are not just "same order, digits aware"; that is
            // the one column where the toggle changes more than digits.
            // `to_string_lossy` per comparison would be O(n log n)
            // conversions of both operands — on Windows a full WTF-8
            // validity scan each time. The keys are built once below.
            SortField::Path => a.path.cmp(&b.path),
            SortField::Size => a.size.cmp(&b.size),
            SortField::Date => a.mtime_ns.cmp(&b.mtime_ns),
            // Phase 5 collapses voidtools' "Type" (display-name from
            // the OS file-association — `Folder`, `JPEG image`, …)
            // onto raw extension. Phase 11's settings + extractor
            // registry restore the distinction; until then both sort
            // keys behave identically and the UI must label the two
            // entries separately for parity with Everything.
            // Extensionless files keep sorting first, which is what
            // `Option::cmp` did before.
            SortField::Type | SortField::Ext => match (a.ext.as_deref(), b.ext.as_deref()) {
                (Some(x), Some(y)) => text(x, y),
                (x, y) => x.is_some().cmp(&y.is_some()),
            },
        }
        // Ties used to fall back on whatever order `Store::get_many`
        // returned, which is SQLite's business and not stable across a
        // change of limit. `file_id` makes this a total order — which is
        // what lets the limit pushdown above pick exactly the page this
        // would have sorted to the front.
        .then_with(|| a.file_id.cmp(&b.file_id))
    };
    // SRC-M24 — the path column is the one case that needs a string it
    // does not already have. Decorate-sort-undecorate so each row is
    // converted once rather than once per comparison; with natural sort
    // off, `PathBuf::cmp` needs no key at all.
    if spec.natural && spec.field == SortField::Path {
        let asc = spec.order == SortOrder::Asc;
        // One conversion per row instead of two per comparison.
        let mut keyed: Vec<(String, FileRow)> = rows
            .iter()
            .cloned()
            .map(|r| (r.path.to_string_lossy().into_owned(), r))
            .collect();
        keyed.sort_by(|(x, a), (y, b)| {
            let o = crate::natural::natural_cmp(x, y).then_with(|| a.file_id.cmp(&b.file_id));
            if asc { o } else { o.reverse() }
        });
        for (slot, (_, row)) in rows.iter_mut().zip(keyed) {
            *slot = row;
        }
        return;
    }
    match spec.order {
        SortOrder::Asc => rows.sort_by(cmp),
        SortOrder::Desc => rows.sort_by(|a, b| cmp(a, b).reverse()),
    }
}

struct NameEvaluator<'a> {
    root: &'a Prepared,
    opts: &'a ExecOpts,
}

impl<'a> NameEvaluator<'a> {
    fn new(root: &'a Prepared, opts: &'a ExecOpts) -> Self {
        Self { root, opts }
    }

    /// Name-side eval over one candidate as the name index holds it.
    /// Modifiers that still need SQLite return true (the full pass
    /// filters them out later); the ones the index has columns for are
    /// decided here.
    ///
    /// `NameCand::phonetic` carries SRC-M12's readings for a CJK name.
    /// Only text predicates consult it — `ext:` and the quick filters
    /// read the extension column, because `文件.txt`'s reading has no
    /// extension and matching one against it would be nonsense.
    fn matches(&self, cand: &NameCand<'_>) -> bool {
        eval_name(self.root, cand, &self.opts.match_mode)
    }
}

/// Split a stored name-index key into `(name, phonetic)`.
///
/// SRC-M12 stores CJK names as `name` + separator + readings; every
/// other name is returned unchanged with `None`.
fn split_phonetic(key: &[u8]) -> (&[u8], Option<&[u8]>) {
    const SEP: u8 = freally_index::phonetic::PHONETIC_SEP as u8;
    match key.iter().position(|&b| b == SEP) {
        Some(i) => (&key[..i], Some(&key[i + 1..])),
        None => (key, None),
    }
}

/// SRC-M14. Supplies the executor with the volume ids a user-typed
/// `volume:` needle refers to. Implemented by `freally-indexd` over its
/// catalog registry; the executor never learns what a catalog is.
pub trait VolumeCatalogs {
    /// Volume ids whose catalog name or id matches `needle`. An empty
    /// result means "no catalog matches", which is a query that
    /// legitimately returns nothing.
    fn resolve(&self, needle: &str) -> Vec<String>;
}

/// The registry used when a caller supplies none: a needle stands for
/// itself, so `volume:win-d` matches that volume id directly.
///
/// This exists so the predicate has exactly one shape. Branching inside
/// the evaluator on "was a registry wired?" would mean the CLI and the
/// tests exercise a different `volume:` than the daemon ships — the
/// branch that reaches users being the one with the least coverage.
struct IdentityCatalogs;

impl VolumeCatalogs for IdentityCatalogs {
    fn resolve(&self, needle: &str) -> Vec<String> {
        vec![needle.to_string()]
    }
}

/// Every `volume:` needle in a query, mapped to the volume ids it
/// resolved to.
type VolumeNeedles = std::collections::HashMap<String, Vec<String>>;

/// Walk the AST once and pre-resolve each distinct `volume:` needle.
fn resolve_volume_needles(
    root: &QueryNode,
    catalogs: Option<&dyn VolumeCatalogs>,
) -> VolumeNeedles {
    let identity = IdentityCatalogs;
    let catalogs: &dyn VolumeCatalogs = catalogs.unwrap_or(&identity);
    let mut out = VolumeNeedles::new();
    fn walk(node: &QueryNode, catalogs: &dyn VolumeCatalogs, out: &mut VolumeNeedles) {
        match node {
            QueryNode::Modifier(m) => {
                if let ModifierKind::Volume(needle) = &m.kind {
                    if !out.contains_key(needle) {
                        out.insert(needle.clone(), catalogs.resolve(needle));
                    }
                }
            }
            QueryNode::Not(inner) | QueryNode::Lens { inner, .. } => walk(inner, catalogs, out),
            QueryNode::And(parts) | QueryNode::Or(parts) => {
                for p in parts {
                    walk(p, catalogs, out);
                }
            }
            QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => {}
        }
    }
    walk(root, catalogs, &mut out);
    out
}

/// Apply the post-hydration predicate filter, including the per-row
/// audio-attribute and property lookups when the query asks for them.
///
/// Whether it asks is read off the tree here rather than passed in:
/// they are two `bool`s derived from two things this already has, and
/// threading them through was what pushed this past the argument count
/// clippy is willing to read.
fn filter_hydrated(
    rows: Vec<FileRow>,
    root: &Prepared,
    mm: &MatchMode,
    lenses: Lenses<'_>,
    dirs: &DirStats,
    volumes: &VolumeNeedles,
) -> Result<Vec<FileRow>, QueryError> {
    let hydrator = RowHydrator::new(root, mm, lenses, dirs, volumes);
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        if hydrator.matches(&r, |root, row, ctx| eval_full(root, row, ctx)) {
            out.push(r);
        }
    }
    Ok(out)
}

/// Builds one row's [`EvalCtx`] and runs a matcher against it.
///
/// Two call sites — the trigram path and the similarity path — used to
/// carry byte-identical copies of this, thirty-odd lines each, differing
/// only in which matcher they ended with. Adding SRC-N01's property
/// lookup meant editing both, which is exactly how the next lens would
/// have been added to one of them.
struct RowHydrator<'a> {
    root: &'a Prepared,
    mm: &'a MatchMode,
    lenses: Lenses<'a>,
    dirs: &'a DirStats,
    volumes: &'a VolumeNeedles,
    /// Whether the audio cache is worth asking, decided once for the
    /// whole query rather than once per row.
    needs_audio: bool,
}

impl<'a> RowHydrator<'a> {
    fn new(
        root: &'a Prepared,
        mm: &'a MatchMode,
        lenses: Lenses<'a>,
        dirs: &'a DirStats,
        volumes: &'a VolumeNeedles,
    ) -> Self {
        Self {
            root,
            mm,
            lenses,
            dirs,
            volumes,
            needs_audio: has_audio_anywhere(root) && lenses.audio.is_some(),
        }
    }

    fn matches(
        &self,
        row: &FileRow,
        eval: impl Fn(&Prepared, &FileRow, &EvalCtx<'_>) -> bool,
    ) -> bool {
        let path_lower = if self.mm.match_path {
            Some(row.path.to_string_lossy().to_lowercase())
        } else {
            None
        };
        // Audio is fetched eagerly and properties lazily, and the
        // difference is not an oversight: an audio predicate is the
        // reason its query ran, while a property one is often the far
        // side of an `Or` that the audio half already answered.
        let attrs: Option<AudioAttributes> = if self.needs_audio {
            let provider = self.lenses.audio.expect("audio provider checked at entry");
            // A file the analyser cannot read (a video with no sound track,
            // a damaged file, one past its time budget) is this row's
            // unknown, never the query's failure: it matches no audio
            // predicate and every other row is still answered. With `?`
            // here, one such file in scope failed the whole query, and the
            // daemon reports a failed query as no matches (found
            // 2026-11-17 by the app leg). The property lens has promised
            // the same since SRC-N01.
            match provider.get(&row.path, row.mtime_ns) {
                Ok(attrs) => attrs,
                Err(e) => {
                    tracing::debug!(
                        error = %e,
                        path = %row.path.display(),
                        "audio analysis failed for one row"
                    );
                    None
                }
            }
        } else {
            None
        };
        let phonetic = if self.mm.match_phonetic {
            freally_index::phonetic::phonetic_keys(&row.name_lower)
        } else {
            None
        };
        let ctx = EvalCtx {
            mm: self.mm,
            path_lower: path_lower.as_deref(),
            parent_lower: OnceCell::new(),
            audio: attrs.as_ref(),
            properties: self.lenses.properties,
            props: OnceCell::new(),
            dirs: self.dirs,
            volumes: self.volumes,
            phonetic: phonetic.as_deref(),
            annotations: self.lenses.annotations,
            snapshots: self.lenses.snapshots,
        };
        eval(self.root, row, &ctx)
    }
}

/// Everything a per-row predicate needs beyond the row itself. All four
/// fields are invariant across one row's whole evaluation, so they
/// travel as one borrowed struct rather than as four positional
/// arguments threaded through two recursive evaluators.
struct EvalCtx<'a> {
    mm: &'a MatchMode,
    /// The row's lowercased full path, when `match_path` widened the
    /// text target. `None` means "match against the name".
    path_lower: Option<&'a str>,
    /// The row's lowercased parent *component*, computed on first use.
    ///
    /// `path_lower` cannot stand in: `parent:` matches the last component
    /// only, so `parent:docs` must not be satisfied by `/docs/a/b.txt`.
    /// Lazy rather than computed alongside `path_lower` because it is worth
    /// nothing to the queries that carry no `parent:` — which is nearly all
    /// of them — and a second walk of the tree to find out is more code than
    /// this. Once per row either way, however many `parent:` terms there are.
    parent_lower: OnceCell<Option<String>>,
    audio: Option<&'a AudioAttributes>,
    /// SRC-N01. The provider, and this row's properties once something
    /// has actually asked for them.
    ///
    /// Lazy for the same reason `parent_lower` is, and it matters more:
    /// a property lookup is a lock and — on a cache miss — a header
    /// read. `length:>3:00` becomes `Or([audio, duration])`, and on a
    /// music library the audio half answers every row, so an eager
    /// fetch would read an MP4 header per row and throw all of it away.
    properties: Option<&'a dyn PropertyProvider>,
    props: OnceCell<Option<Arc<PropertyMap>>>,
    dirs: &'a DirStats,
    /// SRC-M12 readings for the row's name, when the toggle is on and
    /// the name holds CJK.
    ///
    /// Derived per row here rather than read from the name index: this
    /// pass works from hydrated SQLite records, whose `name_lower` is
    /// the bare name. Without it the hydrated pass would re-test the
    /// text predicate against a name the reading matched and throw the
    /// row away again.
    phonetic: Option<&'a str>,
    /// SRC-M14 `volume:` needles already resolved to volume ids.
    volumes: &'a VolumeNeedles,
    /// Build 8: what a person gave their files, when the search asks.
    annotations: Option<&'a freally_index::Annotations>,
    /// Build 9: the files the snapshots the search names hold.
    snapshots: Option<&'a freally_index::SnapshotPaths>,
}

/// Put every literal needle in the tree through [`normalized`] once, up
/// front, instead of once per candidate row.
///
/// The needle is invariant for the whole query while the target changes
/// every row, so the needle is the half of each comparison that can be
/// hoisted out of the loop. On a query that falls back to a full scan —
/// which is every query under Ignore Punctuation until the stripped key
/// lands — that is one normalization instead of several million.
///
/// This does not live on the cached `ExecPlan`. `PlanCache` keys on the
/// query string alone while the ladder depends on the match mode, so two
/// callers running one query under different modes would poison each
/// other's entry. That is a property of the cache as written rather than
/// a law — the key could grow — but the cache has no production callers
/// today, so widening it would be speculative work on dead code.
///
/// `path:` and `parent:` take the case fold only. Their matchers never
/// folded diacritics or honoured the SRC-M23 modes, and quietly widening
/// them here would be a behaviour change wearing a refactor's clothes.
/// A query tree whose literal needles have already been through
/// [`normalized`].
///
/// Every matcher assumes this: `literal_match`, `substring_match` and
/// `anchored_match` normalize the *target* and compare the needle as
/// given. That contract used to be prose in half a dozen comment blocks
/// and enforced nowhere, so a third execution path that assembled an
/// `EvalCtx` by hand would get quietly wrong answers rather than a
/// compile error — `Café` would simply stop matching `cafe`, and no test
/// would catch it, because the suite drives the two prepared entry
/// points. Now the per-row evaluators will not accept anything else.
///
/// [`normalize_needles`] is the only way to build one.
#[derive(Debug)]
struct Prepared(QueryNode);

impl std::ops::Deref for Prepared {
    type Target = QueryNode;
    fn deref(&self) -> &QueryNode {
        &self.0
    }
}

fn normalize_needles(node: &QueryNode, mm: &MatchMode) -> Prepared {
    Prepared(normalize_node(node, mm))
}

fn normalize_node(node: &QueryNode, mm: &MatchMode) -> QueryNode {
    // One ladder for every needle on the tree. `child:` and the anchored
    // pair used to have their own, folding case unconditionally because
    // the name index they ran against had no case to match; now that
    // Match Case routes them at the hydrated row they fold on the same
    // terms a bare term does, which makes the two rules one rule.
    let fold = |s: &String| normalized(s, mm).into_owned();
    let pathish = pathish_mode(mm);
    let fold_pathish = |s: &String| normalized(s, &pathish).into_owned();
    match node {
        QueryNode::Text(TextPattern::Literal(l)) => QueryNode::Text(TextPattern::Literal(fold(l))),
        QueryNode::Modifier(m) => {
            let kind = match &m.kind {
                ModifierKind::Child(c) => ModifierKind::Child(fold(c)),
                ModifierKind::NamePrefix(c) => ModifierKind::NamePrefix(fold(c)),
                ModifierKind::NameSuffix(c) => ModifierKind::NameSuffix(fold(c)),
                // See `pathish_mode`. Their targets below run the same mode,
                // so needle and target still agree.
                ModifierKind::Path(p) => ModifierKind::Path(fold_pathish(p)),
                ModifierKind::Parent(p) => ModifierKind::Parent(fold_pathish(p)),
                other => other.clone(),
            };
            QueryNode::Modifier(crate::ast::ModifierPredicate { kind })
        }
        QueryNode::Not(inner) => QueryNode::Not(Box::new(normalize_node(inner, mm))),
        QueryNode::And(parts) => {
            QueryNode::And(parts.iter().map(|p| normalize_node(p, mm)).collect())
        }
        QueryNode::Or(parts) => {
            QueryNode::Or(parts.iter().map(|p| normalize_node(p, mm)).collect())
        }
        QueryNode::Lens { kind, inner } => QueryNode::Lens {
            kind: *kind,
            inner: Box::new(normalize_node(inner, mm)),
        },
        // A regex's case is the pattern's to carry: with Match Case off it
        // is compiled again, once a query, ignoring case, so `IMG_\d`
        // finds `img_0001.jpg` as a plain term would. A wildcard too: it
        // was always compiled ignoring case, so Match Case did nothing for
        // it (Gemini's review, B-35).
        QueryNode::Text(TextPattern::Regex { raw, compiled }) if !mm.match_case => {
            match ignoring_case(compiled) {
                Some(ci) => QueryNode::Text(TextPattern::Regex {
                    raw: raw.clone(),
                    compiled: ci,
                }),
                None => node.clone(),
            }
        }
        // A wildcard is built again from what was typed, under the mode:
        // its case as above, and its accents folded as the name's are
        // (`folded`), or `*café*` would never find `café`, whose name is
        // matched as `cafe` with Match Diacritics off (B-33).
        QueryNode::Text(TextPattern::Wildcard { raw, .. }) => {
            let spelled = folded(Cow::Borrowed(raw.as_str()), mm);
            match crate::parser::wildcard_to_regex(&spelled, !mm.match_case) {
                Ok(re) => QueryNode::Text(TextPattern::Wildcard {
                    raw: raw.clone(),
                    compiled: std::sync::Arc::new(re),
                }),
                Err(_) => node.clone(),
            }
        }
        // Wildcards and regexes carry a compiled pattern rather than a
        // needle, and quick filters carry no text at all.
        QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => node.clone(),
    }
}

/// `compiled` again, ignoring case. It compiled once already; the same
/// pattern with a flag cannot fail, but if it did, the case-sensitive
/// reading is the one to keep (`None`).
fn ignoring_case(compiled: &regex::Regex) -> Option<std::sync::Arc<regex::Regex>> {
    regex::RegexBuilder::new(compiled.as_str())
        .case_insensitive(true)
        .build()
        .ok()
        .map(std::sync::Arc::new)
}

/// Can this subtree be decided from the name buffer alone?
///
/// `eval_name` answers "true" for anything it cannot decide, so the
/// full post-hydration pass gets to see the row. Under `NOT` that
/// convention inverts into "false" — a definite reject — and the row
/// never reaches the pass that could actually answer. So a negation
/// over an undecidable subtree has to let the row through instead.
fn name_decidable(node: &QueryNode) -> bool {
    match node {
        QueryNode::Modifier(m) => matches!(
            m.kind,
            ModifierKind::Child(_)
                | ModifierKind::NamePrefix(_)
                | ModifierKind::NameSuffix(_)
                | ModifierKind::Ext(_)
                // Answerable from the name index's columns, so a
                // negation of one is safe to decide here too. This list
                // is the inverse of `needs_hydration`'s and has to stay
                // that way: a modifier that hydrates but reads as
                // decidable would be answered from a row nobody
                // fetched.
                | ModifierKind::Size { .. }
                | ModifierKind::Date(_)
                | ModifierKind::Attrib(_)
        ),
        QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => true,
        QueryNode::Not(inner) => name_decidable(inner),
        QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().all(name_decidable),
        QueryNode::Lens { inner, .. } => name_decidable(inner),
    }
}

/// The extension set a query *requires*, when it requires one.
///
/// A query that must match one of a handful of extensions can be answered
/// by scanning the name index's extension column instead of walking every
/// row — see [`freally_index::name_index::NameIndex::for_each_with_ext`].
/// This is the shape Everything's Audio and Compressed filters have, and
/// the shape that has no trigram seed available: a union of sixty
/// extensions cannot seed on one of them without dropping the other
/// fifty-nine's matches.
///
/// Only a **required** conjunct counts. Under an `Or` the extension test
/// is one alternative among several, so rows failing it can still match;
/// under a `Not` it is the rows *outside* the set that qualify. Either
/// would turn a scan of the set into a wrong answer rather than a slow
/// one, so both give up.
fn required_extensions(node: &QueryNode) -> Option<Vec<String>> {
    match node {
        QueryNode::Modifier(m) => match &m.kind {
            ModifierKind::Ext(exts) if !exts.is_empty() => Some(exts.clone()),
            _ => None,
        },
        QueryNode::QuickFilter(qf) => {
            Some(qf.extensions().iter().map(|e| (*e).to_string()).collect())
        }
        // Every arm of an AND must hold, so any one of them that names an
        // extension set bounds the whole query. The first is as good as
        // any: they would have to agree to both be satisfiable.
        QueryNode::And(parts) => parts.iter().find_map(required_extensions),
        QueryNode::Lens { inner, .. } => required_extensions(inner),
        _ => None,
    }
}

/// The one bare literal a query consists of, or `None` if it is
/// anything else at all.
///
/// Read off the *prepared* tree, so the needle returned has already been
/// through the normalization ladder — which is what makes
/// "`repor` is a substring of `report`" mean the same thing as
/// "every name matching `report` matches `repor`".
fn sole_literal(node: &QueryNode) -> Option<&String> {
    match node {
        QueryNode::Text(TextPattern::Literal(l)) => Some(l),
        _ => None,
    }
}

/// One candidate as the name-side pass sees it: the row the name index
/// holds, with its stored key already split into the name and its SRC-M12
/// reading.
///
/// The split is eager because every query does it; the row's columns stay
/// behind [`NameRow`]'s accessors because most queries never read them.
#[derive(Clone, Copy)]
struct NameCand<'a> {
    name: &'a [u8],
    phonetic: Option<&'a [u8]>,
    row: freally_index::name_index::NameRow<'a>,
}

impl<'a> NameCand<'a> {
    fn from_row(row: freally_index::name_index::NameRow<'a>) -> Self {
        let (name, phonetic) = split_phonetic(row.key);
        Self {
            name,
            phonetic,
            row,
        }
    }

    /// Does this row's full lowercased path contain `needle`?
    ///
    /// A **pre-filter**, not an answer: `true` when the index has no
    /// prefix for the row, so an undecidable row reaches hydration
    /// instead of being dropped. `eval_modifier` stays the authority.
    ///
    /// Tested against the two halves and the seam between them rather
    /// than by joining them. A bare `path:` query has no trigram seed, so
    /// this runs once per row in the whole index — joining would be five
    /// million allocations to answer one predicate.
    fn path_contains(&self, needle: &str) -> bool {
        let Some(prefix) = self.row.prefix() else {
            return true;
        };
        let (p, n, nd) = (prefix.as_bytes(), self.name, needle.as_bytes());
        if nd.is_empty() {
            return true;
        }
        if contains_bytes(p, nd) || contains_bytes(n, nd) {
            return true;
        }
        // A match neither half holds alone must straddle the join, taking
        // its first `k` bytes from the end of the prefix and the rest from
        // the front of the name. UTF-8 is self-synchronizing, so working
        // in bytes here cannot match across a character boundary that the
        // string comparison would not.
        (1..nd.len().min(p.len() + 1)).any(|k| p.ends_with(&nd[..k]) && n.starts_with(&nd[k..]))
    }

    fn has_any_ext(&self, exts: &[impl AsRef<str>]) -> bool {
        self.row
            .ext()
            .is_some_and(|e| exts.iter().any(|x| x.as_ref().eq_ignore_ascii_case(e)))
    }
}

fn eval_name(node: &QueryNode, cand: &NameCand<'_>, mm: &MatchMode) -> bool {
    let name_lower = cand.name;
    let phonetic = cand.phonetic;
    // SRC-M12: a text predicate matches if either the name or its
    // phonetic reading satisfies it. Gated on the toggle, so with the
    // setting off the readings sitting in the index are inert and
    // matching is byte-identical to pre-Build-2.
    let phon =
        |mm: &MatchMode| -> Option<&[u8]> { if mm.match_phonetic { phonetic } else { None } };
    match node {
        QueryNode::True => true,
        QueryNode::Text(p) => {
            match_text(p, name_lower, mm) || phon(mm).is_some_and(|ph| match_text(p, ph, mm))
        }
        // A negation we cannot decide here must not reject the row —
        // `!size:>1mb`, `!empty:folder`, `NOT lufs:<-14` all need the
        // hydrated pass to answer.
        QueryNode::Not(inner) if !name_decidable(inner) => true,
        QueryNode::Not(inner) => !eval_name(inner, cand, mm),
        QueryNode::And(parts) => parts.iter().all(|p| eval_name(p, cand, mm)),
        QueryNode::Or(parts) => parts.iter().any(|p| eval_name(p, cand, mm)),
        QueryNode::Modifier(m) => match &m.kind {
            ModifierKind::Child(needle) => {
                substring_match(name_lower, needle, mm)
                    || phon(mm).is_some_and(|ph| substring_match(ph, needle, mm))
            }
            // SRC-M23. No phonetic fallback: a reading is appended to
            // the name behind a separator, so "starts with" and "ends
            // with" against it would anchor on the wrong text.
            ModifierKind::NamePrefix(needle) => anchored_match(name_lower, needle, mm, true),
            ModifierKind::NameSuffix(needle) => anchored_match(name_lower, needle, mm, false),
            // Answered from the name index's own columns, which hold
            // exactly the values `eval_modifier` would read off the
            // hydrated row. Each arm below is the same predicate as its
            // `eval_modifier` twin — they must agree, because on a query
            // made only of these the hydrated pass never runs.
            ModifierKind::Ext(exts) => cand.has_any_ext(exts),
            ModifierKind::Size { op, bytes } => cmp_op(*op, cand.row.size(), *bytes),
            ModifierKind::Date(b) => eval_date(b, cand.row.mtime_ns()),
            ModifierKind::Attrib(flags) => {
                let mask: u64 = flags.iter().copied().fold(0u64, |m, f| m | f.bit());
                cand.row.attrs() & mask == mask
            }
            // A pre-filter, unlike the four above: `eval_modifier` still
            // decides `path:` on the hydrated row. Narrowing here is
            // worth it anyway — it is the difference between fetching
            // every name-matching row out of SQLite and fetching the ones
            // whose path could match.
            ModifierKind::Path(needle) => cand.path_contains(needle),
            // Everything else can't be decided on the name alone — let
            // it through and re-evaluate post-hydration.
            _ => true,
        },
        QueryNode::QuickFilter(qf) => cand.has_any_ext(qf.extensions()),
        QueryNode::Lens { inner, .. } => eval_name(inner, cand, mm),
    }
}

impl EvalCtx<'_> {
    /// The row's parent component, folded the way `pathish_mode` folds
    /// the needle. `None` when the path has no parent, or a non-UTF-8 one.
    fn parent_lower(&self, row: &FileRow) -> Option<&str> {
        self.parent_lower
            .get_or_init(|| {
                row.path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .map(|s| normalized(s, &pathish_mode(self.mm)).into_owned())
            })
            .as_deref()
    }

    /// SRC-N01. This row's properties, fetched on the first predicate
    /// that asks and remembered for the rest of the row.
    ///
    /// A provider error is treated as "no properties" rather than
    /// propagated: one unreadable file — a permission, a volume pulled
    /// mid-query — should cost that row, not the whole search.
    fn properties(&self, row: &FileRow) -> Option<Arc<PropertyMap>> {
        self.props
            .get_or_init(|| {
                let provider = self.properties?;
                match provider.get(&row.path, row.mtime_ns) {
                    Ok(props) => props,
                    Err(e) => {
                        tracing::debug!(
                            error = %e,
                            path = %row.path.display(),
                            "property lookup failed for one row"
                        );
                        None
                    }
                }
            })
            .clone()
    }
}

/// What a text predicate compares against for this row.
///
/// Normally the lowercased name, or the lowercased path when Match Path
/// widened the target. Under Match Case it is the name (or path) as the
/// filesystem spells it, because that is the only copy with any case in
/// it — everything the name index holds has already been folded.
fn text_target<'a>(row: &'a FileRow, ctx: &EvalCtx<'a>) -> Cow<'a, str> {
    match (ctx.mm.match_case, ctx.path_lower) {
        (true, Some(_)) => row.path.to_string_lossy(),
        (true, None) => Cow::Borrowed(row.name.as_str()),
        (false, Some(p)) => Cow::Borrowed(p),
        (false, None) => Cow::Borrowed(row.name_lower.as_str()),
    }
}

/// The same choice for the filename-only modifiers. `child:Report` has to
/// answer the way the bare term `Report` does — one query written two
/// ways is one query.
fn name_target<'a>(row: &'a FileRow, ctx: &EvalCtx<'_>) -> &'a str {
    if ctx.mm.match_case {
        row.name.as_str()
    } else {
        row.name_lower.as_str()
    }
}

fn eval_full(node: &QueryNode, row: &FileRow, ctx: &EvalCtx<'_>) -> bool {
    match node {
        QueryNode::True => true,
        QueryNode::Text(p) => {
            let target = text_target(row, ctx);
            match_text(p, target.as_bytes(), ctx.mm)
                || ctx
                    .phonetic
                    .is_some_and(|ph| match_text(p, ph.as_bytes(), ctx.mm))
        }
        QueryNode::Not(inner) => !eval_full(inner, row, ctx),
        QueryNode::And(parts) => parts.iter().all(|p| eval_full(p, row, ctx)),
        QueryNode::Or(parts) => parts.iter().any(|p| eval_full(p, row, ctx)),
        QueryNode::Modifier(m) => eval_modifier(&m.kind, row, ctx),
        QueryNode::QuickFilter(qf) => row_has_quick_filter_ext(row, *qf),
        QueryNode::Lens { inner, .. } => eval_full(inner, row, ctx),
    }
}

fn row_has_quick_filter_ext(row: &FileRow, qf: crate::quick_filters::QuickFilter) -> bool {
    row.ext
        .as_deref()
        .map(|e| qf.extensions().iter().any(|x| x.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}

/// Is this row a directory? Reads the portable `attrs` projection the
/// journal subscribers write on every OS.
fn is_directory(row: &FileRow) -> bool {
    row.attrs & freally_index::ATTR_DIRECTORY != 0
}

/// SRC-M08 `empty:` resolution. Every arm reads index data only — the
/// filesystem is never touched.
fn eval_empty(kind: EmptyKind, row: &FileRow, dirs: &DirStats) -> bool {
    let is_dir = is_directory(row);
    let empty_file = !is_dir && row.size == 0;
    let empty_folder = || is_dir && dirs.counts(&row.path).children == 0;
    match kind {
        EmptyKind::File => empty_file,
        EmptyKind::Folder => empty_folder(),
        EmptyKind::Roots => is_dir && dirs.is_empty_subtree_root(&row.path),
        EmptyKind::Any => empty_file || empty_folder(),
    }
}

fn eval_modifier(kind: &ModifierKind, row: &FileRow, ctx: &EvalCtx<'_>) -> bool {
    match kind {
        ModifierKind::Size { op, bytes } => cmp_op(*op, row.size, *bytes),
        ModifierKind::Date(b) => eval_date(b, row.mtime_ns),
        ModifierKind::Ext(exts) => row
            .ext
            .as_deref()
            .map(|e| exts.iter().any(|x| x.eq_ignore_ascii_case(e)))
            .unwrap_or(false),
        ModifierKind::Attrib(flags) => {
            let mask: u64 = flags.iter().copied().fold(0u64, |m, f| m | f.bit());
            row.attrs & mask == mask
        }
        // Needle lowercased once by `normalize_needles`.
        ModifierKind::Path(needle) => match ctx.path_lower {
            // `match_path` already lowered this row's path for the text
            // predicate; lowering it a second time here would allocate
            // the same string again for every hydrated row.
            Some(p) => p.contains(needle),
            None => row.path.to_string_lossy().to_lowercase().contains(needle),
        },
        // SRC-M14. A row with no volume can never belong to a catalog,
        // so it never matches — including rows indexed before M14,
        // whose volume is empty. Those need a rescan to become
        // filterable, which is exactly what an empty badge tells the
        // user.
        ModifierKind::Volume(needle) => {
            if row.volume.is_empty() {
                return false;
            }
            // Always populated — an absent registry resolves through
            // `IdentityCatalogs`, so there is one predicate rather than
            // one per wiring. Compared case-insensitively because volume
            // ids carry the platform's own casing (`win-C`) while the
            // user types whatever they like; the id set is a handful of
            // entries, so this beats lowercasing the row per candidate.
            match ctx.volumes.get(needle) {
                Some(ids) => ids.iter().any(|id| id.eq_ignore_ascii_case(&row.volume)),
                None => false,
            }
        }
        // Needle folded once by `normalize_needles`; the target is folded
        // once per row by `EvalCtx::parent_lower` rather than once per
        // evaluation, which is what `path_lower` already does for `path:`.
        ModifierKind::Parent(needle) => ctx
            .parent_lower(row)
            .is_some_and(|parent| parent.contains(needle)),
        // Build 8. Each compares without regard to case, inside the store.
        ModifierKind::Tag(label) => ctx
            .annotations
            .is_some_and(|a| a.has_tag(&row.path.to_string_lossy(), label)),
        ModifierKind::Note(word) => ctx
            .annotations
            .is_some_and(|a| a.note_contains(&row.path.to_string_lossy(), word)),
        ModifierKind::Collection(name) => ctx
            .annotations
            .is_some_and(|a| a.in_collection(&row.path.to_string_lossy(), name)),
        // Build 9: a file the snapshot holds that the index still has.
        ModifierKind::Snapshot(name) => ctx.snapshots.is_some_and(|held| {
            held.get(&name.to_lowercase())
                .is_some_and(|paths| paths.contains(row.path.to_string_lossy().as_ref()))
        }),
        // These three run the same normalization ladder as their
        // `eval_name` counterparts, and must keep doing so. Both passes
        // execute on every query: the name pass filters candidates, this
        // one re-tests the hydrated row. A bare `contains` /
        // `starts_with` here quietly rejects rows the name pass accepted
        // as soon as any hydrating modifier joins the query, so
        // `name^:café` and `name^:café size:>1mb` would answer
        // differently.
        ModifierKind::Child(needle) => {
            substring_match(name_target(row, ctx).as_bytes(), needle, ctx.mm)
                || ctx
                    .phonetic
                    .is_some_and(|ph| substring_match(ph.as_bytes(), needle, ctx.mm))
        }
        ModifierKind::NamePrefix(needle) => {
            anchored_match(name_target(row, ctx).as_bytes(), needle, ctx.mm, true)
        }
        ModifierKind::NameSuffix(needle) => {
            anchored_match(name_target(row, ctx).as_bytes(), needle, ctx.mm, false)
        }
        ModifierKind::Similar(_) => {
            // `execute_with` routes Similar-bearing queries through the
            // similarity-lens path before reaching here. Hitting this
            // arm means a caller bypassed `execute_with` and went
            // straight to `eval_modifier` — fail loud, the same way the
            // Reserved arm does.
            debug_assert!(
                false,
                "similar: modifier reached eval_modifier — caller skipped execute_with"
            );
            false
        }
        ModifierKind::Audio(pred) => match ctx.audio {
            Some(attrs) => eval_audio_predicate(pred, attrs),
            // No cached audio attributes — either the row's path
            // isn't audio, or the cache miss returned None
            // (e.g. extractor disabled). Either way, the predicate
            // doesn't match this row.
            //
            // `length:` looks like the exception and is not: it is
            // rewritten into an `Or` with the `duration` property before
            // the tree is ever walked, so by the time it reaches here it
            // is two ordinary predicates. See `alias_length`.
            None => false,
        },
        // No properties for this row — an unclaimed extension, a
        // disabled lens, a header that did not parse. A row with no
        // width does not match `width:>1920`.
        ModifierKind::Property(pred) => match ctx.properties(row) {
            Some(props) => eval_property_predicate(pred, &props),
            None => false,
        },
        ModifierKind::Empty(kind) => eval_empty(*kind, row, ctx.dirs),
        // A file has no children, so `child-count:0` must not sweep
        // every file in the index into the results — the question is
        // only meaningful for folders.
        ModifierKind::ChildCount { op, count } => {
            is_directory(row) && cmp_op(*op, ctx.dirs.counts(&row.path).children, *count)
        }
        ModifierKind::DescendantCount { op, count } => {
            is_directory(row) && cmp_op(*op, ctx.dirs.counts(&row.path).descendants, *count)
        }
        ModifierKind::Dupe(_) => {
            // `execute_with_audio` strips the dupe family out of the AST
            // (`strip_dupe_nodes`) before per-row evaluation, because
            // whether a row is a duplicate depends on other rows.
            // Reaching this arm means a caller built a Query by hand and
            // skipped that — fail loud, like Similar and Reserved.
            debug_assert!(
                false,
                "dupe: modifier reached eval_modifier — caller skipped execute_with"
            );
            false
        }
        ModifierKind::Checksum { .. } => {
            // Stripped with the dupe family before per-row evaluation
            // (`keep_checksums` reads them over the whole set).
            debug_assert!(
                false,
                "a checksum reached eval_modifier — caller skipped execute_with"
            );
            false
        }
        ModifierKind::Reserved { name, .. } => {
            // `validate_supported` runs at the top of `execute()` and
            // turns Reserved modifiers into `QueryError::Unsupported-
            // Modifier` before evaluation begins. Reaching this arm
            // means a caller bypassed the gate (only possible if they
            // build a Query AST by hand) — fail loud.
            debug_assert!(
                false,
                "reserved modifier `{name}` reached eval_modifier — caller skipped validate_supported"
            );
            false
        }
    }
}

/// SRC-N01. Resolve one property predicate against a row's extracted
/// properties. Pure — no I/O, no cache access.
///
/// A row that does not carry the property never matches, whatever the
/// comparator. `width:<1920` asks "is this narrower than 1920", and a
/// text file is not narrower than anything.
fn eval_property_predicate(pred: &PropertyPredicate, props: &PropertyMap) -> bool {
    let Some(value) = props.get(pred.id) else {
        return false;
    };
    match &pred.test {
        PropertyTest::Present => true,
        PropertyTest::Number { op, value: want } => match value.as_f64() {
            Some(have) => cmp_op_f64(*op, have, *want),
            None => false,
        },
        PropertyTest::Text(needles) => match value.as_str() {
            // Needles are lowercased at parse time; the haystack is
            // lowercased per row, which is the half that varies.
            Some(have) => {
                let lower = have.to_lowercase();
                needles.iter().any(|n| lower.contains(n.as_str()))
            }
            None => false,
        },
        PropertyTest::Bool(want) => value.as_bool() == Some(*want),
        // Property dates are stored in seconds; `eval_date` compares
        // nanoseconds, so one multiplication makes the same comparator
        // serve `date:` and `date-taken:`.
        PropertyTest::Date(bound) => match value.as_i64() {
            Some(secs) => match secs.checked_mul(1_000_000_000) {
                Some(ns) => eval_date(bound, ns),
                // A timestamp past the year 2262 is a corrupt header,
                // not a photo.
                None => false,
            },
            None => false,
        },
    }
}

/// `f64` comparator for property numbers. The epsilon is relative
/// rather than absolute (as the audio one is), because these values
/// span pixel counts and aspect ratios in the same function:
/// `aspect-ratio:=1.78` and `uncompressed-size:=1073741824` both have
/// to mean what the user typed.
fn cmp_op_f64(op: SizeOp, a: f64, b: f64) -> bool {
    if a.is_nan() || b.is_nan() {
        return false;
    }
    match op {
        SizeOp::Lt => a < b,
        SizeOp::Le => a <= b,
        SizeOp::Eq => (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0),
        SizeOp::Ge => a >= b,
        SizeOp::Gt => a > b,
    }
}

/// Resolve a single audio-modifier predicate against a row's
/// extracted attributes. Pure — no I/O, no cache access.
fn eval_audio_predicate(pred: &AudioPredicate, attrs: &AudioAttributes) -> bool {
    match pred {
        AudioPredicate::Lufs { op, lufs } => cmp_op_f32(*op, attrs.lufs_integrated, *lufs),
        AudioPredicate::Codec(needles) => needles
            .iter()
            .any(|n| attrs.codec.eq_ignore_ascii_case(n.as_str())),
        AudioPredicate::Length { op, seconds } => cmp_op_f32(*op, attrs.length_seconds(), *seconds),
        AudioPredicate::Rate { op, hz } => cmp_op(*op, attrs.sample_rate, *hz),
        AudioPredicate::Silence { op, ratio } => cmp_op_f32(*op, attrs.silence_ratio, *ratio),
        AudioPredicate::DynamicRange { op, lu } => cmp_op_f32(*op, attrs.dynamic_range_lu, *lu),
        AudioPredicate::Peak { op, dbfs } => cmp_op_f32(*op, attrs.peak_dbfs, *dbfs),
        AudioPredicate::Channels { op, count } => cmp_op(*op, attrs.channels, *count),
    }
}

/// `f32`-aware comparator for audio modifiers. `Eq` uses an absolute
/// epsilon of `1e-3` so a user-typed value like `lufs:-23` matches a
/// computed `-23.000123` cleanly. The epsilon also smooths the
/// percent-of-silence path (`silence:=0.5` matches `[0.499, 0.501]`).
/// `NaN` on either side returns `false` instead of trapping; non-
/// finite values flow through the strict ordering arms unchanged
/// (`-inf > x` is `false` for any finite `x`, which is the desired
/// behavior for sub-3-second clips whose short-term percentiles
/// surface as `NEG_INFINITY`).
pub(crate) const AUDIO_EQ_EPSILON: f32 = 1e-3;

fn cmp_op_f32(op: SizeOp, a: f32, b: f32) -> bool {
    if a.is_nan() || b.is_nan() {
        return false;
    }
    match op {
        SizeOp::Lt => a < b,
        SizeOp::Le => a <= b,
        SizeOp::Eq => (a - b).abs() < AUDIO_EQ_EPSILON,
        SizeOp::Ge => a >= b,
        SizeOp::Gt => a > b,
    }
}

fn eval_date(bound: &DateBound, mtime_ns: i64) -> bool {
    match bound {
        DateBound::Day { epoch_day, op } => {
            let row_day = mtime_ns.div_euclid(NS_PER_DAY);
            cmp_op(*op, row_day, *epoch_day)
        }
        DateBound::Relative(rd) => {
            let (start, end) = parser::relative_day_range(*rd);
            let row_day = mtime_ns.div_euclid(NS_PER_DAY);
            row_day >= start && row_day < end
        }
    }
}

/// `haystack.contains(needle)` over bytes.
///
/// `[u8]` has no `contains` for a subslice, and the `str` version is
/// unavailable here: the name comes off the index as bytes and validating
/// it as UTF-8 per row, per predicate, is work this does not need.
///
/// `memmem` rather than a `windows().any()` scan, because a bare `path:`
/// query has no trigram seed and so runs this once per row in the whole
/// index, against a path prefix of thirty-odd bytes. The naive form
/// issues a `memcmp` per starting offset; this skips to the offsets worth
/// testing. Measured on the 1M-row bench, that scan was most of the 8 ms
/// `path-filter`'s walk spent above a plain literal's. `memchr` is
/// already in the tree under `regex`, so it adds nothing to audit.
fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    memchr::memmem::find(haystack, needle).is_some()
}

fn cmp_op<T: Ord>(op: SizeOp, a: T, b: T) -> bool {
    match op {
        SizeOp::Lt => a < b,
        SizeOp::Le => a <= b,
        SizeOp::Eq => a == b,
        SizeOp::Ge => a >= b,
        SizeOp::Gt => a > b,
    }
}

fn match_text(pattern: &TextPattern, target: &[u8], mm: &MatchMode) -> bool {
    let target_str = match std::str::from_utf8(target) {
        Ok(s) => s,
        Err(_) => return false,
    };
    match pattern {
        // The needle went through the ladder once, when the query was
        // prepared — see `normalize_needles`. Only the target is
        // per-row work from here.
        TextPattern::Literal(needle) => literal_match(target_str, needle, mm),
        // Wildcards and regexes stop one rung short: their syntax is
        // written against the name as it is spelled, so dropping
        // punctuation from the target would quietly change what `*.txt`
        // asks for.
        TextPattern::Wildcard { compiled, .. } => {
            compiled.is_match(&folded(Cow::Borrowed(target_str), mm))
        }
        // With Match Case off the prepared tree compiled the pattern to
        // ignore case (`normalize_node`), so the name is matched as spelled.
        TextPattern::Regex { compiled, .. } => {
            compiled.is_match(&folded(Cow::Borrowed(target_str), mm))
        }
    }
}

/// Compare a prepared needle against one row's target.
///
/// The needle has already been through [`normalized`]; the target has
/// not, and is the half that changes every row. SRC-M23's strip runs on
/// both sides — stripping only the target would make `foobar` find
/// `foo-bar` while leaving `foo-bar` unable to find `foobar`, which
/// reads as a bug rather than as a match mode.
fn literal_match(target: &str, needle: &str, mm: &MatchMode) -> bool {
    // Both sides run the same ladder; `mm` decides whether case folds,
    // and the needle has already been through it once in
    // `normalize_needles`. Idempotence is what makes that safe.
    let target_eff = normalized(target, mm);
    // Whole-word is meaningless once the separators that define word
    // boundaries have been removed — `foo-bar` becomes one word. The
    // stripped comparison is the more specific request, so it wins.
    if mm.whole_word && !mm.rewrites_text() {
        whole_word_contains(&target_eff, needle)
    } else {
        target_eff.contains(needle)
    }
}

/// Remove the character classes the active match mode ignores.
///
/// Uses Unicode's own categories rather than an ASCII list, so `’`
/// and `–` are dropped alongside `'` and `-`.
fn strip_ignored(s: &str, mm: &MatchMode) -> String {
    s.chars().filter(|c| !is_ignored(*c, mm)).collect()
}

/// Does the active match mode drop this character before comparing?
///
/// The punctuation test is `freally_index`'s, not a local copy. The
/// stripped trigram key is built from the same predicate, and a seed
/// that dropped *less* than a mode drops would turn that superset
/// filter into a silent miss — so the two cannot be allowed to drift.
fn is_ignored(c: char, mm: &MatchMode) -> bool {
    let drop_punct = mm.ignore_punctuation && freally_index::name_index::is_punctuation(c);
    let drop_space = mm.ignore_whitespace && c.is_whitespace();
    drop_punct || drop_space
}

/// Rung one of the ladder: fold diacritics away unless the user asked to
/// keep them.
///
/// Split out because wildcard and regex patterns stop here — see
/// [`match_text`]. Borrows straight back for an ASCII string, which has
/// no combining marks to strip and is what most filenames are.
fn folded<'a>(c: Cow<'a, str>, mm: &MatchMode) -> Cow<'a, str> {
    if mm.match_diacritics || c.is_ascii() {
        c
    } else {
        Cow::Owned(strip_diacritics(&c))
    }
}

/// The match mode `path:` and `parent:` are compared under.
///
/// Those two have always been case-insensitive whatever the match mode says,
/// and have never folded diacritics or dropped ignore-classes. That was a
/// hardcoded `to_lowercase()` sitting *inside* the ladder — the one function
/// whose job is that there is only one ladder. Expressing it as a mode
/// instead keeps that promise: there is still one `normalized`, still one
/// knob, and the shorter ladder is now a value rather than a branch.
///
/// It is a `MatchMode` rather than a rung mask because the difference is not
/// a subset — `match_case` is *inverted*, not skipped. Saying so in the type
/// is the honest version.
///
/// Widening these two to the full ladder is a real behaviour change, to make
/// deliberately rather than as a side effect of tidying this up.
fn pathish_mode(mm: &MatchMode) -> MatchMode {
    MatchMode {
        // Both sides of a `path:` comparison are folded, so opting out under
        // Match Case would compare a cased needle against a folded target and
        // match nothing at all.
        match_case: false,
        // `true` means "leave diacritics alone" — the ladder folds them only
        // when this is off.
        match_diacritics: true,
        ignore_punctuation: false,
        ignore_whitespace: false,
        ..*mm
    }
}

/// The normalization ladder, in one place: case-fold → strip diacritics
/// → drop the classes the mode ignores.
///
/// Every matcher runs exactly this, in exactly this order, so a new
/// match-mode flag is one edit rather than four — and the matchers
/// cannot drift apart again, which is what let `name^:` answer
/// differently depending on the rest of the query.
///
/// Each rung hands its input straight back when it has nothing to do, so
/// the common case — an ASCII lowercase name under the default mode —
/// walks the string and allocates nothing.
///
/// Case folds on both sides unless Match Case is on. The name index
/// stores lowercased keys, so folding a target is normally a scan that
/// finds nothing to do — but *normally* is not always: NFKD can put
/// uppercase back into an already-lowercased string (`№` decomposes to
/// `No`), and a target-side rung that opted out on the "it is already
/// lowercase" assumption would then compare `No5` against a folded needle
/// of `no5`. There is no case where one side should fold and the other
/// should not, so there is no knob for it.
fn normalized<'a>(s: &'a str, mm: &MatchMode) -> Cow<'a, str> {
    // Fast path for the string this function actually spends its life on:
    // an all-ASCII, already-lowercased name out of the name index, under
    // the default match mode. It runs once per candidate row, so a
    // million-row corpus asks it tens of thousands of times per keystroke.
    //
    // The general ladder below asks `char::to_lowercase` per character —
    // an iterator construction and a case-mapping lookup each — only to
    // conclude that nothing changes. For ASCII that question is settled by
    // a byte comparison, and `is_ascii` is the guard that makes the two
    // answers identical: no diacritics to fold, and no character whose
    // lowercase differs from `to_ascii_lowercase`'s.
    if s.is_ascii()
        && (mm.match_case || !s.as_bytes().iter().any(u8::is_ascii_uppercase))
        && !(mm.rewrites_text() && s.chars().any(|c| is_ignored(c, mm)))
    {
        return Cow::Borrowed(s);
    }
    let fold_case = !mm.match_case;
    // Diacritics first, then case. NFKD is a *compatibility* decomposition,
    // so it can turn an uncased character into cased letters — `№` becomes
    // `No`, `㎅` becomes `kB` — and folding case first would leave that `N`
    // and `B` standing against an already-lowercased target. The code
    // before the refactor ran these the other way round, which is the
    // bug `the_ladder_folds_diacritics_before_case` pins.
    let folded_out = folded(Cow::Borrowed(s), mm);
    let lowered = if fold_case && changes_under_lowercase(&folded_out) {
        Cow::Owned(folded_out.to_lowercase())
    } else {
        folded_out
    };
    if mm.rewrites_text() && lowered.chars().any(|c| is_ignored(c, mm)) {
        Cow::Owned(strip_ignored(&lowered, mm))
    } else {
        lowered
    }
}

/// Would `to_lowercase` change this string?
///
/// The obvious `any(char::is_uppercase)` is not the same question:
/// titlecase characters (`ǅ`, `ǈ`, `ᾈ`) are `Lt`, not `Lu`, so they are not
/// `is_uppercase` and would slip through unfolded while the lowercased
/// target had already folded them. Asking each character directly costs a
/// scan and still allocates nothing when the answer is no.
fn changes_under_lowercase(s: &str) -> bool {
    s.chars().any(|c| {
        let mut lower = c.to_lowercase();
        lower.next() != Some(c) || lower.next().is_some()
    })
}

fn whole_word_contains(haystack: &str, needle: &str) -> bool {
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let before_ok = abs == 0
            || !haystack[..abs]
                .chars()
                .next_back()
                .map(is_word_char)
                .unwrap_or(false);
        let end = abs + needle.len();
        let after_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .map(is_word_char)
                .unwrap_or(false);
        if before_ok && after_ok {
            return true;
        }
        // Step past this match's first character: the needle's, or for an
        // empty needle the name's own here. A one-byte step went into the
        // middle of a multi-byte letter and panicked (Gemini's review, B-32).
        let Some(first) = needle
            .chars()
            .next()
            .or_else(|| haystack[abs..].chars().next())
        else {
            break;
        };
        start = abs + first.len_utf8();
    }
    false
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `child:` / `name:`. Prepared needle, lowercased target from the name
/// index.
///
/// SRC-M23 — `name:foo-bar` has to behave like the bare term `foo-bar`
/// under Ignore Punctuation. Running the same ladder as
/// [`literal_match`] is what keeps one query written two ways answering
/// one way.
fn substring_match(target_lower: &[u8], needle: &str, mm: &MatchMode) -> bool {
    match std::str::from_utf8(target_lower) {
        Ok(s) => normalized(s, mm).contains(needle),
        Err(_) => false,
    }
}

/// SRC-M23 — `name^:` / `name$:`. Same normalization ladder as
/// [`substring_match`], anchored at one end instead of free-floating.
///
/// The ignore-punctuation / ignore-whitespace strip runs last, so
/// `name^:foo` still matches `foo-bar.txt` when those modes are on.
fn anchored_match(target_lower: &[u8], needle: &str, mm: &MatchMode, prefix: bool) -> bool {
    let s = match std::str::from_utf8(target_lower) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let target_eff = normalized(s, mm);
    if prefix {
        target_eff.starts_with(needle)
    } else {
        target_eff.ends_with(needle)
    }
}

/// Cheap diacritic stripper — not perfect for every script (Phase 5
/// perf-pass note) but matches Everything's "Match Diacritics" toggle.
///
/// `freally_index` owns the definition because the stripped trigram key
/// is built from it; a second copy here could drift into folding less
/// than the seed does, and the seed would stop being a superset.
use freally_index::name_index::strip_diacritics;

/// Up-front gate: refuse to execute a query that names a Phase-5
/// reserved modifier so callers see a typed error instead of empty
/// results.
pub fn validate_supported(q: &Query) -> Result<(), QueryError> {
    fn walk(node: &QueryNode) -> Result<(), QueryError> {
        match node {
            QueryNode::Modifier(m) => {
                if let ModifierKind::Reserved { name, .. } = &m.kind {
                    return Err(QueryError::UnsupportedModifier(name.clone()));
                }
                Ok(())
            }
            QueryNode::Not(inner) => walk(inner),
            QueryNode::And(parts) | QueryNode::Or(parts) => {
                for p in parts {
                    walk(p)?;
                }
                Ok(())
            }
            QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => Ok(()),
            // Phase 10 ships parse-time support for `name:(...)` /
            // `audio:(...)` / `content:(...)` / `similar:(...)`. The
            // executor today treats `Name` / `Audio` / `Similar` as
            // transparent wrappers (the inner predicates still
            // dispatch through Phase 5 / 6 / 9 paths). `Content` has
            // no executor — Phase 8 ships the content extractors, but
            // Phase 11+ wires the lens routing into the daemon. Until
            // then we surface a typed `UnsupportedModifier("content")`
            // so the UI can render a clear "content lens not yet
            // available" hint instead of returning empty results.
            QueryNode::Lens { kind, inner } => {
                if matches!(kind, LensKind::Content) {
                    return Err(QueryError::UnsupportedModifier("content".into()));
                }
                walk(inner)
            }
        }
    }
    walk(q.root())
}

/// Extract a `similar:` needle that appears at the root or as a direct
/// child of a top-level AND. Returns `None` if no `Similar` modifier is
/// reachable that way (callers then check `has_similar_anywhere` to
/// decide between "Phase-5 path" and "buried Similar — reject").
fn top_level_similar(node: &QueryNode) -> Option<&str> {
    match node {
        QueryNode::Modifier(m) => match &m.kind {
            ModifierKind::Similar(s) => Some(s.as_str()),
            _ => None,
        },
        QueryNode::And(parts) => {
            for p in parts {
                if let QueryNode::Modifier(m) = p
                    && let ModifierKind::Similar(s) = &m.kind
                {
                    return Some(s.as_str());
                }
            }
            None
        }
        // A top-level `similar:(...)` lens with a Text inner is
        // treated like the `similar:<needle>` modifier so the lens-
        // prefix syntax stays useful at execute time. `similar:("foo
        // bar")` (quoted) routes the same way.
        QueryNode::Lens {
            kind: LensKind::Similar,
            inner,
        } => match inner.as_ref() {
            QueryNode::Text(TextPattern::Literal(s)) => Some(s.as_str()),
            _ => None,
        },
        _ => None,
    }
}

fn has_similar_anywhere(node: &QueryNode) -> bool {
    match node {
        QueryNode::Modifier(m) => matches!(m.kind, ModifierKind::Similar(_)),
        QueryNode::Not(inner) => has_similar_anywhere(inner),
        QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().any(has_similar_anywhere),
        QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => false,
        QueryNode::Lens { kind, inner } => {
            // A `similar:(...)` lens itself counts as "anywhere"; for
            // other lens kinds, recurse into the inner.
            matches!(kind, LensKind::Similar) || has_similar_anywhere(inner)
        }
    }
}

/// Build 9 walk: the snapshots the search names, each once.
fn snapshot_names(node: &QueryNode) -> Vec<String> {
    fn walk(node: &QueryNode, out: &mut Vec<String>) {
        match node {
            QueryNode::Modifier(m) => {
                if let ModifierKind::Snapshot(name) = &m.kind {
                    if !out.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                        out.push(name.clone());
                    }
                }
            }
            QueryNode::Not(inner) | QueryNode::Lens { inner, .. } => walk(inner, out),
            QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().for_each(|p| walk(p, out)),
            QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => {}
        }
    }
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

/// Build 8 walk: does the search ask about what a person gave their files?
/// Only then is a snapshot of the index's annotations taken.
fn has_annotation_anywhere(node: &QueryNode) -> bool {
    match node {
        QueryNode::Modifier(m) => matches!(
            m.kind,
            ModifierKind::Tag(_) | ModifierKind::Note(_) | ModifierKind::Collection(_)
        ),
        QueryNode::Not(inner) | QueryNode::Lens { inner, .. } => has_annotation_anywhere(inner),
        QueryNode::And(parts) | QueryNode::Or(parts) => parts.iter().any(has_annotation_anywhere),
        QueryNode::Text(_) | QueryNode::QuickFilter(_) | QueryNode::True => false,
    }
}

/// SRC-N01 walk — does the AST ask about any property? Drives the
/// per-row provider lookup, exactly as [`has_audio_anywhere`] does.
fn has_property_anywhere(node: &QueryNode) -> bool {
    any_modifier(node, &|k| matches!(k, ModifierKind::Property(_)))
}

/// Does this query mention `length:` / `duration:` at all?
///
/// The gate on [`alias_length`]'s rewrite, over the same walker
/// `has_audio_anywhere` and `has_property_anywhere` use.
fn has_length_anywhere(root: &QueryNode) -> bool {
    any_modifier(root, &|k| {
        matches!(k, ModifierKind::Audio(AudioPredicate::Length { .. }))
    })
}

/// SRC-N05 — rewrite `length:` / `duration:` into whichever lens can
/// answer it.
///
/// `length:>3:00` is a question about a file's duration. The audio lens
/// measures that for audio; SRC-N05 reads it off the container header
/// for video. Expressing that once, as a tree rewrite before anything
/// walks the tree, is what keeps the alias from becoming a special case
/// in the provider gates, in `needs_hydration`, and in the per-row
/// evaluator — five places that would each have to agree.
///
/// Three outcomes, by what is wired:
///
/// - **Both lenses**: `Or([audio, property])`. An MKV matches on its
///   container duration, an MP3 on its decoded one, and the `Or`
///   short-circuits so the property is only consulted when the audio
///   cache had nothing.
/// - **Properties only** (the `execute` / `execute_with` entry points,
///   and every test that wires no audio): the property alone, so the
///   query is answered rather than refused.
/// - **Audio only, or neither**: unchanged, which is exactly what
///   Phase 9 did.
fn alias_length(q: &Query, lenses: Lenses<'_>) -> Query {
    // Both halves of the guard matter. The daemon wires a property
    // provider on every query, so without the second one the rewrite
    // below walked and deep-copied the entire AST on every keystroke
    // of every search — including the plain literal ones that have no
    // `length:` anywhere in them. `Query::clone` is a string and an
    // `Arc` bump; `rewrite` is a new node for every node.
    if lenses.properties.is_none() || !has_length_anywhere(q.root()) {
        return q.clone();
    }
    let has_audio = lenses.audio.is_some();
    fn rewrite(node: &QueryNode, has_audio: bool) -> QueryNode {
        match node {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::Audio(AudioPredicate::Length { op, seconds }) => {
                    let property = QueryNode::Modifier(ModifierPredicate {
                        kind: ModifierKind::Property(PropertyPredicate {
                            id: freally_properties::PropertyId::Duration,
                            test: PropertyTest::Number {
                                op: *op,
                                value: *seconds as f64,
                            },
                        }),
                    });
                    if has_audio {
                        QueryNode::Or(vec![node.clone(), property])
                    } else {
                        property
                    }
                }
                _ => node.clone(),
            },
            QueryNode::Not(inner) => QueryNode::Not(Box::new(rewrite(inner, has_audio))),
            QueryNode::And(parts) => {
                QueryNode::And(parts.iter().map(|p| rewrite(p, has_audio)).collect())
            }
            QueryNode::Or(parts) => {
                QueryNode::Or(parts.iter().map(|p| rewrite(p, has_audio)).collect())
            }
            QueryNode::Lens { kind, inner } => QueryNode::Lens {
                kind: *kind,
                inner: Box::new(rewrite(inner, has_audio)),
            },
            other => other.clone(),
        }
    }
    Query::new(q.source().to_string(), rewrite(q.root(), has_audio))
}

/// Phase-9 walk — does the AST contain any audio modifier? Drives the
/// "should the executor look up audio attributes per row?" branch.
///
/// `audio:(...)` lens scopes contribute their inner audio modifiers;
/// non-audio lenses still recurse, so a buried audio modifier under
/// `name:(...)` is detected too — which is what [`any_modifier`] does.
fn has_audio_anywhere(node: &QueryNode) -> bool {
    any_modifier(node, &|k| matches!(k, ModifierKind::Audio(_)))
}

/// Phase-6 similarity-lens execution path. Replaces the Phase-5
/// trigram pre-filter with an LSH lookup against the supplied
/// `SimilarityIndex`. The remaining predicates (size / date / path /
/// parent / attrib / ext / child / quick-filter / regex / wildcard /
/// literal / audio) still apply post-hydration so a query like
/// `similar:report-final ext:pdf` or `similar:bassdrop codec:flac
/// length:>3:00` filters down correctly.
fn execute_similar(
    idx: &Index,
    lenses: Lenses<'_>,
    q: &Query,
    opts: &ExecOpts,
    needle: &str,
    volumes: &VolumeNeedles,
) -> Result<ResultSet, QueryError> {
    let sim = lenses
        .similarity
        .ok_or(QueryError::SimilarityIndexUnavailable)?;
    // Same prepared-needle contract as the trigram path: the matchers
    // this route reaches expect needles that have already been through
    // the ladder, so this tree has to make the same trip.
    let per_row_root = normalize_needles(q.root(), &opts.match_mode);
    let cap = if opts.candidate_cap == 0 {
        usize::MAX
    } else {
        opts.candidate_cap
    };
    let sim_opts = SimilarityOpts {
        // `cap` is already `usize::MAX` when uncapped, so no clamp needed.
        candidate_cap: cap,
        ..SimilarityOpts::default()
    };
    let hits = sim.similar(&needle.to_lowercase(), &sim_opts);
    let mut stats = ExecStats {
        candidates: hits.len(),
        used_seed: !needle.is_empty(),
        ..ExecStats::default()
    };

    let mut jaccard_by_id: HashMap<i64, f32> = HashMap::with_capacity(hits.len());
    let mut ordered_ids: Vec<i64> = Vec::with_capacity(hits.len());
    for h in hits {
        let i_id = h.file_id as i64;
        if jaccard_by_id.insert(i_id, h.jaccard).is_none() {
            ordered_ids.push(i_id);
        }
    }
    let mut rows: Vec<FileRow> = idx.store().get_many(&ordered_ids)?;
    stats.name_survivors = rows.len();

    let dirs = dir_stats_for(idx, q.root())?;
    let hydrator = RowHydrator::new(&per_row_root, &opts.match_mode, lenses, &dirs, volumes);
    let mut filtered = Vec::with_capacity(rows.len());
    for r in rows.drain(..) {
        if hydrator.matches(&r, similarity_row_matches) {
            filtered.push(r);
        }
    }
    let mut rows = filtered;

    // Sort. If the user kept the default (Name+Asc), we override to
    // Jaccard desc — that's the only sensible order for a similarity
    // query and it matches what voidtools' Everything calls "Sort by
    // Relevance." Any other explicit `SortSpec` (Size / Date / Path /
    // …) is honored — the user knows what they want.
    if matches!(
        opts.sort,
        SortSpec {
            field: SortField::Name,
            order: SortOrder::Asc,
            // "Did the user leave the sort alone?" — whether digit runs
            // read as numbers has no bearing on that.
            ..
        }
    ) || matches!(opts.sort.field, SortField::Relevance)
    {
        rows.sort_by(|a, b| {
            let ja = jaccard_by_id.get(&a.file_id).copied().unwrap_or(0.0);
            let jb = jaccard_by_id.get(&b.file_id).copied().unwrap_or(0.0);
            jb.partial_cmp(&ja)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.file_id.cmp(&b.file_id))
        });
    } else {
        sort_rows(&mut rows, opts.sort);
    }
    // The total the UI shows, before the limit: it stayed 0 here (B-36).
    stats.total_matches = rows.len();
    if opts.limit > 0 && rows.len() > opts.limit {
        rows.truncate(opts.limit);
    }
    stats.final_hits = rows.len();

    Ok(ResultSet {
        rows,
        cursor: 0,
        plan: ExecPlan {
            seed: needle.to_lowercase(),
            needs_hydration: true,
        },
        stats,
        // `similar:` and `dupe:` are both root-position-only, so a
        // query can never take the similarity path *and* group
        // duplicates.
        dupe_groups: Vec::new(),
    })
}

/// Mirror of `eval_full` with the `Similar` modifier short-circuited
/// to `true` — every row reaching this point was a similarity-LSH
/// candidate, so re-evaluating that predicate is both redundant and
/// (since we don't carry the LSH-side Jaccard score in here) wrong.
/// All *other* predicates — text / wildcard / regex / size / date /
/// path / parent / child / attrib / ext / quick-filter / audio — run
/// through the same Phase-5/9 logic so a composed query like
/// `similar:foo ext:pdf size:>1mb` or
/// `similar:bassdrop codec:flac length:>3:00` still filters
/// correctly.
fn similarity_row_matches(root: &Prepared, row: &FileRow, ctx: &EvalCtx<'_>) -> bool {
    similarity_node_matches(root, row, ctx)
}

fn similarity_node_matches(node: &QueryNode, row: &FileRow, ctx: &EvalCtx<'_>) -> bool {
    match node {
        QueryNode::True => true,
        // The phonetic reading too, as the main route's `eval_full` reads
        // it: `similar:文件 wenjian` found nothing (B-36).
        QueryNode::Text(p) => {
            let target = text_target(row, ctx);
            match_text(p, target.as_bytes(), ctx.mm)
                || ctx
                    .phonetic
                    .is_some_and(|ph| match_text(p, ph.as_bytes(), ctx.mm))
        }
        QueryNode::Not(inner) => !similarity_node_matches(inner, row, ctx),
        QueryNode::And(parts) => parts.iter().all(|p| similarity_node_matches(p, row, ctx)),
        QueryNode::Or(parts) => parts.iter().any(|p| similarity_node_matches(p, row, ctx)),
        QueryNode::Modifier(m) => match &m.kind {
            ModifierKind::Similar(_) => true,
            _ => eval_modifier(&m.kind, row, ctx),
        },
        QueryNode::QuickFilter(qf) => row_has_quick_filter_ext(row, *qf),
        // A `similar:(...)` lens whose inner was already handled by
        // the LSH path (the only way we reach `similarity_row_matches`
        // is via `execute_similar`) is short-circuited to `true` —
        // matches the `Similar` modifier short-circuit above. Other
        // lens kinds recurse so their inner predicates filter.
        QueryNode::Lens {
            kind: LensKind::Similar,
            ..
        } => true,
        QueryNode::Lens { inner, .. } => similarity_node_matches(inner, row, ctx),
    }
}

#[cfg(test)]
mod tests {
    /// B-32 (Gemini, 2026-12-01): an empty whole-word needle matched at 0
    /// in a name starting with a multi-byte letter, and the next search
    /// began one byte into that letter: a panic.
    #[test]
    fn whole_word_with_an_empty_needle_never_splits_a_character() {
        assert!(!whole_word_contains("日本語.txt", ""));
        assert!(
            whole_word_contains("x..y", ""),
            "between two non-word characters"
        );
        assert!(whole_word_contains("日本 語", "語"));
        assert!(!whole_word_contains("日本語", "本"));
    }

    use super::*;

    /// Build 9 (TASK-053): past the bounds the person is asked first, before
    /// a byte is read; asked and agreed, the files are read.
    #[test]
    fn a_checksum_over_too_much_asks_first() {
        let row = |i: usize| FileRow {
            file_id: i as i64,
            path: std::path::PathBuf::from(format!("/no-such-folder/{i}.bin")),
            name: format!("{i}.bin"),
            name_lower: format!("{i}.bin"),
            ext: Some("bin".into()),
            size: 1,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
            volume: String::new(),
        };
        let hashes = freally_index::ContentHashCache::in_memory();
        let checks = [(freally_index::Algorithm::Sha256, "ba7816bf".to_string())];
        let mut stats = ExecStats::default();
        let many = || (0..=WIDE_CHECKSUM_FILES).map(row).collect::<Vec<_>>();
        let mut rows = many();
        assert!(matches!(
            keep_checksums(&mut rows, &checks, &hashes, false, &mut stats),
            Err(QueryError::ChecksumTooWide { files, .. }) if files == WIDE_CHECKSUM_FILES + 1
        ));
        let mut rows = many();
        keep_checksums(&mut rows, &checks, &hashes, true, &mut stats).unwrap();
        assert!(rows.is_empty(), "no such file is ever kept");
        let mut big = vec![FileRow {
            size: WIDE_CHECKSUM_BYTES + 1,
            ..row(0)
        }];
        assert!(matches!(
            keep_checksums(&mut big, &checks, &hashes, false, &mut stats),
            Err(QueryError::ChecksumTooWide { .. })
        ));
    }

    fn mode(f: impl FnOnce(&mut MatchMode)) -> MatchMode {
        let mut m = MatchMode::default();
        f(&mut m);
        m
    }

    #[test]
    fn the_ladder_runs_diacritics_then_case_then_the_ignored_classes() {
        let all = mode(|m| {
            m.ignore_punctuation = true;
            m.ignore_whitespace = true;
        });
        assert_eq!(normalized("My Café-Notes.TXT", &all), "mycafenotestxt");
        // Same input, one rung disabled at a time.
        assert_eq!(
            normalized("My Café-Notes.TXT", &MatchMode::default()),
            "my cafe-notes.txt"
        );
        assert_eq!(
            normalized("My Café-Notes.TXT", &mode(|m| m.match_diacritics = true)),
            "my café-notes.txt"
        );
        // An already-lowercased target — what a name-index key looks
        // like. It still goes through the same ladder, with nothing for
        // the case rung to do.
        assert_eq!(
            normalized("my café-notes.txt", &MatchMode::default()),
            "my cafe-notes.txt"
        );
    }

    #[test]
    fn the_ladder_borrows_when_it_has_nothing_to_do() {
        // The hot path: an ASCII lowercase name under the default mode
        // is walked and handed straight back, no allocation. This is the
        // property that lets the matchers call it once per candidate row.
        let m = MatchMode::default();
        assert!(matches!(
            normalized("alpha-report.md", &m),
            Cow::Borrowed(_)
        ));
        // Punctuation only costs an allocation once the mode asks for it.
        assert!(matches!(
            normalized("alpha-report.md", &mode(|m| m.ignore_punctuation = true)),
            Cow::Owned(_)
        ));
        // A name with no punctuation still borrows under that mode.
        assert!(matches!(
            normalized("alphareport", &mode(|m| m.ignore_punctuation = true)),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn the_ladder_folds_diacritics_before_case() {
        // NFKD is a *compatibility* decomposition, so it can emit cased
        // letters from an uncased character. Folding case first left that
        // `N` standing: `№5` became `No5` and stopped matching `no5`.
        //
        // It is also why the target side has no opt-out. A name-index key
        // is stored lowercased, so folding it again looks redundant — but
        // NFKD can put uppercase back into it after the fact.
        let m = MatchMode::default();
        assert_eq!(normalized("№5", &m), "no5");
        assert_eq!(normalized("№5-report.txt", &m), "no5-report.txt");
    }

    #[test]
    fn the_case_fold_catches_titlecase_too() {
        // `ǅ` is Lt, not Lu, so `char::is_uppercase` answers false for it.
        // The guard that asked that question handed it through unfolded
        // while the target had already folded it.
        let m = MatchMode::default();
        assert_eq!(normalized("ǅungla", &m), "dzungla");
        assert!(changes_under_lowercase("ǅ"));
        assert!(!changes_under_lowercase("already lower"));
    }

    #[test]
    fn the_ladder_is_idempotent() {
        // `normalize_needles` runs it on the needle and the matchers run
        // it on the target, so a needle that came back through a matcher
        // must not change again.
        for m in [
            MatchMode::default(),
            mode(|m| m.ignore_punctuation = true),
            mode(|m| m.ignore_whitespace = true),
            mode(|m| m.match_diacritics = true),
        ] {
            for s in ["My Café-Notes.TXT", "plain", "ünïcödé", "a b-c_d"] {
                let once = normalized(s, &m).into_owned();
                assert_eq!(normalized(&once, &m), once, "{s:?} under {m:?}");
            }
        }
    }

    #[test]
    fn the_pathish_mode_stops_at_the_case_fold() {
        // `path:` and `parent:` have never folded diacritics or ignore
        // classes. That was a hardcoded `to_lowercase()` inside the ladder;
        // it is a named mode now, and this is the behaviour it has to keep.
        let m = mode(|m| {
            m.ignore_punctuation = true;
            m.ignore_whitespace = true;
        });
        assert_eq!(normalized("My Café-Notes.TXT", &m), "mycafenotestxt");
        assert_eq!(
            normalized("My Café-Notes.TXT", &pathish_mode(&m)),
            "my café-notes.txt"
        );
    }

    #[test]
    fn the_pathish_mode_folds_even_under_match_case() {
        // Both sides of a `path:` comparison are folded, so the needle must
        // fold too — opting out here would compare `Reports` against a
        // lowercased path and match nothing at all.
        let m = mode(|m| m.match_case = true);
        assert_eq!(normalized("Reports", &pathish_mode(&m)), "reports");
        // Whereas the full ladder honours the flag, which is the whole point
        // of Match Case.
        assert_eq!(normalized("Reports", &m), "Reports");
    }

    #[test]
    fn path_and_parent_needles_take_the_pathish_mode() {
        // Read through `normalize_needles`, so the mode is pinned where the
        // query actually picks it rather than only at the ladder.
        let m = mode(|m| m.ignore_punctuation = true);
        let q = crate::parse("path:My-Café parent:My-Café").expect("parses");
        let mut seen = Vec::new();
        fn walk(n: &QueryNode, out: &mut Vec<String>) {
            match n {
                QueryNode::Modifier(m) => match &m.kind {
                    ModifierKind::Path(p) | ModifierKind::Parent(p) => out.push(p.clone()),
                    _ => {}
                },
                QueryNode::And(parts) | QueryNode::Or(parts) => {
                    parts.iter().for_each(|p| walk(p, out))
                }
                QueryNode::Not(i) => walk(i, out),
                QueryNode::Lens { inner, .. } => walk(inner, out),
                _ => {}
            }
        }
        walk(&normalize_needles(q.root(), &m), &mut seen);
        // Lowercased, but the diacritic and the hyphen both survive.
        assert_eq!(seen, vec!["my-café".to_string(), "my-café".to_string()]);
    }

    #[test]
    fn parent_matches_the_last_component_only() {
        // The cached target is the parent *component*, not the whole path —
        // reusing `path_lower` here would make `parent:docs` true for any
        // row anywhere under a `docs` directory.
        let ctx_mm = MatchMode::default();
        let dirs = DirStats::default();
        let volumes = VolumeNeedles::default();
        let row = FileRow {
            file_id: 1,
            path: std::path::PathBuf::from("/docs/archive/notes.txt"),
            name: "notes.txt".into(),
            name_lower: "notes.txt".into(),
            ext: Some("txt".into()),
            size: 0,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
            volume: String::new(),
        };
        let ctx = EvalCtx {
            mm: &ctx_mm,
            path_lower: None,
            parent_lower: OnceCell::new(),
            audio: None,
            properties: None,
            props: OnceCell::new(),
            dirs: &dirs,
            phonetic: None,
            volumes: &volumes,
            annotations: None,
            snapshots: None,
        };
        assert_eq!(ctx.parent_lower(&row), Some("archive"));
        // And the cache answers the same on the second read.
        assert_eq!(ctx.parent_lower(&row), Some("archive"));
    }

    #[test]
    fn normalize_needles_leaves_compiled_patterns_alone() {
        // Wildcards and regexes match against a target that stopped one
        // rung short, so rewriting their source here would desynchronize
        // the two sides.
        let q = parser::parse("*.TXT").unwrap();
        let before = format!("{:?}", q.root());
        let after = format!("{:?}", *normalize_needles(q.root(), &MatchMode::default()));
        assert_eq!(before, after);
    }

    #[test]
    fn normalize_needles_folds_the_needles_the_matchers_stopped_folding() {
        let punct = mode(|m| m.ignore_punctuation = true);
        let q = parser::parse("name^:My-Report").unwrap();
        match &*normalize_needles(q.root(), &punct) {
            QueryNode::Modifier(m) => match &m.kind {
                ModifierKind::NamePrefix(n) => assert_eq!(n, "myreport"),
                other => panic!("expected NamePrefix, got {other:?}"),
            },
            other => panic!("expected Modifier, got {other:?}"),
        }
    }
}
