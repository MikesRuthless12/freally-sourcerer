//! In-memory + on-disk property cache.
//!
//! Deliberately the same machine as [`freally_audio::AudioCache`]:
//! path-keyed map, `mtime_ns` beside each entry for invalidation,
//! single-flight through a `Condvar` so two threads racing on one path
//! do not both read the header, atomic tmp+rename on flush.
//!
//! Three things it does that the audio cache does not:
//!
//! - **Per-group toggles** (SRC-N01). A user who never searches fonts
//!   turns the `Font` group off; the extractor still runs (one read
//!   serves several groups) but its rows are dropped before they are
//!   handed out, so the toggle is honoured immediately rather than after
//!   a cache sweep.
//! - **Per-format budgets** (SRC-N01). A malformed 2 GB MKV must not
//!   hold a query open. Each group carries a deadline; the extractors
//!   check it at every loop that could be long.
//! - **Shared payloads.** A hit hands out an `Arc`, not a copy. The
//!   alternative — cloning the `BTreeMap` and every `String` in it —
//!   costs an allocation per property per row, on a path that runs once
//!   per surviving row of every property query.
//!
//! **Misses are cached, in memory only.** A `.txt` has no properties and
//! never will, and a query that touches ten thousand rows must not
//! re-ask ten thousand times per keystroke. But an empty entry is worth
//! nothing on disk and there is one per file in the index: [`flush`]
//! skips them, so a whole-index `width:>1920` does not turn the cache
//! file into a list of every file that has no width.
//!
//! [`flush`]: PropertyCache::flush

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};
use serde::{Deserialize, Serialize};

use crate::error::PropertyError;
use crate::extract::{ExtractOpts, extract_routed, format_for};
use crate::map::PropertyMap;
use crate::provider::PropertyProvider;
use crate::registry::PropertyGroup;

/// Bumped when an incompatible schema change lands. A bump discards the
/// old file rather than migrating it: every entry is re-derivable from
/// the file it describes, so a rebuild costs one header read.
const SCHEMA_VERSION: u32 = 1;

/// What a single extraction may spend before it is abandoned. Generous
/// next to the audio lens's five seconds because these are header reads,
/// and stingy next to a full decode because that is the point.
pub const DEFAULT_BUDGET: Duration = Duration::from_millis(750);

/// SRC-N15 asks for a "hard time budget" of its own: a SQLite peek runs
/// real queries against a file someone else wrote.
pub const DEFAULT_SQLITE_BUDGET: Duration = Duration::from_millis(1_500);

/// How much longer the SQLite group gets than everything else. Applied
/// when a caller sets one budget for the whole lens, so the distinction
/// the defaults draw survives the settings panel — which has one number
/// in it.
const SQLITE_BUDGET_RATIO: u32 = 2;

/// One entry, as it appears on disk.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CacheEntry {
    pub mtime_ns: i64,
    pub props: PropertyMap,
}

