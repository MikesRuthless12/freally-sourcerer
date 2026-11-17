//! Custom name index — trigram inverted postings + lexicographic suffix
//! array, mmap-backed (TASK-030).
//!
//! The Phase-5 filename lens uses this as the candidate-set generator
//! before tantivy refines the predicate. The bench gate (P50 ≤ 8 ms,
//! P99 ≤ 16 ms on 5 M files) drives the layout choices below:
//!
//! * **Packed string heap.** All filenames live in one contiguous byte
//!   buffer; rows are `(start, len)`. A 5 M-file index averages ~16
//!   bytes per name → ~80 MB heap, well under the 1.5 GB budget the
//!   PRD calls out.
//! * **Trigram inverted postings.** `(c1, c2, c3) → Vec<RowId>` over
//!   lower-cased ASCII; non-ASCII names go through Unicode-lower then
//!   are re-windowed in 3-codepoint sliding windows. The map is what
//!   Phase 5 will hit first — it returns candidates in O(|matches|).
//! * **Suffix array.** Sorted `(row_id, byte_offset)` array over the
//!   packed heap. A binary search bracket gives every occurrence of a
//!   substring in O(|q| log N) without building an FM-index.
//!
//! On-disk layout when `flush()` runs:
//!
//!   `name.idx` — header + packed heap + row table + trigram postings.
//!   `name.suf` — sorted suffix array (mmap'd directly on `open`).
//!
//! Phase 4 ships a working in-memory build path plus the mmap-backed
//! load/flush. The Phase-5 query side will reuse the same maps without
//! changes.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use memmap2::Mmap;
use parking_lot::RwLock;
use unicode_normalization::UnicodeNormalization;

use crate::error::IndexError;
use crate::store::FileRow;

const MAGIC: &[u8; 8] = b"SRC-NAME";
const VERSION: u32 = 1;

/// Reserved row-id sentinel meaning "the row was logically removed but
/// the slot has not yet been reclaimed by a compaction pass."
const TOMBSTONE: u32 = u32::MAX;

/// Extension id for a name that has no extension. Distinct from "the
/// empty extension", which cannot occur — `path_to_row` yields `None`
/// rather than `Some("")`.
const NO_EXT: u32 = u32::MAX;

/// Prefix id for a row whose path could not be split into
/// prefix + lowercased name. Callers must treat it as "no answer here",
/// never as "the path is empty" — see [`NameRow::prefix`].
const NO_PREFIX: u32 = u32::MAX;

#[derive(Default)]
struct Inner {
    /// Packed lower-cased filename heap.
    heap: Vec<u8>,
    /// `(start, len)` per row, indexed by `RowId`.
    rows: Vec<(u32, u32)>,
    /// `file_id` (from `Index`) for each row. Parallel to `rows`.
    file_ids: Vec<u64>,
    /// Interned extension id per row, parallel to `rows`; `NO_EXT` for a
    /// name with no extension. See [`Inner::ext_names`].
    ext_ids: Vec<u32>,
    /// Size, modified time and attributes per row, parallel to `rows`.
    ///
    /// These four columns are the difference between answering `ext:`,
    /// `size:`, `date:` and `attrib:` from memory and hydrating every
    /// surviving row out of SQLite first. Before they existed, `ext:json`
    /// fetched 20 057 rows to return 1 000 — which is why it ran 17×
    /// slower than a plain literal over the same corpus.
    ///
    /// The cost is about 180 MB at 5 M rows (8 + 8 + 8 + 4 bytes a row),
    /// against the PRD's 1.5 GB budget. Extensions are interned rather
    /// than stored, because a corpus of millions of files has tens of
    /// distinct extensions.
    sizes: Vec<u64>,
    mtimes: Vec<i64>,
    attrs: Vec<u64>,
    /// Distinct extensions, indexed by the ids in `ext_ids`.
    ext_names: Vec<String>,
    /// Reverse of `ext_names`, for interning on upsert.
    ext_intern: HashMap<String, u32>,
    /// Interned path prefix per row — the id of everything before the
    /// file name — parallel to `rows`; `NO_PREFIX` when the path could
    /// not be split (see `Inner::prefixes`).
    prefix_ids: Vec<u32>,
    /// Distinct path prefixes, lowercased, trailing separator included,
    /// indexed by the ids in `prefix_ids`.
    ///
    /// One entry per **directory**, not per file: `C:\\photos\\2024\\`
    /// is stored once no matter how many photos are in it. That is the
    /// whole reason this table exists rather than a path string on every
    /// row — a real filesystem has one directory for every few dozen
    /// files, so the text shrinks by that factor, and it is what makes
    /// keeping paths in memory affordable at all.
    prefixes: Vec<Box<str>>,
    prefix_intern: HashMap<Box<str>, u32>,
    /// Reverse map for delete / rename — `file_id → RowId`.
    by_file_id: HashMap<u64, u32>,
    /// Trigram → `RowId` postings (sorted, deduped on flush).
    trigrams: HashMap<[u8; 3], Vec<u32>>,
    /// SRC-M23 — the same postings over names with punctuation and
    /// whitespace removed, so Ignore Punctuation / Ignore Whitespace can
    /// seed candidates instead of walking the whole index.
    ///
    /// `None` until the first query that needs it. Both modes are
    /// opt-in and off by default, so the majority of users never build
    /// this map and never pay its memory; once built, `upsert` keeps it
    /// current like the raw one.
    seed_trigrams: Option<HashMap<[u8; 3], Vec<u32>>>,
}

/// One candidate row, as the name index holds it.
///
/// Everything here is answerable without touching SQLite, which is the
/// point: the query executor can settle `ext:`, `size:`, `date:`,
/// `attrib:` and `path:` from these accessors and hydrate only the page
/// it is actually going to return.
///
/// **The columns are accessors, not fields, and that is a performance
/// decision.** They live in five parallel arrays, and at five million
/// rows those arrays are tens of megabytes that a candidate walk touches
/// at random row ids. Reading all five up front costs a handful of cache
/// misses per candidate — which the great majority of queries then throw
/// away, because a bare `report` never asks what size anything is.
/// Measured at one million rows, eagerly filling this struct cost
/// `literal-hot` 1.5 ms of its 9.2 ms. A predicate that wants a column
/// pays for it; one that does not, does not.
#[derive(Clone, Copy)]
pub struct NameRow<'a> {
    pub file_id: u64,
    /// The stored key: lowercased name, plus SRC-M12 phonetic readings
    /// after a separator when the name is CJK. Callers split it with
    /// their own `split_phonetic` — the name half is the row's identity.
    pub key: &'a [u8],
    inner: &'a Inner,
    row_id: u32,
}

impl<'a> NameRow<'a> {
    fn slot(&self) -> usize {
        self.row_id as usize
    }