/// One entry, in memory. The payload is shared rather than copied,
/// because every reader wants the same map and none of them mutate it.
#[derive(Debug, Clone)]
struct MemEntry {
    mtime_ns: i64,
    props: Arc<PropertyMap>,
    /// The group-filtered view of `props`, with the generation of the
    /// disabled set it was built for.
    ///
    /// Filtering has to happen on read — switching a group back on
    /// must restore its values without re-extracting the file — but
    /// doing it on *every* read meant a deep copy of the whole map per
    /// row of every query, for as long as any group stayed off. That
    /// is exactly the per-row allocation the `Arc` exists to avoid,
    /// payable forever for a setting the user touched once. Built at
    /// most once per entry per change instead.
    filtered: Option<(u64, Arc<PropertyMap>)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OnDisk {
    version: u32,
    entries: HashMap<String, CacheEntry>,
}

impl Default for OnDisk {
    fn default() -> Self {
        Self {
            version: SCHEMA_VERSION,
            entries: HashMap::new(),
        }
    }
}

#[derive(Debug)]
pub struct PropertyCache {
    map: Mutex<HashMap<PathBuf, MemEntry>>,
    persist_to: Option<PathBuf>,
    enabled: AtomicBool,
    /// Groups the user has switched off. Empty is the default, and the
    /// common case, so the check costs an `is_empty()` on the hot path.
    disabled_groups: Mutex<HashSet<PropertyGroup>>,
    /// Bumped whenever `disabled_groups` actually moves, which retires
    /// every entry's memoized filtered view at once without walking the
    /// map. See [`MemEntry::filtered`].
    groups_generation: AtomicU64,
    budgets: Mutex<BTreeMap<PropertyGroup, Duration>>,
    /// Set by every write, cleared by a successful flush. The daemon
    /// persists its config on a dozen unrelated events; without this,
    /// each one would rewrite the whole cache file.
    dirty: AtomicBool,
    in_flight: Mutex<HashSet<PathBuf>>,
    in_flight_cv: Condvar,
}

impl Default for PropertyCache {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyCache {
    pub fn new() -> Self {
        Self {
            map: Mutex::new(HashMap::new()),
            persist_to: None,
            enabled: AtomicBool::new(true),
            disabled_groups: Mutex::new(HashSet::new()),
            groups_generation: AtomicU64::new(0),
            budgets: Mutex::new(BTreeMap::new()),
            dirty: AtomicBool::new(false),
            in_flight: Mutex::new(HashSet::new()),
            in_flight_cv: Condvar::new(),
        }
    }

    /// Load (or initialise) a cache backed by `path`. A missing file is
    /// not an error; a file from an older schema is discarded.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, PropertyError> {
        let path = path.into();
        let map = if path.exists() {
            let body = std::fs::read(&path).map_err(|e| PropertyError::io(&path, e))?;
            if body.is_empty() {
                HashMap::new()
            } else {
                // A file it cannot read (cut short, or holding the `null`
                // an infinite float once left) starts the cache empty: it
                // failed every start after (Gemini's review, B-29).
                let on_disk = serde_json::from_slice::<OnDisk>(&body).unwrap_or_else(|e| {
                    tracing::warn!("property cache unreadable ({e}); starting empty");
                    OnDisk {
                        version: SCHEMA_VERSION,
                        entries: Default::default(),
                    }
                });
                if on_disk.version != SCHEMA_VERSION {
                    tracing::info!(
                        "property cache schema bumped {} -> {}; discarding old entries",
                        on_disk.version,
                        SCHEMA_VERSION
                    );
                    HashMap::new()
                } else {
                    on_disk
                        .entries
                        .into_iter()
                        .map(|(k, v)| {
                            (
                                PathBuf::from(k),
                                MemEntry {
                                    mtime_ns: v.mtime_ns,
                                    props: Arc::new(v.props),
                                    filtered: None,
                                },
                            )
                        })
                        .collect()
                }
            }
        } else {
            HashMap::new()
        };