    /// Lowercased extension, or `None` for a name without one.
    pub fn ext(&self) -> Option<&'a str> {
        // The column arrays are appended in lockstep with `rows` inside
        // one write lock, so a present name implies present columns. The
        // `get`-with-default shape is here so a future partial write
        // cannot turn a bookkeeping slip into a panic on the query path.
        match self.inner.ext_ids.get(self.slot()).copied() {
            Some(id) if id != NO_EXT => self.inner.ext_names.get(id as usize).map(String::as_str),
            _ => None,
        }
    }

    pub fn size(&self) -> u64 {
        self.inner.sizes.get(self.slot()).copied().unwrap_or(0)
    }

    pub fn mtime_ns(&self) -> i64 {
        self.inner.mtimes.get(self.slot()).copied().unwrap_or(0)
    }

    pub fn attrs(&self) -> u64 {
        self.inner.attrs.get(self.slot()).copied().unwrap_or(0)
    }

    /// The lowercased text before the file name, separator included, so
    /// that `prefix()` + the row's lowercased name is byte-identical to
    /// `row.path.to_string_lossy().to_lowercase()`.
    ///
    /// `None` means the index could not establish that identity for this
    /// row and has no opinion about its path. A caller must then fall
    /// back to the hydrated `FileRow` rather than concluding the path
    /// does not match — the difference is a missing search result.
    pub fn prefix(&self) -> Option<&'a str> {
        match self.inner.prefix_ids.get(self.slot()).copied() {
            Some(id) if id != NO_PREFIX => self.inner.prefixes.get(id as usize).map(|p| &**p),
            _ => None,
        }
    }
}

impl std::fmt::Debug for NameRow<'_> {
    /// Hand-written because `Inner` is the whole index — deriving this
    /// would make `{:?}` on one candidate print every name in it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NameRow")
            .field("file_id", &self.file_id)
            .field("key", &String::from_utf8_lossy(self.key))
            .field("ext", &self.ext())
            .field("size", &self.size())
            .field("mtime_ns", &self.mtime_ns())
            .field("attrs", &self.attrs())
            .field("prefix", &self.prefix())
            .finish()
    }
}

/// Custom name index. Cheap to clone — internally an `Arc<RwLock<…>>`.
#[derive(Clone)]
pub struct NameIndex {
    inner: Arc<RwLock<Inner>>,
    idx_path: PathBuf,
    suf_path: PathBuf,
    /// Suffix-array mmap, populated on `open` for read-side queries.
    /// Phase 4 only writes to this on `flush`; Phase 5 will read it.
    #[allow(dead_code)]
    suffix_mmap: Arc<RwLock<Option<Mmap>>>,
}

impl NameIndex {
    pub fn open(dir: &Path) -> Result<Self, IndexError> {
        std::fs::create_dir_all(dir).map_err(|e| IndexError::io(dir, e))?;
        let idx_path = dir.join("name.idx");
        let suf_path = dir.join("name.suf");
        let s = Self {
            inner: Arc::new(RwLock::new(Inner::default())),
            idx_path,
            suf_path,
            suffix_mmap: Arc::new(RwLock::new(None)),
        };
        s.load_if_exists()?;
        // Deliberately not mapping `name.suf` here. Nothing reads it —
        // see [`NameIndex::build_suffix_array`] — and an index left over
        // from a build that still wrote one would otherwise cost a
        // multi-hundred-megabyte mapping on every open to serve no read.
        Ok(s)
    }

    fn load_if_exists(&self) -> Result<(), IndexError> {
        let bytes = match std::fs::read(&self.idx_path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(IndexError::io(&self.idx_path, e)),
        };
        if bytes.len() < 16 {
            return Err(IndexError::NameIndex("name.idx too short".into()));
        }
        if &bytes[0..8] != MAGIC {
            return Err(IndexError::NameIndex("name.idx magic mismatch".into()));
        }
        let version = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
        if version != VERSION {
            return Err(IndexError::NameIndex(format!(
                "name.idx version {version} unsupported"
            )));
        }
        // Phase 4 is in-memory authoritative — we re-derive everything
        // from the SQLite store on open in `Index::open`. The header
        // check above is a corruption gate; the bytes themselves are
        // ignored, which keeps the format forwards-compatible while the
        // schema settles in Phase 5.
        Ok(())
    }

    fn remap_suffix_array_if_present(&self) -> Result<(), IndexError> {
        if !self.suf_path.exists() {
            return Ok(());
        }
        let f =
            std::fs::File::open(&self.suf_path).map_err(|e| IndexError::io(&self.suf_path, e))?;
        // SAFETY: the file is owned by the index daemon process; another
        // mutator going through `flush()` rewrites the file via a
        // tmp-rename, so existing mmaps stay valid until the next open.
        let mm = unsafe { Mmap::map(&f) }.map_err(|e| IndexError::io(&self.suf_path, e))?;
        *self.suffix_mmap.write() = Some(mm);
        Ok(())
    }

    /// Index one row.
    ///
    /// Takes the whole [`FileRow`] rather than a name and an id, because
    /// the index now keeps that row's extension, size, mtime, attributes
    /// and path prefix beside the name — that is what lets the query
    /// executor answer `ext:`, `size:`, `date:`, `attrib:` and `path:`
    /// without hydrating out of SQLite. Those columns have to agree with
    /// the canonical store exactly, and a caller that assembles them by
    /// hand is a caller that can get one wrong: a stale size answers a
    /// `size:` query with the wrong files rather than with an error.
    ///
    /// SRC-M12: a CJK name is stored as `name` + [`PHONETIC_SEP`] +
    /// its phonetic readings, so the trigram postings cover `wenjian`
    /// as well as `文件`. Augmenting here rather than at each of the
    /// five call sites keeps one place where the stored key is decided.
    /// Readers split the key with
    /// [`phonetic::plain_name`](crate::phonetic::plain_name); latin
    /// names are stored byte-for-byte as before.
    pub fn upsert(&self, row: &FileRow) -> Result<(), IndexError> {
        let file_id = row.file_id as u64;
        let key = crate::phonetic::with_phonetic_keys(&row.name_lower);
        let mut inner = self.inner.write();
        if let Some(&existing_row) = inner.by_file_id.get(&file_id) {
            Self::tombstone_row_locked(&mut inner, existing_row);
        }
        let start = inner.heap.len();
        let bytes = key.as_bytes();
        if bytes.len() > u32::MAX as usize {
            return Err(IndexError::NameIndex("filename exceeds 4 GiB".into()));
        }
        let len = bytes.len() as u32;
        inner.heap.extend_from_slice(bytes);
        let row_id = inner.rows.len() as u32;
        if row_id == TOMBSTONE {
            return Err(IndexError::NameIndex("row table exhausted".into()));
        }
        inner.rows.push((start as u32, len));
        inner.file_ids.push(file_id);
        let ext_id = match row.ext.as_deref() {
            Some(e) => Self::intern_ext_locked(&mut inner, e),
            None => NO_EXT,
        };
        inner.ext_ids.push(ext_id);
        let prefix_id = Self::intern_prefix_locked(&mut inner, row);
        inner.prefix_ids.push(prefix_id);
        inner.sizes.push(row.size);
        inner.mtimes.push(row.mtime_ns);
        inner.attrs.push(row.attrs);
        inner.by_file_id.insert(file_id, row_id);
        // Trigrams over the lowercased bytes. We use a literal byte
        // window — non-ASCII multi-byte sequences are still valid
        // candidate keys; Phase 5 widens the window to grapheme-aware
        // tokenization.
        push_trigrams(&mut inner.trigrams, posting_key(&key).as_bytes(), row_id);
        // Only once something has asked for it — see `seed_trigrams`.
        // The lazy build and this incremental maintenance have to
        // produce byte-identical postings, so they go through the same
        // function: a divergence between them is a silent miss, not an
        // error.
        if let Some(map) = inner.seed_trigrams.as_mut() {
            push_trigrams(map, seed_key(&key).as_bytes(), row_id);
        }
        Ok(())
    }