        Ok(Self {
            map: Mutex::new(map),
            persist_to: Some(path),
            ..Self::new()
        })
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    /// Turn one property group on or off. Takes effect for entries
    /// extracted from here on; already-cached rows of a group that was
    /// just switched off are filtered on read, so the toggle is honest
    /// immediately without a cache sweep.
    pub fn set_group_enabled(&self, group: PropertyGroup, enabled: bool) {
        let changed = {
            let mut g = self.disabled_groups.lock();
            if enabled {
                g.remove(&group)
            } else {
                g.insert(group)
            }
        };
        // Retires every memoized filtered view at once, without walking
        // the map or dropping what was extracted: an entry rebuilds its
        // own view the next time it is read, and switching a group back
        // on restores its values with no re-extraction.
        if changed {
            self.groups_generation.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn is_group_enabled(&self, group: PropertyGroup) -> bool {
        !self.disabled_groups.lock().contains(&group)
    }

    /// Override the extraction budget for one group.
    pub fn set_budget(&self, group: PropertyGroup, budget: Duration) {
        self.budgets.lock().insert(group, budget);
    }

    /// Set every group's budget from one number, keeping the ratio the
    /// defaults encode.
    ///
    /// The settings panel has a single "per-file extraction budget"
    /// field, and writing it into all eleven groups verbatim would
    /// silently delete [`DEFAULT_SQLITE_BUDGET`] — the one budget
    /// SRC-N15 asks for by name — the first time a user opened Settings.
    pub fn set_budget_for_all(&self, base: Duration) {
        for group in PropertyGroup::ALL {
            let budget = match group {
                PropertyGroup::Sqlite => base * SQLITE_BUDGET_RATIO,
                _ => base,
            };
            self.set_budget(*group, budget);
        }
    }

    pub fn budget(&self, group: PropertyGroup) -> Duration {
        self.budgets
            .lock()
            .get(&group)
            .copied()
            .unwrap_or(match group {
                PropertyGroup::Sqlite => DEFAULT_SQLITE_BUDGET,
                _ => DEFAULT_BUDGET,
            })
    }

    pub fn len(&self) -> usize {
        self.map.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.lock().is_empty()
    }

    pub fn clear(&self) {
        self.map.lock().clear();
        self.dirty.store(true, Ordering::Relaxed);
    }

    /// True when there are writes a [`flush`](Self::flush) has not
    /// persisted yet.
    pub fn is_dirty(&self) -> bool {
        self.dirty.load(Ordering::Relaxed)
    }

    /// Drop one entry. The daemon's journal subscriber calls this on a
    /// Modify event; the `mtime_ns` check below covers the case where it
    /// does not get there first.
    pub fn invalidate(&self, path: &Path) -> bool {
        let removed = self.map.lock().remove(path).is_some();
        if removed {
            self.dirty.store(true, Ordering::Relaxed);
        }
        removed
    }

    /// Cache-only lookup — no extraction. Returns `None` on a miss or on
    /// an entry whose recorded mtime disagrees with the caller's.
    ///
    /// The returned map is shared with the cache. Callers read it and
    /// drop it; nothing mutates a cached map in place.
    pub fn lookup(&self, path: &Path, mtime_ns: i64) -> Option<Arc<PropertyMap>> {
        let generation = self.groups_generation.load(Ordering::Relaxed);
        let mut m = self.map.lock();
        let entry = m.get_mut(path)?;
        if entry.mtime_ns != mtime_ns {
            return None;
        }
        // Nothing switched off: the default, and the whole point of the
        // `Arc` — the caller gets the cached allocation itself.
        if self.disabled_groups.lock().is_empty() {
            return Some(Arc::clone(&entry.props));
        }
        // Otherwise the filtered view, built at most once per entry per
        // change to the disabled set rather than once per row per query.
        if let Some((built_for, filtered)) = &entry.filtered {
            if *built_for == generation {
                return Some(Arc::clone(filtered));
            }
        }
        let filtered = self.apply_group_filter(Arc::clone(&entry.props));
        entry.filtered = Some((generation, Arc::clone(&filtered)));
        Some(filtered)
    }

    pub fn insert(&self, path: PathBuf, mtime_ns: i64, props: PropertyMap) {
        self.insert_shared(path, mtime_ns, Arc::new(props));
    }

    fn insert_shared(&self, path: PathBuf, mtime_ns: i64, props: Arc<PropertyMap>) {
        self.map.lock().insert(
            path,
            MemEntry {
                mtime_ns,
                props,
                filtered: None,
            },
        );
        self.dirty.store(true, Ordering::Relaxed);
    }

    /// Drop the rows of any switched-off group.
    ///
    /// Returns the same `Arc` untouched in the common case — no group
    /// disabled — so the filter costs one `is_empty()` rather than a
    /// copy of the map.
    fn apply_group_filter(&self, props: Arc<PropertyMap>) -> Arc<PropertyMap> {
        let disabled: HashSet<PropertyGroup> = {
            let guard = self.disabled_groups.lock();
            if guard.is_empty() {
                return props;
            }
            guard.clone()
        };
        let mut filtered = (*props).clone();
        filtered.retain_groups(&|g| !disabled.contains(&g));
        Arc::new(filtered)
    }

    /// Write the in-memory map to disk via tmp+rename. No-op for a cache
    /// built by [`PropertyCache::new`], and a no-op when nothing has
    /// changed since the last successful flush.
    ///
    /// Non-UTF-8 path keys are skipped with a warning rather than
    /// lossily converted: a lossy key would name a different file on
    /// reload, and serving one file's properties for another is worse
    /// than re-extracting.
    pub fn flush(&self) -> Result<(), PropertyError> {
        let Some(path) = self.persist_to.as_ref() else {
            return Ok(());
        };
        if !self.dirty.swap(false, Ordering::Relaxed) {
            return Ok(());
        }
        let snapshot = {
            let m = self.map.lock();
            let mut entries = HashMap::with_capacity(m.len());
            for (k, v) in m.iter() {
                // An empty map is the negative cache, and the negative
                // cache is worth exactly nothing across a restart: the
                // file is still not a PNG, and finding that out again
                // costs one `open`. Writing it would cost one JSON
                // object per file in the index.
                if v.props.is_empty() {
                    continue;
                }
                match k.to_str() {
                    Some(s) => {
                        entries.insert(
                            s.to_string(),
                            CacheEntry {
                                mtime_ns: v.mtime_ns,
                                props: (*v.props).clone(),
                            },
                        );
                    }
                    None => tracing::warn!(
                        "property cache: skipping non-UTF-8 path key on flush — {}",
                        k.display()
                    ),
                }
            }
            OnDisk {
                version: SCHEMA_VERSION,
                entries,
            }
        };
        // Compact, not pretty: nothing reads this file by hand, and the
        // indentation roughly doubles both the bytes and the time.
        let body = serde_json::to_vec(&snapshot)?;
        let tmp = path.with_extension("json.tmp");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| PropertyError::io(path, e))?;
        }
        // Any failure past here leaves the write undone, so put the
        // dirty flag back rather than losing the entries silently.
        let write = std::fs::write(&tmp, &body)
            .and_then(|()| std::fs::rename(&tmp, path))
            .map_err(|e| PropertyError::io(path, e));
        if write.is_err() {
            self.dirty.store(true, Ordering::Relaxed);
        }
        write
    }

    /// The cold path: extract, filter, and record.
    fn extract_and_cache(
        &self,
        path: &Path,
        mtime_ns: i64,
    ) -> Result<Option<Arc<PropertyMap>>, PropertyError> {
        // Routed once and passed down: `extract_routed` would otherwise
        // resolve it again, which for an extensionless file means a
        // second `open` of the same sixteen bytes.
        let format = format_for(path);
        let budget = format
            .map(|f| self.budget(f.budget_group()))
            .unwrap_or(DEFAULT_BUDGET);
        let opts = ExtractOpts {
            deadline: Some(Instant::now() + budget),
        };
        let props = match extract_routed(path, format, &opts) {
            Ok(p) => Arc::new(p),
            // Unreadable is not the same as propertyless. A file behind
            // a permission the user is about to grant, or on a volume
            // being unplugged as we read it, should be re-tried on the
            // next query rather than remembered as empty for as long as
            // its mtime holds.
            Err(e) => {
                tracing::debug!(error = %e, path = %path.display(), "property extraction failed");
                return Ok(None);
            }
        };
        self.insert_shared(path.to_path_buf(), mtime_ns, Arc::clone(&props));
        Ok(Some(self.apply_group_filter(props)))
    }
}

impl PropertyProvider for PropertyCache {
    fn get(&self, path: &Path, mtime_ns: i64) -> Result<Option<Arc<PropertyMap>>, PropertyError> {
        if !self.is_enabled() {
            return Ok(None);
        }
        if let Some(hit) = self.lookup(path, mtime_ns) {
            return Ok(Some(hit));
        }
        // Single-flight. A first-run query over a folder of RAW files
        // has every worker landing on the same paths; without this they
        // all read the same headers.
        {
            let mut in_flight = self.in_flight.lock();
            while in_flight.contains(path) {
                self.in_flight_cv.wait(&mut in_flight);
                drop(in_flight);
                if let Some(hit) = self.lookup(path, mtime_ns) {
                    return Ok(Some(hit));
                }
                in_flight = self.in_flight.lock();
            }
            in_flight.insert(path.to_path_buf());
        }
        // RAII so a panic inside an extractor still releases the slot
        // and wakes the waiters.
        struct InFlightGuard<'a> {
            cache: &'a PropertyCache,
            path: PathBuf,
        }
        impl Drop for InFlightGuard<'_> {
            fn drop(&mut self) {
                let mut s = self.cache.in_flight.lock();
                s.remove(&self.path);
                self.cache.in_flight_cv.notify_all();
            }
        }
        let _guard = InFlightGuard {
            cache: self,
            path: path.to_path_buf(),
        };