    pub fn remove(&self, file_id: u64) -> Result<(), IndexError> {
        let mut inner = self.inner.write();
        if let Some(row_id) = inner.by_file_id.remove(&file_id) {
            Self::tombstone_row_locked(&mut inner, row_id);
        }
        Ok(())
    }

    fn tombstone_row_locked(inner: &mut Inner, row_id: u32) {
        if let Some(slot) = inner.file_ids.get_mut(row_id as usize) {
            *slot = u64::MAX;
        }
        if let Some((_, len)) = inner.rows.get_mut(row_id as usize) {
            *len = 0; // mark empty; the heap bytes get reclaimed on flush.
        }
        // The column arrays are left as they are. Nothing reads a
        // tombstoned row — every iteration path skips `file_id ==
        // u64::MAX` first — and zeroing them would cost a write per
        // delete for no observable difference.
    }

    /// Intern the row's path prefix, or `NO_PREFIX` if the path does not
    /// decompose into one.
    ///
    /// The decomposition is *checked*, not assumed: the lowercased path
    /// has to end with the lowercased name, or the two halves would not
    /// rejoin into the string the hydrated evaluator compares against.
    /// A trailing separator on a directory path is enough to break it,
    /// and a row that silently rejoined wrong would answer `path:` about
    /// a path no file has.
    fn intern_prefix_locked(inner: &mut Inner, row: &FileRow) -> u32 {
        let full = row.path.to_string_lossy().to_lowercase();
        let Some(prefix) = full.strip_suffix(&row.name_lower) else {
            return NO_PREFIX;
        };
        if let Some(&id) = inner.prefix_intern.get(prefix) {
            return id;
        }
        let id = inner.prefixes.len() as u32;
        // Same sentinel reasoning as `intern_ext_locked`: refusing to
        // intern past the sentinel leaves those rows deferring to
        // hydration, which is slower and still correct.
        if id == NO_PREFIX {
            return NO_PREFIX;
        }
        let boxed: Box<str> = prefix.into();
        inner.prefixes.push(boxed.clone());
        inner.prefix_intern.insert(boxed, id);
        id
    }

    /// Intern an extension, returning its id.
    ///
    /// A corpus of millions of files has tens of distinct extensions, so
    /// this turns a per-row `String` into a per-row `u32` and a handful
    /// of strings.
    fn intern_ext_locked(inner: &mut Inner, ext: &str) -> u32 {
        if let Some(&id) = inner.ext_intern.get(ext) {
            return id;
        }
        let id = inner.ext_names.len() as u32;
        // `NO_EXT` is the id space's sentinel. Overflowing into it would
        // make one real extension read as "no extension"; refusing to
        // intern past that point leaves those rows matching nothing on
        // `ext:`, which is wrong in a way that shows up rather than one
        // that quietly reclassifies files.
        if id == NO_EXT {
            return NO_EXT;
        }
        inner.ext_names.push(ext.to_string());
        inner.ext_intern.insert(ext.to_string(), id);
        id
    }

    /// Refresh the cached size / mtime / attribute columns for a row
    /// whose **name** has not changed.
    ///
    /// A modify or attribute-change event rewrites those three fields in
    /// SQLite and tantivy but leaves the filename alone, so the name
    /// index would otherwise keep answering `size:` and `attrib:` from
    /// whatever the file looked like when it was first seen. Going
    /// through `upsert` would be correct but wasteful — it tombstones
    /// the row and re-appends the name and all its trigram postings to
    /// say that a byte count changed.
    ///
    /// Unknown `file_id`s are ignored: a modify for a file this index
    /// has never seen is the caller's business, and `Index::apply`
    /// synthesizes a create for it.
    pub fn update_columns(&self, file_id: u64, size: u64, mtime_ns: i64, attrs: u64) {
        let mut inner = self.inner.write();
        let Some(&row_id) = inner.by_file_id.get(&file_id) else {
            return;
        };
        let i = row_id as usize;
        if let Some(slot) = inner.sizes.get_mut(i) {
            *slot = size;
        }
        if let Some(slot) = inner.mtimes.get_mut(i) {
            *slot = mtime_ns;
        }
        if let Some(slot) = inner.attrs.get_mut(i) {
            *slot = attrs;
        }
    }

    pub fn live_row_count(&self) -> usize {
        let inner = self.inner.read();
        inner.file_ids.iter().filter(|id| **id != u64::MAX).count()
    }

    /// Number of trigram → postings entries. Useful for the smoke test
    /// without reaching into private state.
    pub fn trigram_buckets(&self) -> usize {
        self.inner.read().trigrams.len()
    }

    /// Distinct path prefixes held. One per directory that contains an
    /// indexed file, however many files that is.
    pub fn prefix_count(&self) -> usize {
        self.inner.read().prefixes.len()
    }