        self.extract_and_cache(path, mtime_ns)
    }

    fn get_cached(&self, path: &Path, mtime_ns: i64) -> Option<Arc<PropertyMap>> {
        if !self.is_enabled() {
            return None;
        }
        self.lookup(path, mtime_ns)
    }
}

impl PropertyProvider for Arc<PropertyCache> {
    fn get(&self, path: &Path, mtime_ns: i64) -> Result<Option<Arc<PropertyMap>>, PropertyError> {
        self.as_ref().get(path, mtime_ns)
    }

    fn get_cached(&self, path: &Path, mtime_ns: i64) -> Option<Arc<PropertyMap>> {
        self.as_ref().get_cached(path, mtime_ns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::PropertyId;
    use crate::value::PropertyValue;
    use tempfile::tempdir;

    fn fixture() -> PropertyMap {
        let mut m = PropertyMap::new();
        m.insert(PropertyId::Width, 4032i64);
        m.insert(PropertyId::Height, 3024i64);
        m.insert(PropertyId::Iso, 400i64);
        m
    }

    #[test]
    fn lookup_hits_when_mtime_matches() {
        let cache = PropertyCache::new();
        let path = PathBuf::from("/tmp/shot.jpg");
        cache.insert(path.clone(), 100, fixture());
        assert!(cache.lookup(&path, 100).is_some());
        assert!(cache.lookup(&path, 101).is_none());
    }

    #[test]
    fn a_hit_shares_the_cached_map_rather_than_copying_it() {
        // The per-row cost of the whole lens. Two lookups of the same
        // entry must hand back the same allocation.
        let cache = PropertyCache::new();
        let path = PathBuf::from("/tmp/shot.jpg");
        cache.insert(path.clone(), 100, fixture());
        let a = cache.lookup(&path, 100).unwrap();
        let b = cache.lookup(&path, 100).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
    }

    #[test]
    fn disabled_lens_returns_none_even_on_a_hit() {
        let cache = PropertyCache::new();
        let path = PathBuf::from("/tmp/shot.jpg");
        cache.insert(path.clone(), 100, fixture());
        cache.set_enabled(false);
        assert!(cache.get(&path, 100).unwrap().is_none());
        assert!(cache.get_cached(&path, 100).is_none());
    }

    #[test]
    fn a_disabled_group_is_filtered_out_of_an_existing_entry() {
        // The toggle has to be honest immediately. Sweeping the whole
        // cache on a settings change would be the alternative, and it
        // would be slower and no more correct.
        let cache = PropertyCache::new();
        let path = PathBuf::from("/tmp/shot.jpg");
        cache.insert(path.clone(), 100, fixture());
        cache.set_group_enabled(PropertyGroup::Exif, false);
        let got = cache.lookup(&path, 100).unwrap();
        assert!(got.contains(PropertyId::Width));
        assert!(!got.contains(PropertyId::Iso));
        // ...and turning it back on restores it, because the row was
        // filtered on read rather than deleted.
        cache.set_group_enabled(PropertyGroup::Exif, true);
        assert!(cache.lookup(&path, 100).unwrap().contains(PropertyId::Iso));
    }

    #[test]
    fn a_filtered_hit_is_built_once_rather_than_once_per_row() {
        // The sibling test above pins *what* a disabled group does. This
        // pins what it costs. Filtering on every read is a deep copy of
        // the map per row of every query, for as long as the group stays
        // off — so the filtered view is memoized, and two reads must
        // hand back the same allocation exactly as two unfiltered reads
        // do.
        let cache = PropertyCache::new();
        let path = PathBuf::from("/tmp/shot.jpg");
        cache.insert(path.clone(), 100, fixture());
        cache.set_group_enabled(PropertyGroup::Exif, false);

        let a = cache.lookup(&path, 100).unwrap();
        let b = cache.lookup(&path, 100).unwrap();
        assert!(Arc::ptr_eq(&a, &b), "the filtered view was rebuilt");
        assert!(!a.contains(PropertyId::Iso));

        // A further change to the set retires it, so the next read sees
        // the new answer rather than the memo.
        cache.set_group_enabled(PropertyGroup::Image, false);
        let c = cache.lookup(&path, 100).unwrap();
        assert!(!Arc::ptr_eq(&a, &c), "a stale filtered view survived");
        assert!(!c.contains(PropertyId::Width));
    }

    #[test]
    fn invalidate_removes_the_entry() {
        let cache = PropertyCache::new();
        let path = PathBuf::from("/tmp/shot.jpg");
        cache.insert(path.clone(), 100, fixture());
        assert!(cache.invalidate(&path));
        assert!(cache.lookup(&path, 100).is_none());
    }

    #[test]
    fn flush_round_trips_on_disk() {
        let dir = tempdir().unwrap();
        let cache_path = dir.path().join("properties.json");
        let cache = PropertyCache::open(&cache_path).unwrap();
        let shot = PathBuf::from("/tmp/shot.jpg");
        cache.insert(shot.clone(), 100, fixture());
        cache.flush().unwrap();

        let reloaded = PropertyCache::open(&cache_path).unwrap();
        let got = reloaded.lookup(&shot, 100).unwrap();
        assert_eq!(got.get(PropertyId::Width), Some(&PropertyValue::Int(4032)));
    }

    #[test]
    fn flush_is_a_no_op_until_something_changes() {
        // `DaemonState::persist` runs on a dozen unrelated events —
        // including once per file operation in a batch rename. Rewriting
        // a half-million-entry cache each time is the cost this guards.
        let dir = tempdir().unwrap();
        let cache_path = dir.path().join("properties.json");
        let cache = PropertyCache::open(&cache_path).unwrap();
        cache.insert(PathBuf::from("/tmp/shot.jpg"), 100, fixture());
        assert!(cache.is_dirty());
        cache.flush().unwrap();
        assert!(!cache.is_dirty());

        let first = std::fs::metadata(&cache_path).unwrap().len();
        // A second flush with no writes in between must not touch it.
        std::fs::write(&cache_path, b"sentinel").unwrap();
        cache.flush().unwrap();
        assert_eq!(std::fs::read(&cache_path).unwrap(), b"sentinel");
        assert!(first > 0);
    }

    #[test]
    fn empty_entries_stay_in_memory_and_off_the_disk() {
        // The negative cache is worth a lot within a session and nothing
        // across one — and there is an entry per file in the index.
        let dir = tempdir().unwrap();
        let cache_path = dir.path().join("properties.json");
        let cache = PropertyCache::open(&cache_path).unwrap();
        cache.insert(PathBuf::from("/tmp/notes.txt"), 1, PropertyMap::new());
        cache.insert(PathBuf::from("/tmp/shot.jpg"), 2, fixture());
        cache.flush().unwrap();

        let body = std::fs::read_to_string(&cache_path).unwrap();
        assert!(body.contains("shot.jpg"), "{body}");
        assert!(!body.contains("notes.txt"), "{body}");
        // In memory it is still there, which is what stops the next
        // keystroke re-reading the file.
        assert!(cache.lookup(Path::new("/tmp/notes.txt"), 1).is_some());
    }

    /// B-29: a cache file it cannot read (one holding `null` for a float, as
    /// the old infinite aperture left it, or one cut short) failed every
    /// start after. It is a cache: it starts empty instead.
    #[test]
    fn an_unreadable_cache_file_starts_empty() {
        let dir = tempdir().unwrap();
        let cache_path = dir.path().join("properties.json");
        std::fs::write(&cache_path, br#"{"version":1,"entries":{"x":"#).unwrap();
        let cache = PropertyCache::open(&cache_path).expect("opens");
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn schema_bump_discards_old_entries() {
        let dir = tempdir().unwrap();
        let cache_path = dir.path().join("properties.json");
        std::fs::write(&cache_path, br#"{"version":0,"entries":{}}"#).unwrap();
        let cache = PropertyCache::open(&cache_path).unwrap();
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn a_file_with_no_properties_caches_its_emptiness() {
        // The point of the negative cache: a folder of `.txt` files must
        // cost one `open` each per index generation, not one per query.
        let dir = tempdir().unwrap();
        let notes = dir.path().join("notes.txt");
        std::fs::write(&notes, b"nothing to extract").unwrap();
        let cache = PropertyCache::new();
        let got = cache.get(&notes, 7).unwrap().unwrap();
        assert!(got.is_empty());
        assert_eq!(cache.len(), 1, "the miss should have been recorded");
    }

    #[test]
    fn get_cached_never_extracts() {
        // What the statistics popover uses: a summary must not turn into
        // two hundred thousand header reads because someone clicked a
        // number.
        let dir = tempdir().unwrap();
        let shot = dir.path().join("shot.png");
        std::fs::write(&shot, b"\x89PNG\r\n\x1a\n").unwrap();
        let cache = PropertyCache::new();
        assert!(cache.get_cached(&shot, 1).is_none());
        assert_eq!(cache.len(), 0, "a cache-only read must not populate");
    }

    #[test]
    fn budget_default_differs_for_sqlite() {
        let cache = PropertyCache::new();
        assert_eq!(cache.budget(PropertyGroup::Image), DEFAULT_BUDGET);
        assert_eq!(cache.budget(PropertyGroup::Sqlite), DEFAULT_SQLITE_BUDGET);
        cache.set_budget(PropertyGroup::Image, Duration::from_millis(10));
        assert_eq!(
            cache.budget(PropertyGroup::Image),
            Duration::from_millis(10)
        );
    }

    #[test]
    fn setting_one_budget_keeps_sqlites_head_start() {
        // The settings panel has one number in it. Writing it into every
        // group verbatim would delete the only per-group budget SRC-N15
        // asks for, the first time a user opened Settings.
        let cache = PropertyCache::new();
        cache.set_budget_for_all(Duration::from_millis(400));
        assert_eq!(
            cache.budget(PropertyGroup::Image),
            Duration::from_millis(400)
        );
        assert_eq!(
            cache.budget(PropertyGroup::Sqlite),
            Duration::from_millis(800)
        );
    }
}