    /// Return RowIds whose name shares any trigram with `q_lower`. The
    /// caller refines the candidate set with an exact substring check.
    /// Phase 4's smoke test uses this to validate end-to-end indexing.
    ///
    /// **PERF (Phase 13)**: this implementation pays a per-trigram
    /// `BTreeSet` round-trip on intersection because the postings are
    /// kept append-only and de-duplicated only at `flush()` time. On a
    /// 5M-file index hot trigrams (`"the"`, `".js"`, `"_20"`) have
    /// hundreds of thousands of postings each, so the BTreeSet path
    /// will not hit the P50 ≤ 8 ms / P99 ≤ 16 ms gate the filename
    /// lens needs. Phase 5 swaps in a sorted-postings two-pointer
    /// merge; Phase 13's perf pass widens to DC3 / SA-IS for the
    /// suffix array and a packed-postings on-disk layout.
    pub fn candidates(&self, q_lower: &str) -> Vec<u64> {
        let inner = self.inner.read();
        let rows = trigram_intersection(&inner, posting_key(q_lower).as_bytes());
        let mut out = Vec::new();
        for r in rows {
            if let Some(&fid) = inner.file_ids.get(r as usize)
                && fid != u64::MAX
            {
                out.push(fid);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Phase-5 hot path: yield `(file_id, name_lower_bytes)` for every
    /// row whose name shares trigrams with `q_lower`, up to `cap`. The
    /// callback receives borrowed bytes so the caller can run literal /
    /// wildcard / regex matches without copying into a `String`. The
    /// read lock is held for the duration — callers must not call back
    /// into the index from inside `f`.
    ///
    /// `cap == 0` means "no cap"; the executor passes a real cap so a
    /// pathological 1-grapheme query can't spend the whole 16ms budget
    /// in this loop.
    pub fn for_each_candidate_named<F>(&self, q_lower: &str, cap: usize, f: F)
    where
        F: FnMut(NameRow<'_>),
    {
        let inner = self.inner.read();
        emit_candidates(
            &inner,
            &inner.trigrams,
            posting_key(q_lower).as_bytes(),
            cap,
            f,
        );
    }

    /// SRC-M23: [`for_each_candidate_named`](Self::for_each_candidate_named)
    /// over names with punctuation and whitespace stripped.
    ///
    /// `q_seed` must already have been through [`seed_key`]. The callback
    /// still receives the **raw** stored key — the caller's matcher does
    /// its own normalization, and the row's identity for sorting and
    /// hydration is its real name.
    ///
    /// The stripped key is a *superset* filter for every ignore mode, not
    /// just the both-on one: dropping characters uniformly from both sides
    /// preserves "is a contiguous substring", so a needle that matches
    /// under Ignore Punctuation alone still matches once whitespace is
    /// dropped from both sides too. Candidates are then re-tested under
    /// the mode the user actually asked for, exactly as they are on the
    /// raw path.
    pub fn for_each_seed_candidate_named<F>(&self, q_seed: &str, cap: usize, f: F)
    where
        F: FnMut(NameRow<'_>),
    {
        let bytes = q_seed.as_bytes();
        // A needle this short has no trigrams to intersect, so every live
        // row is a candidate and the stripped postings would go unread.
        // Building them here would be a whole-index walk thrown away — and
        // this is reachable by typing, since the seed shrinks as the query
        // does.
        if bytes.len() < 3 {
            let inner = self.inner.read();
            emit_candidates(&inner, &inner.trigrams, bytes, cap, f);
            return;
        }
        self.ensure_seed_trigrams();
        let inner = self.inner.read();
        let map = inner
            .seed_trigrams
            .as_ref()
            .expect("ensure_seed_trigrams ran above");
        emit_candidates(&inner, map, bytes, cap, f);
    }

    /// Build the stripped postings if nothing has needed them yet.
    ///
    /// The scan itself runs under a **read** lock and the result is
    /// installed under a short write lock. Doing the whole walk while
    /// holding the write lock would block every query and every scanner
    /// `upsert` for its duration — seconds on a multi-million-file index,
    /// and it happens on the user's first keystroke after switching an
    /// ignore mode on, which is the worst possible moment.
    fn ensure_seed_trigrams(&self) {
        if self.inner.read().seed_trigrams.is_some() {
            return;
        }
        let (mut map, scanned_to) = {
            let inner = self.inner.read();
            let scanned_to = inner.rows.len() as u32;
            let mut map: HashMap<[u8; 3], Vec<u32>> = HashMap::new();
            for row_id in 0..scanned_to {
                seed_row(&inner, row_id, &mut map);
            }
            (map, scanned_to)
        };
        let mut inner = self.inner.write();
        // Another caller may have installed one while the read lock was
        // down. Theirs is as complete as ours, and it is already being
        // maintained by `upsert` — keep it and drop this.
        if inner.seed_trigrams.is_some() {
            return;
        }
        // Rows appended while the lock was down are the reason this is not
        // a plain install. `upsert` maintains the map only once it exists,
        // so a row written in the gap saw `None`, skipped the seed
        // postings, and is not in the snapshot either. Missing postings do
        // not fail — they make that file silently unfindable under an
        // ignore mode, forever, until something upserts it again. So catch
        // up on the tail before publishing.
        for row_id in scanned_to..inner.rows.len() as u32 {
            seed_row(&inner, row_id, &mut map);
        }
        inner.seed_trigrams = Some(map);
    }

    /// SRC-M11: yield `(file_id, name_lower_bytes)` for rows that share
    /// at least `min_shared` trigrams with `q_lower`, up to `cap` rows.
    ///
    /// This is [`for_each_candidate_named`](Self::for_each_candidate_named)'s
    /// tolerant sibling, and it exists because that one cannot answer
    /// the question "did they mean…?". Substring search intersects
    /// every trigram of the needle, so a single typo introduces one
    /// trigram the target lacks and the intersection collapses to
    /// nothing — which is precisely the case where a correction is
    /// worth offering. Counting shared trigrams instead of requiring
    /// all of them keeps a one-edit neighbour in the candidate set.
    ///
    /// Only ever called on the zero-hit path, so the work is bounded by
    /// `cap` and paid once, when the user is already looking at an
    /// empty result list.
    ///
    /// A needle shorter than three bytes has no trigrams and yields
    /// nothing: at that length every name in the index is a
    /// "candidate", and correcting a two-character term is guesswork.
    pub fn for_each_fuzzy_candidate<F>(
        &self,
        q_lower: &str,
        min_shared: usize,
        cap: usize,
        mut f: F,
    ) where
        F: FnMut(u64, &[u8]),
    {
        let folded = posting_key(q_lower);
        let bytes = folded.as_bytes();
        if bytes.len() < 3 || min_shared == 0 {
            return;
        }
        let inner = self.inner.read();
        // Count how many of the needle's trigrams each row carries.
        // Distinct trigrams only — a repeated trigram in the needle
        // would otherwise let one row's single match count twice.
        let mut seen_trigrams: HashSet<[u8; 3]> = HashSet::new();
        let mut shared: HashMap<u32, usize> = HashMap::new();
        for w in bytes.windows(3) {
            let key = [w[0], w[1], w[2]];
            if !seen_trigrams.insert(key) {
                continue;
            }
            let Some(postings) = inner.trigrams.get(&key) else {
                continue;
            };
            let mut last: Option<u32> = None;
            for &row in postings {
                // Postings are append-only until flush, so a row can
                // appear more than once for the same trigram.
                if last == Some(row) {
                    continue;
                }
                last = Some(row);
                *shared.entry(row).or_insert(0) += 1;
            }
        }
        let mut emitted = 0usize;
        // Sort by descending overlap so `cap` keeps the most promising
        // rows rather than whichever the hash map happened to yield
        // first — and so the candidate set is deterministic.
        let mut ranked: Vec<(u32, usize)> = shared
            .into_iter()
            .filter(|&(_, n)| n >= min_shared)
            .collect();
        ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (row, _) in ranked {
            if let Some(&fid) = inner.file_ids.get(row as usize)
                && fid != u64::MAX
                && let Some(name) = name_bytes(&inner, row)
            {
                f(fid, name);
                emitted += 1;
                if cap != 0 && emitted >= cap {
                    return;
                }
            }
        }
    }

    /// Yield every live row whose extension is one of `exts`, in row
    /// order, up to `cap`.
    ///
    /// **A sequential scan of one column, which is how Everything answers
    /// its Audio and Compressed filters in a few milliseconds over half a
    /// million matches.** The extension of every row lives in `ext_ids` —
    /// four bytes each, contiguous — so testing all of them reads 20 MB
    /// straight down memory at five million rows. The alternative this
    /// replaces walked the same rows through [`for_each_live`], which
    /// reaches `file_ids`, then `rows`, then the name heap for *every*
    /// row: three sparse gathers and a per-row predicate to answer a
    /// question already sitting in one flat array.
    ///
    /// Why a filter like Everything's Audio has no faster option: it is a
    /// union of sixty-odd extensions, and a trigram seed on one of them
    /// would drop the other fifty-nine's matches. There is no needle to
    /// narrow by, so the choice is between scanning cheaply and scanning
    /// expensively.
    ///
    /// Extensions are matched by interned id, not by string. They are
    /// resolved once here, into a bitmap indexed by id — a corpus of
    /// millions of files has tens of distinct extensions, so the bitmap is
    /// tens of bytes and stays in L1 for the whole scan.
    pub fn for_each_with_ext<F>(&self, exts: &[impl AsRef<str>], cap: usize, mut f: F)
    where
        F: FnMut(NameRow<'_>),
    {
        let inner = self.inner.read();
        let mut wanted = vec![false; inner.ext_names.len()];
        let mut any = false;
        for e in exts {
            // `ext_intern` holds the lowercased form `FileRow::ext` was
            // interned under, and `ext:` is case-insensitive, so the
            // needle folds to match.
            if let Some(&id) = inner
                .ext_intern
                .get(e.as_ref().to_ascii_lowercase().as_str())
                && let Some(slot) = wanted.get_mut(id as usize)
            {
                *slot = true;
                any = true;
            }
        }
        // Not one of these extensions is in the index. Nothing can match,
        // and the scan would be twenty megabytes of `false`.
        if !any {
            return;
        }
        let mut emitted = 0usize;
        for (row_id, &eid) in inner.ext_ids.iter().enumerate() {
            if eid == NO_EXT || !wanted.get(eid as usize).copied().unwrap_or(false) {
                continue;
            }
            let Some(&fid) = inner.file_ids.get(row_id) else {
                continue;
            };
            if fid == u64::MAX {
                continue;
            }
            let Some(row) = row_at(&inner, row_id as u32, fid) else {
                continue;
            };
            f(row);
            emitted += 1;
            if cap != 0 && emitted >= cap {
                return;
            }
        }
    }

    /// Phase-5 fallback path for queries with no trigram seed (regex,
    /// pure-modifier, or wildcard like `*.txt` whose static body is
    /// shorter than three bytes). Walks every live row in `RowId`
    /// order. Stops early when the callback returns `false`.
    pub fn for_each_live<F>(&self, mut f: F)
    where
        F: FnMut(NameRow<'_>) -> bool,
    {
        let inner = self.inner.read();
        for (row_id, &fid) in inner.file_ids.iter().enumerate() {
            if fid == u64::MAX {
                continue;
            }
            if let Some(row) = row_at(&inner, row_id as u32, fid)
                && !f(row)
            {
                return;
            }
        }
    }

    /// Persist the in-memory state to `name.idx` + `name.suf` atomically
    /// via tmp-rename. Called from `Index::commit`.
    ///
    /// **PERF (Phase 13)**: Phase 4 writes both files every commit but
    /// `load_if_exists` ignores everything past the magic header — the
    /// recovery path is canonical via SQLite replay (Build Guide).
    /// Phase 5 wires the read side and trims the v1 format if it turns
    /// out the on-disk body is duplicated effort. The suffix array is
    /// also built with a naïve `sort_unstable_by` over full byte tails;
    /// for the 5M-file dataset Phase 13 swaps in DC3 / SA-IS, caps
    /// suffix length at 64 bytes, or defers construction to a
    /// background task.
    pub fn flush(&self) -> Result<(), IndexError> {
        let inner = self.inner.read();
        atomic_write(&self.idx_path, &Self::header(&inner))
    }

    /// `name.idx`'s header: magic, version, row count, heap length.
    ///
    /// **This is all `flush` writes, and the body below is why.**
    fn header(inner: &Inner) -> Vec<u8> {
        let mut idx = Vec::with_capacity(24);
        idx.extend_from_slice(MAGIC);
        idx.extend_from_slice(&VERSION.to_le_bytes());
        idx.extend_from_slice(&(inner.rows.len() as u32).to_le_bytes());
        idx.extend_from_slice(&(inner.heap.len() as u64).to_le_bytes());
        idx
    }

    /// Serialize the whole index — heap, row table, file ids, trigram
    /// postings — and write it beside the header.
    ///
    /// **Not called from [`flush`](Self::flush), for the same reason
    /// [`build_suffix_array`](Self::build_suffix_array) is not.** It was,
    /// and it made every commit cost the size of the entire index rather
    /// than the size of what had changed. `Index::commit` runs every
    /// 5 000 events during a scan, so growing a fixture to five million
    /// rows wrote a quarter of a *terabyte* — the body is roughly 350 MB
    /// by then, and there are a thousand commits on the way. Fixture
    /// construction fell from 2 272 rows/s at two hundred thousand to
    /// 362 rows/s at one and a half million, all of it here.
    ///
    /// And nothing reads it. [`load_if_exists`](Self::load_if_exists)
    /// validates the header and stops; the in-memory index is re-derived
    /// from SQLite on open, which is what makes SQLite the canonical
    /// store rather than a second copy. Kept, rather than deleted,
    /// because the format is part of the on-disk layout and a load path
    /// that wanted it would want exactly this — but from a maintenance
    /// pass, not from every commit.
    pub fn write_full_index(&self) -> Result<(), IndexError> {
        let inner = self.inner.read();
        let mut idx = Self::header(&inner);
        idx.reserve(inner.heap.len() + inner.rows.len() * 16);
        idx.extend_from_slice(&inner.heap);
        for (start, len) in &inner.rows {
            idx.extend_from_slice(&start.to_le_bytes());
            idx.extend_from_slice(&len.to_le_bytes());
        }
        for fid in &inner.file_ids {
            idx.extend_from_slice(&fid.to_le_bytes());
        }
        idx.extend_from_slice(&(inner.trigrams.len() as u32).to_le_bytes());
        for (key, postings) in &inner.trigrams {
            idx.extend_from_slice(key);
            let dedup = dedup_sorted_view(postings);
            idx.extend_from_slice(&(dedup.len() as u32).to_le_bytes());
            for r in dedup {
                idx.extend_from_slice(&r.to_le_bytes());
            }
        }
        atomic_write(&self.idx_path, &idx)
    }

    /// Build and persist the suffix array over the packed heap.
    ///
    /// **Not called from [`flush`](Self::flush), and that is the point.**
    /// It used to be, and the cost was not visible until somebody built a
    /// large fixture: a single flush at 200 000 rows spent **1.34 s** here
    /// against 25 ms building the rest of `name.idx` and 30 ms writing it
    /// — 93 % of every commit — and it grows superlinearly, because the
    /// array is rebuilt from scratch over the *entire* heap each time and
    /// sorted by comparing byte tails into it. At 5 000 rows a flush cost
    /// 20 ms; at 200 000, 1.34 s.
    ///
    /// `Index::commit` runs every 5 000 events during a scan, so this was
    /// quadratic in the size of the index for the whole of an initial
    /// scan — and every byte of it was thrown away, because nothing reads
    /// the suffix array. `suffix_mmap` is assigned and never queried; the
    /// substring search that Phase 5 was to have built on it went to the
    /// trigram postings instead.
    ///
    /// Kept rather than deleted because the construction is correct and
    /// the format is part of the on-disk layout. When a search that wants
    /// it lands, this is what it calls — but from a maintenance pass, not
    /// from the commit path, and after swapping this naive sort for
    /// DC3 / SA-IS.
    pub fn build_suffix_array(&self) -> Result<(), IndexError> {
        let inner = self.inner.read();
        // Every byte position in the heap that is not the tail of a
        // tombstoned row contributes a (row_id, offset) pair, sorted by
        // the suffix it points to.
        let mut suffixes: Vec<(u32, u32)> = Vec::with_capacity(inner.heap.len());
        for (row_id, (start, len)) in inner.rows.iter().enumerate() {
            if *len == 0 {
                continue;
            }
            for i in 0..*len {
                suffixes.push((row_id as u32, *start + i));
            }
        }
        suffixes.sort_unstable_by(|a, b| {
            let sa = &inner.heap[a.1 as usize..];
            let sb = &inner.heap[b.1 as usize..];
            sa.cmp(sb)
        });
        let mut suf_bytes = Vec::with_capacity(8 + suffixes.len() * 8);
        suf_bytes.extend_from_slice(MAGIC);
        suf_bytes.extend_from_slice(&VERSION.to_le_bytes());
        suf_bytes.extend_from_slice(&(suffixes.len() as u64).to_le_bytes());
        for (row, off) in &suffixes {
            suf_bytes.extend_from_slice(&row.to_le_bytes());
            suf_bytes.extend_from_slice(&off.to_le_bytes());
        }
        atomic_write(&self.suf_path, &suf_bytes)?;
        drop(inner);
        self.remap_suffix_array_if_present()?;
        Ok(())
    }
}

/// Phase-5 trigram intersection for a query needle. Postings are
/// monotonic-by-`row_id` (a row's id only ever grows because `upsert`
/// pushes onto a `Vec` whose len is the next row's id) so the
/// intersection is a textbook two-pointer merge with same-value-skip
/// to dedup the rare per-name repeated trigram (e.g. `aaaa` storing
/// `aaa` twice). The `BTreeSet` predecessor was the documented Phase-5
/// perf swap — Build Guide §`name_index` PERF note.
fn trigram_intersection(inner: &Inner, bytes: &[u8]) -> Vec<u32> {
    trigram_intersection_in(&inner.trigrams, inner, bytes).into_owned()
}

/// SRC-M23 — `is_punctuation` and `seed_key` are the one definition of
/// what the stripped key drops. `freally-query`'s match-mode strip
/// defers to the same predicate, so the seed can never drop *less* than
/// a mode does, which is what would turn the superset filter into a
/// silent miss.
pub fn is_punctuation(c: char) -> bool {
    // `char` has no `is_punctuation`, and pulling in a Unicode-category
    // crate to satisfy one predicate is not worth the dependency. Over
    // the non-ASCII range "not alphanumeric, not whitespace, not a
    // control character" is exactly punctuation and symbols.
    c.is_ascii_punctuation()
        || (!c.is_ascii() && !c.is_alphanumeric() && !c.is_whitespace() && !c.is_control())
}

/// The stripped form a name is indexed under, and the form a needle has
/// to be put in to look it up: punctuation and whitespace removed.
///
/// Borrows straight back when there is nothing to drop, which is the
/// common case for a needle and for most filenames.
pub fn seed_key(s: &str) -> std::borrow::Cow<'_, str> {
    // Diacritics fold here too, and they have to. The seed is only a
    // valid pre-filter if it drops *at least* everything the match-time
    // ladder drops, and the default `match_diacritics: false` folds them
    // on both sides. Without this, Ignore Punctuation plus the default
    // diacritic handling would seed `cafe` against a stored key of
    // `cafénotestxt`, whose trigrams do not contain `afe` — an empty
    // intersection and a silent zero-hit on a file that plainly matches.
    //
    // Folding more than a given mode asks for is always safe: NFKD maps
    // each character independently, so the image of a contiguous
    // substring stays contiguous, and the candidate set stays a
    // superset. The exact test then runs per row as before.
    // ASCII is already its own NFKD, so a pure-ASCII string with nothing
    // to drop is handed straight back.
    let drops = s.chars().any(|c| is_punctuation(c) || c.is_whitespace());
    if s.is_ascii() && !drops {
        return std::borrow::Cow::Borrowed(s);
    }
    std::borrow::Cow::Owned(
        strip_diacritics(s)
            .chars()
            .filter(|c| !is_punctuation(*c) && !c.is_whitespace())
            .collect(),
    )
}

/// The form the primary postings hold a key's trigrams in, and the form a
/// needle is looked up in: accents folded, everything else as stored.
///
/// Search › Match Diacritics is off by default, which folds accents on
/// both sides, so a seed over the raw bytes ruled out the very rows the
/// match would accept: `cafe` never reached `café-menu.txt` and `nötes`
/// never reached `notes-alpha.txt` (found 2026-11-17 by the app leg).
/// Folding is a superset filter, as `seed_key`'s note explains: an
/// accent-exact search still gets its row, and the per-row test keeps it
/// exact. The postings are rebuilt in memory at every open, so nothing on
/// disk changes; ASCII, the common case, is handed straight back.
fn posting_key(s: &str) -> std::borrow::Cow<'_, str> {
    if s.is_ascii() {
        std::borrow::Cow::Borrowed(s)
    } else {
        std::borrow::Cow::Owned(strip_diacritics(s))
    }
}

/// NFKD-decompose, drop combining marks, recompose.
///
/// Lives here rather than in `freally-query` because the stripped seed
/// key is built from it and the match-time ladder consumes it: two
/// implementations that disagreed would make the seed drop *less* than
/// a mode does, which turns the superset filter into a silent miss.
pub fn strip_diacritics(s: &str) -> String {
    s.nfkd().filter(|c| !is_combining_mark(*c)).collect()
}

fn is_combining_mark(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF |
        0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

/// Add one row's stripped-key trigrams to `map`, skipping tombstones and
/// anything that is not valid UTF-8.
fn seed_row(inner: &Inner, row_id: u32, map: &mut HashMap<[u8; 3], Vec<u32>>) {
    if inner.file_ids.get(row_id as usize).copied() == Some(u64::MAX) {
        return;
    }
    let Some(name) = name_bytes(inner, row_id) else {
        return;
    };
    let Ok(text) = std::str::from_utf8(name) else {
        return;
    };
    push_trigrams(map, seed_key(text).as_bytes(), row_id);
}

/// Push every 3-byte window of `bytes` into `map` under `row_id`.
///
/// Three callers: the raw postings and the stripped postings in `upsert`,
/// and the lazy stripped build in `ensure_seed_trigrams`. The last two
/// must agree byte for byte or the seed index stops describing the index
/// it mirrors — and the symptom of that is a query returning nothing,
/// with nothing logged.
fn push_trigrams(map: &mut HashMap<[u8; 3], Vec<u32>>, bytes: &[u8], row_id: u32) {
    if bytes.len() < 3 {
        return;
    }
    for w in bytes.windows(3) {
        let postings = map.entry([w[0], w[1], w[2]]).or_default();
        // Every posting list is ascending, and `trigram_intersection_in`
        // depends on it: it merges the lists as they are, without sorting
        // them first. That holds because a row id is `rows.len()` at the
        // moment the row is appended, so it only ever grows, and because
        // `ensure_seed_trigrams` walks row ids in order. Asserted rather
        // than assumed — a future caller that pushes out of order would
        // otherwise make queries quietly return fewer rows.
        debug_assert!(
            postings.last().is_none_or(|&prev| prev <= row_id),
            "trigram postings must stay ascending: pushed {row_id} after {:?}",
            postings.last()
        );
        postings.push(row_id);
    }
}

/// Yield `(file_id, name)` for the rows `bytes` selects out of `trigrams`,
/// skipping tombstones, stopping at `cap`.
///
/// Both public readers are this function with a different postings map.
/// They were briefly two copies, and the copies had already diverged: one
/// materialized every live row id into a `Vec` for the short-needle case
/// where the other streamed. `cap` accounting and the tombstone test now
/// live in one place, which is what stops the two seeding paths answering
/// differently.
fn emit_candidates<F>(
    inner: &Inner,
    trigrams: &HashMap<[u8; 3], Vec<u32>>,
    bytes: &[u8],
    cap: usize,
    mut f: F,
) where
    F: FnMut(NameRow<'_>),
{
    let mut emitted = 0usize;
    let mut emit = |row_id: u32, fid: u64, f: &mut F| -> bool {
        let Some(row) = row_at(inner, row_id, fid) else {
            return true;
        };
        f(row);
        emitted += 1;
        cap == 0 || emitted < cap
    };
    // Below three bytes there is nothing to intersect, so every live row
    // is a candidate — streamed rather than collected, so `cap` can stop
    // it early instead of after materializing the whole index.
    if bytes.len() < 3 {
        for (row_id, &fid) in inner.file_ids.iter().enumerate() {
            if fid != u64::MAX && !emit(row_id as u32, fid, &mut f) {
                return;
            }
        }
        return;
    }
    // A single-trigram needle gets the posting list borrowed rather than
    // copied, and that list repeats a row once per occurrence of the
    // trigram in its name. Skipping repeats here rather than materializing
    // a deduped copy is the point of borrowing it.
    let mut last: Option<u32> = None;
    for r in trigram_intersection_in(trigrams, inner, bytes)
        .iter()
        .copied()
    {
        if last == Some(r) {
            continue;
        }
        last = Some(r);
        if let Some(&fid) = inner.file_ids.get(r as usize)
            && fid != u64::MAX
            && !emit(r, fid, &mut f)
        {
            return;
        }
    }
}

/// Row ids whose name carries every trigram of `bytes`, ascending.
///
/// **Borrows rather than copies whenever it can.** The old shape ran
/// `postings.to_vec()` + `sort_unstable()` on the *first* trigram's
/// posting list before intersecting anything — on every query, on a list
/// that for a common trigram is a sizeable fraction of the whole index.
/// Neither the copy nor the sort was buying anything: `push_trigrams`
/// only ever appends the row id it is currently creating, so a posting
/// list is already ascending, and [`intersect_sorted`] already tolerates
/// the repeats a name like `aaaa` produces. The one caller that sees a
/// borrowed list unfiltered is [`emit_candidates`], which skips repeats
/// as it walks.
///
/// **Rarest trigram first.** Each merge costs the length of both inputs,
/// so intersecting from the shortest posting list keeps the running set —
/// and therefore every later merge — as small as the query allows.
/// `report` typically has one rare trigram and three common ones; leading
/// with the rare one means the common lists are walked against a handful
/// of rows instead of against each other.
fn trigram_intersection_in<'a>(
    trigrams: &'a HashMap<[u8; 3], Vec<u32>>,
    inner: &Inner,
    bytes: &[u8],
) -> Cow<'a, [u32]> {
    if bytes.len() < 3 {
        // Caller (the Phase-5 fallbacks) handles short needles.
        return Cow::Owned(
            inner
                .file_ids
                .iter()
                .enumerate()
                .filter_map(|(i, fid)| (*fid != u64::MAX).then_some(i as u32))
                .collect(),
        );
    }
    let mut lists: Vec<&[u32]> = Vec::with_capacity(bytes.len() - 2);
    for w in bytes.windows(3) {
        match trigrams.get(&[w[0], w[1], w[2]]) {
            // A trigram nothing carries means nothing can match.
            None => return Cow::Owned(Vec::new()),
            Some(v) => lists.push(v),
        }
    }
    lists.sort_unstable_by_key(|l| l.len());
    let mut acc = Cow::Borrowed(lists[0]);
    for l in &lists[1..] {
        if acc.is_empty() {
            break;
        }
        acc = Cow::Owned(intersect_sorted(&acc, l));
    }
    acc
}

fn intersect_sorted(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len().min(b.len()));
    let (mut i, mut j) = (0usize, 0usize);
    let mut last: Option<u32> = None;
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                if last != Some(a[i]) {
                    out.push(a[i]);
                    last = Some(a[i]);
                }
                i += 1;
                j += 1;
            }
        }
    }
    out
}

/// A [`NameRow`] view of a live row, or `None` if the row is tombstoned.
///
/// Reads the name and nothing else — every column is behind an accessor.
/// See [`NameRow`] for why.
fn row_at(inner: &Inner, row_id: u32, file_id: u64) -> Option<NameRow<'_>> {
    let key = name_bytes(inner, row_id)?;
    Some(NameRow {
        file_id,
        key,
        inner,
        row_id,
    })
}

fn name_bytes(inner: &Inner, row_id: u32) -> Option<&[u8]> {
    let (start, len) = *inner.rows.get(row_id as usize)?;
    if len == 0 {
        return None;
    }
    let s = start as usize;
    let e = s + len as usize;
    inner.heap.get(s..e)
}

fn dedup_sorted_view(postings: &[u32]) -> Vec<u32> {
    let mut v: Vec<u32> = postings.to_vec();
    v.sort_unstable();
    v.dedup();
    v
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), IndexError> {
    let tmp = tmp_path(path);
    {
        let mut f = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)
            .map_err(|e| IndexError::io(&tmp, e))?;
        f.write_all(bytes).map_err(|e| IndexError::io(&tmp, e))?;
        f.sync_all().map_err(|e| IndexError::io(&tmp, e))?;
    }
    std::fs::rename(&tmp, path).map_err(|e| IndexError::io(path, e))?;
    Ok(())
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".tmp");
    PathBuf::from(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index_with(names: &[&str]) -> (tempfile::TempDir, NameIndex) {
        let dir = tempfile::tempdir().expect("tempdir");
        let ni = NameIndex::open(dir.path()).expect("open");
        for (i, n) in names.iter().enumerate() {
            ni.upsert(&crate::test_row(i as i64, n)).expect("upsert");
        }
        (dir, ni)
    }

    /// Search › Match Diacritics is off by default, which folds accents on
    /// both sides; the trigram seed has to fold them too, or it rules out
    /// the very row the match would accept (found 2026-11-17 by the app
    /// leg: `cafe` never found `café-menu.txt`, `nötes` never found
    /// `notes-alpha.txt`). Folding is a superset filter: an accent-exact
    /// search still gets its row, and the per-row test keeps it exact.
    #[test]
    fn the_seed_finds_a_name_under_either_spelling_of_its_accents() {
        let (_dir, ni) = index_with(&["srcfx-café-menu.txt", "srcfx-notes-alpha.txt"]);
        let names = |q: &str| {
            let mut v = Vec::new();
            ni.for_each_candidate_named(q, 0, |row| {
                v.push(String::from_utf8_lossy(row.key).into_owned());
            });
            v.sort();
            v
        };
        assert_eq!(names("cafe"), vec!["srcfx-café-menu.txt"]);
        assert_eq!(names("café"), vec!["srcfx-café-menu.txt"]);
        assert_eq!(names("nötes"), vec!["srcfx-notes-alpha.txt"]);
        assert_eq!(names("notes"), vec!["srcfx-notes-alpha.txt"]);
        assert_eq!(ni.candidates("cafe"), vec![0]);
    }

    /// A commit must cost what changed, not what the index holds.
    ///
    /// Both halves of `flush` used to be O(entire index): the suffix
    /// array, and the serialized body of `name.idx`. Neither is read.
    /// Asserting on the *file size* rather than on a duration — a timing
    /// assertion on a shared runner measures the runner, and the thing
    /// that went wrong is that a commit produced hundreds of megabytes at
    /// all.
    #[test]
    fn a_commit_writes_a_header_not_the_whole_index() {
        let (dir, ni) = index_with(&["alpha.txt", "beta.txt", "gamma.txt"]);
        ni.flush().expect("flush");
        let idx = dir.path().join("name.idx");
        let flushed = std::fs::metadata(&idx).expect("stat").len();
        assert_eq!(flushed, 24, "flush wrote a body, not just the header");

        // The body is still writable on demand, and is bigger — which is
        // the whole point of not writing it a thousand times per scan.
        ni.write_full_index().expect("full");
        let full = std::fs::metadata(&idx).expect("stat").len();
        assert!(full > flushed, "the full index should exceed the header");

        // And a header-only file still opens: the load path validates the
        // header and re-derives everything from SQLite.
        ni.flush().expect("reflush");
        NameIndex::open(dir.path()).expect("a header-only index must open");
    }

    /// The commit path must not build the suffix array.
    ///
    /// It did, and at 200 000 rows that was 1.34 s of a 1.4 s flush —
    /// rebuilt over the whole heap, every commit, for an artifact nothing
    /// reads. `Index::commit` runs every 5 000 events during a scan, so
    /// the cost was quadratic in the size of the index across an initial
    /// scan of a large disk.
    ///
    /// Asserting on the *file* rather than on a duration: a timing
    /// assertion on a shared runner measures the runner, and the thing
    /// that actually went wrong is that a flush produced this at all.
    #[test]
    fn flushing_does_not_build_the_suffix_array() {
        let (dir, ni) = index_with(&["alpha.txt", "beta.txt", "gamma.txt"]);
        ni.flush().expect("flush");
        assert!(
            dir.path().join("name.idx").exists(),
            "flush should still write the index itself"
        );
        assert!(
            !dir.path().join("name.suf").exists(),
            "flush rebuilt the suffix array — that cost 93% of every commit"
        );
    }

    /// And the builder still works, so the capability is parked rather
    /// than lost.
    #[test]
    fn the_suffix_array_can_still_be_built_on_demand() {
        let (dir, ni) = index_with(&["alpha.txt", "beta.txt"]);
        ni.build_suffix_array().expect("build");
        let suf = dir.path().join("name.suf");
        assert!(suf.exists());
        let bytes = std::fs::read(&suf).expect("read");
        assert_eq!(&bytes[0..8], MAGIC);
        // Header is magic + version + count; one entry per live byte.
        let count = u64::from_le_bytes(bytes[12..20].try_into().unwrap());
        assert_eq!(count as usize, "alpha.txt".len() + "beta.txt".len());
    }

    fn fuzzy(ni: &NameIndex, q: &str, min_shared: usize) -> Vec<String> {
        let mut out = Vec::new();
        ni.for_each_fuzzy_candidate(q, min_shared, 32, |_, name| {
            out.push(String::from_utf8_lossy(name).to_string());
        });
        out
    }

    #[test]
    fn a_typo_finds_no_substring_candidate_but_does_find_a_fuzzy_one() {
        let (_d, ni) = index_with(&["freally", "unrelated"]);
        // The substring path intersects every trigram, so the stray
        // `lll` in the typo collapses it to nothing. That failure is
        // exactly what SRC-M11 exists to rescue.
        let mut strict = Vec::new();
        ni.for_each_candidate_named("freallly", 32, |r| {
            strict.push(String::from_utf8_lossy(r.key).to_string())
        });
        assert!(
            strict.is_empty(),
            "substring path unexpectedly matched: {strict:?}"
        );

        let loose = fuzzy(&ni, "freallly", 3);
        assert!(loose.contains(&"freally".to_string()), "got {loose:?}");
    }

    #[test]
    fn candidates_are_ordered_by_shared_trigram_count() {
        let (_d, ni) = index_with(&["quarterly-report", "quarterly-budget", "zzzzzz"]);
        let out = fuzzy(&ni, "quarterly-reprot", 3);
        assert_eq!(
            out.first().map(String::as_str),
            Some("quarterly-report"),
            "closest name should rank first, got {out:?}"
        );
        assert!(!out.contains(&"zzzzzz".to_string()));
    }

    #[test]
    fn the_cap_bounds_the_candidate_set() {
        let names: Vec<String> = (0..50).map(|i| format!("report-{i:02}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let (_d, ni) = index_with(&refs);
        let mut n = 0usize;
        ni.for_each_fuzzy_candidate("report", 3, 5, |_, _| n += 1);
        assert_eq!(n, 5);
    }

    #[test]
    fn a_needle_shorter_than_a_trigram_yields_nothing() {
        let (_d, ni) = index_with(&["freally"]);
        assert!(fuzzy(&ni, "fr", 1).is_empty());
        assert!(fuzzy(&ni, "", 1).is_empty());
    }

    #[test]
    fn a_removed_row_is_never_offered() {
        let (_d, ni) = index_with(&["freally", "freallz"]);
        ni.remove(0).expect("remove");
        let out = fuzzy(&ni, "freallly", 3);
        assert!(!out.contains(&"freally".to_string()), "got {out:?}");
    }

    #[test]
    fn raising_min_shared_narrows_the_set() {
        let (_d, ni) = index_with(&["quarterly-report", "quarterly-budget"]);
        let loose = fuzzy(&ni, "quarterly-report", 3).len();
        let tight = fuzzy(&ni, "quarterly-report", 12).len();
        assert!(tight <= loose, "loose={loose} tight={tight}");
        assert!(tight >= 1, "the exact name must still qualify");
    }
}
