//! Freally index core (Phase 4).
//!
//! Orchestrates three persistent stores behind one façade:
//!
//!   * **Tantivy** — full-text + faceted search; segment-committed.
//!   * **SQLite** `files.db` — canonical FileRecord store, WAL mode,
//!     authoritative across crash recovery.
//!   * **Custom name index** (`name.idx` + `name.suf`) — trigram +
//!     suffix array, mmap-backed.
//!
//! Public surface (per the Build Guide's Phase 4 prompt):
//!
//! ```ignore
//! let idx = Index::open(root)?;
//! idx.apply(&events)?;
//! idx.commit()?;
//! let hits = idx.candidates_for_substring("report")?;
//! ```
//!
//! The `JournalEvent` type comes from `freally-journal` and is the
//! same shape on every OS.

#![deny(rust_2018_idioms)]

pub mod annotations;
pub mod content_hash;
pub mod dirstats;
pub mod error;
pub mod location;
pub mod manifest;
pub mod monitors;
pub mod name_index;
pub mod phonetic;
pub mod pipeline;
pub mod schema;
pub mod snapshots;
pub mod store;
pub mod volume_map;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use freally_journal::JournalEvent;
use parking_lot::Mutex;
use tantivy::{
    Term,
    collector::TopDocs,
    doc,
    query::{BooleanQuery, Occur, Query, TermQuery},
    schema::IndexRecordOption,
    schema::Value,
};
use tracing::{debug, warn};

pub use annotations::{AnnotationError, AnnotationStore, Annotations};
pub use content_hash::{Algorithm, Checked, ContentHashCache, ContentHashes, Digest, Hashed};
pub use dirstats::{ATTR_DIRECTORY, DirCounts, DirStats};
pub use error::IndexError;
pub use location::{default_index_root, service_index_root};
pub use manifest::Manifest;
pub use monitors::{MonitorError, MonitorInfo, MonitorStore};
pub use pipeline::{DEFAULT_CAPACITY, EventQueue};
pub use snapshots::{
    Comparison, SnapshotError, SnapshotFile, SnapshotInfo, SnapshotPaths, SnapshotStore,
};
pub use store::FileRow;
pub use volume_map::VolumeMap;

/// A minimal [`FileRow`] for unit tests that only exercise the name.
///
/// Lives here rather than in either module's `mod tests` because both
/// `name_index` and `phonetic` need it, and a second copy is how the two
/// would drift into disagreeing about what a row looks like.
#[cfg(test)]
pub(crate) fn test_row(file_id: i64, name: &str) -> FileRow {
    FileRow {
        file_id,
        path: std::path::PathBuf::from(format!("/t/{name}")),
        name: name.to_string(),
        name_lower: name.to_lowercase(),
        ext: std::path::Path::new(name)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase()),
        size: 0,
        mtime_ns: 0,
        ctime_ns: 0,
        attrs: 0,
        volume: "t".into(),
    }
}

/// Tantivy writer heap. Bumped to 256 MiB so the bulk-bootstrap path
/// can ingest a full NTFS MFT walk (~1M files) without forcing
/// intermediate segment commits — those are the dominant cost in the
/// per-batch commit loop, and one final commit at end-of-bootstrap is
/// what gets the indexer near Everything-tier fps.
const TANTIVY_WRITER_HEAP_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct IndexStats {
    pub files: u64,
    pub manifest_generation: u64,
    pub applied_events: u64,
    pub trigram_buckets: usize,
}

pub struct Index {
    root: PathBuf,
    schema: tantivy::schema::Schema,
    fields: schema::Fields,
    tantivy: tantivy::Index,
    writer: Mutex<tantivy::IndexWriter>,
    reader: tantivy::IndexReader,
    store: store::Store,
    name_index: name_index::NameIndex,
    manifest: Mutex<Manifest>,
    /// Memoized directory shape, tagged with the `applied_events` count
    /// it was derived at. See [`Index::dir_stats`].
    dir_stats: Mutex<Option<(u64, Arc<dirstats::DirStats>)>>,
    /// SRC-M14. Mount-point table used to stamp each row's volume id.
    /// Empty until `freally-indexd` installs one, which resolves every
    /// path to `""` — the pre-M14 behaviour.
    volume_map: Mutex<Arc<VolumeMap>>,
    /// Build 8. What a person gave their files (tags, notes, collections):
    /// beside the index, never in `files.db`, which a rebuild refills.
    annotations: annotations::AnnotationStore,
    /// Build 9 (TASK-051). Searches' results kept to compare later, beside
    /// the index like the annotations.
    snapshots: snapshots::SnapshotStore,
    /// Build 9 (TASK-052). The searches the app keeps watching.
    monitors: monitors::MonitorStore,
}

impl Index {
    /// Open or create an index rooted at `root`. Creates the per-OS
    /// directory tree if needed.
    pub fn open(root: &Path) -> Result<Arc<Self>, IndexError> {
        std::fs::create_dir_all(root).map_err(|e| IndexError::io(root, e))?;
        let tantivy_dir = root.join("index.tantivy");
        std::fs::create_dir_all(&tantivy_dir).map_err(|e| IndexError::io(&tantivy_dir, e))?;
        let extracted_dir = root.join("extracted");
        std::fs::create_dir_all(&extracted_dir).map_err(|e| IndexError::io(&extracted_dir, e))?;

        let (schema, fields) = schema::build();
        let mmap_dir = tantivy::directory::MmapDirectory::open(&tantivy_dir)?;
        let tantivy = tantivy::Index::open_or_create(mmap_dir, schema.clone())?;
        let writer = tantivy.writer(TANTIVY_WRITER_HEAP_BYTES)?;
        let reader = tantivy
            .reader_builder()
            .reload_policy(tantivy::ReloadPolicy::OnCommitWithDelay)
            .try_into()?;

        let store = store::Store::open(&root.join("files.db"))?;
        let name_idx = name_index::NameIndex::open(root)?;

        let manifest = Manifest::load_or_default(root)?;
        let annotations = annotations::AnnotationStore::open(&root.join(annotations::FILE_NAME));
        let snapshots = snapshots::SnapshotStore::new(&root.join(snapshots::DIR_NAME));
        let monitors = monitors::MonitorStore::open(&root.join(monitors::FILE_NAME));

        let s = Arc::new(Self {
            root: root.to_path_buf(),
            schema,
            fields,
            tantivy,
            writer: Mutex::new(writer),
            reader,
            store,
            name_index: name_idx,
            manifest: Mutex::new(manifest),
            dir_stats: Mutex::new(None),
            volume_map: Mutex::new(Arc::new(VolumeMap::default())),
            annotations,
            snapshots,
            monitors,
        });

        s.recover_if_needed()?;
        Ok(s)
    }

    /// SRC-M14. Install the mount-point table used to stamp each row's
    /// volume id. `freally-indexd` calls this at boot and whenever the
    /// set of mounted volumes changes; rows written before a map is
    /// installed keep an empty volume until they are re-scanned.
    pub fn set_volume_map(&self, map: VolumeMap) {
        *self.volume_map.lock() = Arc::new(map);
    }

    /// Build 8. The tags, notes and collections a person gave their files.
    pub fn annotations(&self) -> &annotations::AnnotationStore {
        &self.annotations
    }

    /// Build 9 (TASK-051). The snapshots kept beside the index.
    pub fn snapshots(&self) -> &snapshots::SnapshotStore {
        &self.snapshots
    }

    /// Build 9 (TASK-052). The searches the app keeps watching.
    pub fn monitors(&self) -> &monitors::MonitorStore {
        &self.monitors
    }

    /// Build 9 (TASK-052): how many times the index has been committed, so
    /// what is worked out from it (a monitor's count) is worked out again
    /// only when it has changed.
    pub fn generation(&self) -> u64 {
        self.manifest.lock().tantivy_generation
    }

    /// Cheap clone of the current map, so a long ingest loop reads the
    /// lock once instead of per event.
    pub fn volume_map(&self) -> Arc<VolumeMap> {
        self.volume_map.lock().clone()
    }

    /// Convenience: open at the per-OS default index root.
    pub fn open_default() -> Result<Arc<Self>, IndexError> {
        let root = default_index_root()?;
        Self::open(&root)
    }

    /// Reconcile in-memory + on-disk state (TASK-034 corruption gate).
    /// SQLite is canonical: if the name index lost rows or tantivy is
    /// behind, we re-derive what's missing. The simplest correct loop
    /// is to walk the canonical store and re-upsert into the name
    /// index — this is also what makes the v0 file format
    /// forward-compatible.
    fn recover_if_needed(&self) -> Result<(), IndexError> {
        let want_rows = self.store.count()?;
        let have_rows = self.name_index.live_row_count() as u64;
        if want_rows == have_rows {
            return Ok(());
        }
        warn!(
            want_rows,
            have_rows, "name-index row count drift; replaying canonical store"
        );
        // Walk the canonical store and re-upsert. The name index
        // tombstones the old row and writes a fresh one — idempotent
        // by file_id.
        self.store.iter_all(|row| {
            if let Err(e) = self.name_index.upsert(&row) {
                warn!(?e, file_id = row.file_id, "name-index recovery upsert");
            }
        })?;
        Ok(())
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn schema(&self) -> &tantivy::schema::Schema {
        &self.schema
    }

    pub fn fields(&self) -> &schema::Fields {
        &self.fields
    }

    pub fn store(&self) -> &store::Store {
        &self.store
    }

    pub fn name_index(&self) -> &name_index::NameIndex {
        &self.name_index
    }

    /// Directory shape for the whole index (SRC-M08), memoized.
    ///
    /// Deriving it is a full scan of `files.db`, and the emptiness
    /// modifiers run at keystroke rate like every other query — so
    /// without this, typing `empty:roots` one character at a time would
    /// re-scan the store for every keystroke and hold the store mutex
    /// while doing it.
    ///
    /// The cache key is `applied_events`, which every path that mutates
    /// the canonical store advances — `apply()`, and
    /// `finalize_bootstrap()` for the bulk-scan path. That makes a stale
    /// answer possible only for events not yet applied, which is exactly
    /// the staleness the query itself already has, since it reads the
    /// same store.
    pub fn dir_stats(&self) -> Result<Arc<dirstats::DirStats>, IndexError> {
        let generation = self.manifest.lock().applied_events;
        if let Some((at, cached)) = self.dir_stats.lock().as_ref()
            && *at == generation
        {
            return Ok(Arc::clone(cached));
        }
        // Built outside the cache lock: the scan is slow, and a second
        // caller racing us should block on the store, not on this.
        let built = Arc::new(dirstats::DirStats::build(&self.store)?);
        *self.dir_stats.lock() = Some((generation, Arc::clone(&built)));
        Ok(built)
    }

    /// How many events this index has applied.
    ///
    /// A monotonic stamp for "the contents have not changed since", which
    /// is what [`Index::dir_stats`] memoizes on and what the query side's
    /// incremental narrowing needs: a cached survivor set is only safe to
    /// refine while no create, delete or rename has landed under it.
    pub fn mutation_generation(&self) -> u64 {
        self.manifest.lock().applied_events
    }

    pub fn stats(&self) -> Result<IndexStats, IndexError> {
        let m = self.manifest.lock().clone();
        Ok(IndexStats {
            files: self.store.count()?,
            manifest_generation: m.tantivy_generation,
            applied_events: m.applied_events,
            trigram_buckets: self.name_index.trigram_buckets(),
        })
    }

    /// Fast-path apply for the initial MFT/walkdir bootstrap. Only
    /// emits Tantivy `add_document` calls — no `delete_term` (no
    /// duplicates on a fresh scan), no SQLite write, no name_index
    /// write. Caller must finish with [`Index::finalize_bootstrap`]
    /// to rebuild the SQLite + name_index from Tantivy in one bulk
    /// pass. This is ~10× faster than `apply()` for `Create`-heavy
    /// workloads (initial scan of `C:\`).
    pub fn bootstrap_apply(&self, events: &[JournalEvent]) -> Result<(), IndexError> {
        if events.is_empty() {
            return Ok(());
        }
        let writer = self.writer.lock();
        // Read the map once for the whole batch — a full-volume bootstrap
        // runs this loop a million times.
        let volumes = self.volume_map();
        // A rescan comes through here too, onto an index that already holds
        // these files: each document's old copy is deleted first, or every
        // rescan multiplied every search hit (Gemini's review, B-2). A
        // first scan, onto an empty index, keeps the add-only fast path.
        let rescan = self.reader.searcher().num_docs() > 0;
        for ev in events {
            if let JournalEvent::Create {
                path,
                size,
                mtime_ns,
                ctime_ns,
                attrs,
            } = ev
            {
                let row = path_to_row(
                    path,
                    *size,
                    clamp_i64(*mtime_ns),
                    clamp_i64(*ctime_ns),
                    *attrs as u64,
                    &volumes,
                );
                let path_str = row.path.to_string_lossy().into_owned();
                if rescan {
                    writer.delete_term(Term::from_field_u64(
                        self.fields.file_id,
                        row.file_id as u64,
                    ));
                }
                writer.add_document(doc!(
                    self.fields.file_id => row.file_id as u64,
                    self.fields.name => row.name.clone(),
                    self.fields.name_lower => row.name_lower.clone(),
                    self.fields.path => path_str,
                    self.fields.ext => row.ext.clone().unwrap_or_default(),
                    self.fields.size => row.size,
                    self.fields.mtime_ns => row.mtime_ns,
                    self.fields.ctime_ns => row.ctime_ns,
                    self.fields.attrs => row.attrs,
                    self.fields.volume => row.volume.clone(),
                ))?;
            }
            // Bootstrap mode only handles Create; other variants are
            // routed through the regular `apply()` path post-bootstrap.
        }
        let mut m = self.manifest.lock();
        m.applied_events = m.applied_events.saturating_add(events.len() as u64);
        Ok(())
    }

    /// Commit the bootstrap pass: flush Tantivy once, then walk the
    /// committed index and bulk-rebuild SQLite + name_index from it.
    /// One SQLite transaction wraps the whole insert pass — that's
    /// where the speed comes from (per-row autocommit is what made
    /// the legacy path ~7K fps).
    ///
    /// Returns the number of documents rebuilt into the canonical
    /// stores.
    pub fn finalize_bootstrap(&self) -> Result<u64, IndexError> {
        // 1) Single Tantivy commit.
        {
            let mut writer = self.writer.lock();
            writer.commit()?;
        }
        if let Err(e) = self.reader.reload() {
            warn!(?e, "tantivy reader reload (non-fatal)");
        }

        // 2) Walk every committed doc and collect FileRows.
        let searcher = self.reader.searcher();
        let mut rebuilt: u64 = 0;
        let mut batch: Vec<FileRow> = Vec::with_capacity(8192);
        for segment_reader in searcher.segment_readers() {
            let store_reader = segment_reader
                .get_store_reader(0)
                .map_err(|e| IndexError::Tantivy(format!("get_store_reader: {e}")))?;
            let max_doc = segment_reader.max_doc();
            for doc_id in 0..max_doc {
                if segment_reader.is_deleted(doc_id) {
                    continue;
                }
                let doc: tantivy::TantivyDocument = store_reader
                    .get(doc_id)
                    .map_err(|e| IndexError::Tantivy(format!("store_reader.get: {e}")))?;
                if let Some(row) = doc_to_file_row(&doc, &self.fields) {
                    batch.push(row);
                    if batch.len() >= 8192 {
                        self.store.bulk_upsert(&batch)?;
                        for r in &batch {
                            self.name_index.upsert(r)?;
                        }
                        rebuilt += batch.len() as u64;
                        batch.clear();
                    }
                }
            }
        }
        if !batch.is_empty() {
            self.store.bulk_upsert(&batch)?;
            for r in &batch {
                self.name_index.upsert(r)?;
            }
            rebuilt += batch.len() as u64;
        }

        // 3) Flush name_index + SQLite checkpoint, persist manifest.
        self.name_index.flush()?;
        self.store.checkpoint()?;
        let mut m = self.manifest.lock();
        m.tantivy_generation = m.tantivy_generation.saturating_add(1);
        // This is where the bootstrap's rows actually land in the store,
        // so it has to move the derived-cache key too. `bootstrap_apply`
        // advances `applied_events` while writing *nothing* to
        // `files.db`; a `DirStats` built in that window would otherwise
        // be cached under the same generation as the finished store and
        // report every directory as empty forever.
        m.applied_events = m.applied_events.saturating_add(rebuilt);
        m.save(&self.root)?;
        Ok(rebuilt)
    }

    /// The id a path's row is kept under: what a walk notes of each entry it
    /// finds, for [`Index::forget_unseen_under`].
    pub fn file_id(path: &Path) -> i64 {
        derive_file_id(path)
    }

    /// A walk of `root` is over and found `seen` (each by [`Index::file_id`]):
    /// every row under `root` it did not find, and the disk no longer holds,
    /// is a file gone since the last walk, and is forgotten and committed.
    /// Rows under `spared` (what the walk could not read this time: still
    /// there, unseen), rows outside `root`, and a file the disk still holds
    /// (made while the walk ran, and added by the live watcher after the walk
    /// had passed its folder: found 2026-11-18) stay. Returns how many were
    /// forgotten.
    ///
    /// ⛔ After [`Index::finalize_bootstrap`], which rebuilds the store from
    /// every document, a gone file's old one too (found 2026-11-17 by the app
    /// leg: a rescan found new files and never forgot a deleted one).
    pub fn forget_unseen_under(
        &self,
        root: &Path,
        seen: &std::collections::HashSet<i64>,
        spared: &[PathBuf],
    ) -> Result<u64, IndexError> {
        // The candidates under the store's lock, the disk asked after it: a
        // `symlink_metadata` per row under the lock stalled every query and
        // commit for the length of the walk (Gemini's review, B-21).
        let mut candidates: Vec<PathBuf> = Vec::new();
        self.store.iter_path_attrs(|path, _| {
            let path = Path::new(path);
            if is_under(path, root)
                && !seen.contains(&derive_file_id(path))
                && !spared.iter().any(|s| is_under(path, s))
            {
                candidates.push(path.to_path_buf());
            }
        })?;
        let gone: Vec<JournalEvent> = candidates
            .into_iter()
            .filter(|path| {
                matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
            })
            .map(|path| JournalEvent::Delete { path })
            .collect();
        if gone.is_empty() {
            return Ok(0);
        }
        self.apply(&gone)?;
        self.commit()?;
        Ok(gone.len() as u64)
    }

    /// Build 13 (TASK-069): forget every row stamped with `volume`, a catalogue a person chose to
    /// forget; the files themselves, wherever they are, are not touched. Through the same deletes
    /// the journal makes, so the full-text index, the store and the names agree. Rows indexed
    /// before volumes were stamped carry none, and `""` forgets nothing. Returns how many rows
    /// were forgotten.
    pub fn forget_volume(&self, volume: &str) -> Result<u64, IndexError> {
        if volume.is_empty() {
            return Ok(0);
        }
        let gone: Vec<JournalEvent> = self
            .store
            .paths_on_volume(volume)?
            .into_iter()
            .map(|path| JournalEvent::Delete { path })
            .collect();
        if gone.is_empty() {
            return Ok(0);
        }
        self.apply(&gone)?;
        self.commit()?;
        Ok(gone.len() as u64)
    }

    /// Apply a batch of events. Tantivy mutations and SQLite mutations
    /// are issued sequentially; commit() durably flushes both.
    pub fn apply(&self, events: &[JournalEvent]) -> Result<(), IndexError> {
        if events.is_empty() {
            return Ok(());
        }
        let mut writer = self.writer.lock();
        for ev in events {
            match ev {
                JournalEvent::Create {
                    path,
                    size,
                    mtime_ns,
                    ctime_ns,
                    attrs,
                } => {
                    self.apply_create(&mut writer, path, *size, *mtime_ns, *ctime_ns, *attrs)?;
                }
                JournalEvent::Modify {
                    path,
                    size,
                    mtime_ns,
                    attrs,
                } => {
                    self.apply_modify(&mut writer, path, *size, *mtime_ns, *attrs)?;
                }
                JournalEvent::Delete { path } => {
                    self.apply_delete(&mut writer, path)?;
                }
                JournalEvent::Rename { old_path, new_path } => {
                    self.apply_rename(&mut writer, old_path, new_path)?;
                }
                JournalEvent::AttrChange { path, attrs } => {
                    self.apply_attrchange(&mut writer, path, *attrs)?;
                }
            }
        }
        let mut m = self.manifest.lock();
        m.applied_events = m.applied_events.saturating_add(events.len() as u64);
        Ok(())
    }

    fn apply_create(
        &self,
        writer: &mut tantivy::IndexWriter,
        path: &Path,
        size: u64,
        mtime_ns: i128,
        ctime_ns: i128,
        attrs: u32,
    ) -> Result<(), IndexError> {
        let row = path_to_row(
            path,
            size,
            clamp_i64(mtime_ns),
            clamp_i64(ctime_ns),
            attrs as u64,
            &self.volume_map(),
        );
        let path_str = row.path.to_string_lossy().into_owned();
        // Tantivy: delete-then-add to keep the index in sync if a Create
        // is replayed during recovery.
        writer.delete_term(Term::from_field_u64(
            self.fields.file_id,
            row.file_id as u64,
        ));
        writer.add_document(doc!(
            self.fields.file_id => row.file_id as u64,
            self.fields.name => row.name.clone(),
            self.fields.name_lower => row.name_lower.clone(),
            self.fields.path => path_str.clone(),
            self.fields.ext => row.ext.clone().unwrap_or_default(),
            self.fields.size => row.size,
            self.fields.mtime_ns => row.mtime_ns,
            self.fields.ctime_ns => row.ctime_ns,
            self.fields.attrs => row.attrs,
            self.fields.volume => row.volume.clone(),
        ))?;
        self.store.upsert(&row)?;
        self.name_index.upsert(&row)?;
        Ok(())
    }

    fn apply_modify(
        &self,
        writer: &mut tantivy::IndexWriter,
        path: &Path,
        size: u64,
        mtime_ns: i128,
        attrs: u32,
    ) -> Result<(), IndexError> {
        let file_id = derive_file_id(path);
        // Tantivy doesn't have an in-place update — delete-then-add.
        writer.delete_term(Term::from_field_u64(self.fields.file_id, file_id as u64));
        // Re-add with current SQLite-known fields, modulating the
        // mutated columns in.
        if let Some(prev) = self.store.get(file_id)? {
            let row = FileRow {
                size,
                mtime_ns: clamp_i64(mtime_ns),
                attrs: attrs as u64,
                ..prev
            };
            writer.add_document(doc!(
                self.fields.file_id => row.file_id as u64,
                self.fields.name => row.name.clone(),
                self.fields.name_lower => row.name_lower.clone(),
                self.fields.path => row.path.to_string_lossy().into_owned(),
                self.fields.ext => row.ext.clone().unwrap_or_default(),
                self.fields.size => row.size,
                self.fields.mtime_ns => row.mtime_ns,
                self.fields.ctime_ns => row.ctime_ns,
                self.fields.attrs => row.attrs,
                self.fields.volume => row.volume.clone(),
            ))?;
            self.store
                .update_modify(row.file_id, row.size, row.mtime_ns, row.attrs)?;
            // The name is unchanged, so the name index keeps its row and
            // its postings — but it caches these three columns to answer
            // `size:` / `date:` / `attrib:` without hydrating, and a
            // stale cache is a wrong answer.
            self.name_index
                .update_columns(row.file_id as u64, row.size, row.mtime_ns, row.attrs);
        } else {
            // Modify before Create — synthesize a Create. Only happens
            // when the index opened mid-stream.
            self.apply_create(writer, path, size, mtime_ns, 0, attrs)?;
        }
        Ok(())
    }

    fn apply_delete(
        &self,
        writer: &mut tantivy::IndexWriter,
        path: &Path,
    ) -> Result<(), IndexError> {
        let file_id = derive_file_id(path);
        writer.delete_term(Term::from_field_u64(self.fields.file_id, file_id as u64));
        self.store.delete(file_id)?;
        self.name_index.remove(file_id as u64)?;
        Ok(())
    }

    fn apply_rename(
        &self,
        writer: &mut tantivy::IndexWriter,
        old_path: &Path,
        new_path: &Path,
    ) -> Result<(), IndexError> {
        // Build 8: the file is the same file under its new name, whether or
        // not the index saw it created; what it was given goes with it. A
        // store that cannot be written is said, and the rename still lands.
        if let Err(e) = self.annotations.rename(old_path, new_path) {
            tracing::warn!(error = %e, "annotations: the rename was not carried");
        }
        let old_id = derive_file_id(old_path);
        let new_id = derive_file_id(new_path);
        let Some(prev) = self.store.get(old_id)? else {
            // Rename-without-prior-Create: the journal subscribers' own
            // contract degrades cross-batch rename pairs to Delete +
            // Create (see CHANGELOG.md "Phase 3 Linux journal" entry).
            // Mirror that here so the canonical store, Tantivy index,
            // and name index stay coherent — never write a Tantivy or
            // name-index row that has no `files.db` row of truth.
            self.apply_delete(writer, old_path)?;
            return self.apply_create(writer, new_path, 0, 0, 0, 0);
        };
        // A rename over a file the index holds (an atomic save) replaces it:
        // its row goes first, as a delete would take it. The UPDATE below hit
        // the UNIQUE constraint and aborted the whole batch (Gemini's review,
        // B-1).
        if new_id != old_id {
            self.apply_delete(writer, new_path)?;
        }
        writer.delete_term(Term::from_field_u64(self.fields.file_id, old_id as u64));
        let new_path_str = new_path.to_string_lossy().into_owned();
        let new_name = file_name_str(new_path);
        let new_lower = new_name.to_lowercase();
        let new_ext = file_ext_lower(new_path);
        self.store.update_rename(
            old_id,
            new_id,
            &new_path_str,
            &new_name,
            &new_lower,
            new_ext.as_deref(),
        )?;
        let new_row = FileRow {
            file_id: new_id,
            path: new_path.to_path_buf(),
            name: new_name,
            name_lower: new_lower,
            ext: new_ext,
            ..prev
        };
        // Mirror the change into Tantivy.
        writer.add_document(doc!(
            self.fields.file_id => new_row.file_id as u64,
            self.fields.name => new_row.name.clone(),
            self.fields.name_lower => new_row.name_lower.clone(),
            self.fields.path => new_row.path.to_string_lossy().into_owned(),
            self.fields.ext => new_row.ext.clone().unwrap_or_default(),
            self.fields.size => new_row.size,
            self.fields.mtime_ns => new_row.mtime_ns,
            self.fields.ctime_ns => new_row.ctime_ns,
            self.fields.attrs => new_row.attrs,
            self.fields.volume => new_row.volume.clone(),
        ))?;
        // Update the name index: remove old file_id, upsert under new.
        self.name_index.remove(old_id as u64)?;
        self.name_index.upsert(&new_row)?;
        Ok(())
    }

    fn apply_attrchange(
        &self,
        writer: &mut tantivy::IndexWriter,
        path: &Path,
        attrs: u32,
    ) -> Result<(), IndexError> {
        let file_id = derive_file_id(path);
        if let Some(prev) = self.store.get(file_id)? {
            writer.delete_term(Term::from_field_u64(self.fields.file_id, file_id as u64));
            let row = FileRow {
                attrs: attrs as u64,
                ..prev
            };
            writer.add_document(doc!(
                self.fields.file_id => row.file_id as u64,
                self.fields.name => row.name.clone(),
                self.fields.name_lower => row.name_lower.clone(),
                self.fields.path => row.path.to_string_lossy().into_owned(),
                self.fields.ext => row.ext.clone().unwrap_or_default(),
                self.fields.size => row.size,
                self.fields.mtime_ns => row.mtime_ns,
                self.fields.ctime_ns => row.ctime_ns,
                self.fields.attrs => row.attrs,
                self.fields.volume => row.volume.clone(),
            ))?;
            self.store.update_attrs(file_id, attrs as u64)?;
            self.name_index
                .update_columns(row.file_id as u64, row.size, row.mtime_ns, row.attrs);
        }
        Ok(())
    }

    /// Atomically commit Tantivy + flush the name index + checkpoint
    /// SQLite WAL + persist the manifest. Order matters for crash
    /// recovery: SQLite-checkpoint last so it's the *only* store that
    /// can be ahead of the manifest, never behind.
    pub fn commit(&self) -> Result<(), IndexError> {
        let mut writer = self.writer.lock();
        writer.commit()?;
        self.name_index.flush()?;
        self.store.checkpoint()?;
        let mut m = self.manifest.lock();
        m.tantivy_generation = m.tantivy_generation.saturating_add(1);
        m.save(&self.root)?;
        // Reload the reader so subsequent search() calls see the new
        // segment generation.
        if let Err(e) = self.reader.reload() {
            debug!(?e, "tantivy reader reload (non-fatal)");
        }
        Ok(())
    }

    /// Bookkeeping for a per-volume cursor — recorded into the manifest
    /// the next time `commit()` runs.
    pub fn record_cursor(&self, volume: &str, cursor: &str) {
        let mut m = self.manifest.lock();
        m.volume_cursors
            .insert(volume.to_string(), cursor.to_string());
    }

    /// Convenience search used by Phase 4's smoke test. Phase 5 layers
    /// the full DSL on top.
    pub fn search_name(&self, q: &str, limit: usize) -> Result<Vec<u64>, IndexError> {
        let searcher = self.reader.searcher();
        // Filename queries are membership-style — build a `BooleanQuery::Should`
        // over individual tokens rather than going through `QueryParser`, which
        // synthesises phrase queries for hyphenated input ("mid-stream" →
        // phrase "mid stream"). The schema indexes `name_lower` with the
        // `Basic` IndexRecordOption (no positions) for ingest perf, so any
        // phrase query throws `field 'name_lower' does not have positions
        // indexed`. Tokenising the query the same way as the field and
        // OR-ing the term queries gives us substring-style matches with
        // zero position-table lookups.
        let mut tokenizer = self.tantivy.tokenizer_for_field(self.fields.name_lower)?;
        let normalized = q.to_lowercase();
        let mut stream = tokenizer.token_stream(&normalized);
        let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        while let Some(token) = stream.next() {
            let term = Term::from_field_text(self.fields.name_lower, &token.text);
            clauses.push((
                Occur::Should,
                Box::new(TermQuery::new(term, IndexRecordOption::Basic)),
            ));
        }
        if clauses.is_empty() {
            return Ok(Vec::new());
        }
        let query = BooleanQuery::new(clauses);
        let top: Vec<(tantivy::Score, tantivy::DocAddress)> =
            searcher.search(&query, &TopDocs::with_limit(limit).order_by_score())?;
        let mut out = Vec::with_capacity(top.len());
        for (_, addr) in top {
            let doc: tantivy::TantivyDocument = searcher.doc(addr)?;
            if let Some(v) = doc.get_first(self.fields.file_id)
                && let Some(id) = v.as_u64()
            {
                out.push(id);
            }
        }
        Ok(out)
    }

    /// Look up a file_id directly (Tantivy term query — exercise the
    /// index path the smoke test relies on).
    pub fn search_by_file_id(&self, file_id: u64) -> Result<Option<u64>, IndexError> {
        let searcher = self.reader.searcher();
        let term = Term::from_field_u64(self.fields.file_id, file_id);
        let query = TermQuery::new(term, IndexRecordOption::Basic);
        let top: Vec<(tantivy::Score, tantivy::DocAddress)> =
            searcher.search(&query, &TopDocs::with_limit(1).order_by_score())?;
        let Some((_, addr)) = top.into_iter().next() else {
            return Ok(None);
        };
        let doc: tantivy::TantivyDocument = searcher.doc(addr)?;
        Ok(doc.get_first(self.fields.file_id).and_then(|v| v.as_u64()))
    }
}

fn file_name_str(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

fn file_ext_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
}

/// `path` is `root` or lies below it. On Windows without regard to case, as
/// its file systems name things: an exact comparison missed every row under
/// a root given in other letters (Gemini's review, B-21).
fn is_under(path: &Path, root: &Path) -> bool {
    #[cfg(windows)]
    {
        let mut below = path.components();
        root.components().all(|r| {
            below.next().is_some_and(|p| {
                p.as_os_str().to_string_lossy().to_lowercase()
                    == r.as_os_str().to_string_lossy().to_lowercase()
            })
        })
    }
    #[cfg(not(windows))]
    {
        path.starts_with(root)
    }
}

fn derive_file_id(path: &Path) -> i64 {
    // Stable 64-bit identifier derived from the first 8 bytes of
    // `blake3(OsStr::as_encoded_bytes())`. We hash the OS-string bytes
    // directly (not `to_string_lossy()`) so two paths that differ only
    // in invalid-UTF-8 byte sequences don't collapse to the same id —
    // rare in practice but possible on Linux ext4 / Btrfs where
    // filenames are arbitrary byte sequences.
    //
    // Truncating blake3's 256-bit output to 64 bits keeps the SQLite
    // INTEGER column tight, but the birthday bound is ~2^32 paths.
    // 5M files (the perf-target dataset) sit ~600× below that — Phase
    // 13 widens to a full 128-bit ULID once the perf pass runs.
    let bytes = path.as_os_str().as_encoded_bytes();
    let h = blake3::hash(bytes);
    let head: [u8; 8] = h.as_bytes()[..8]
        .try_into()
        .expect("blake3 output is 32 bytes");
    i64::from_le_bytes(head)
}

fn clamp_i64(v: i128) -> i64 {
    v.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64
}

/// Reconstruct a `FileRow` from a fully-stored Tantivy doc. Used by
/// `Index::finalize_bootstrap` to rebuild the SQLite + name_index
/// after the Tantivy-only fast scan. Returns `None` if any required
/// field is missing.
fn doc_to_file_row(doc: &tantivy::TantivyDocument, fields: &schema::Fields) -> Option<FileRow> {
    use tantivy::schema::Value;
    let file_id = doc.get_first(fields.file_id)?.as_u64()? as i64;
    let name = doc.get_first(fields.name)?.as_str()?.to_string();
    let name_lower = doc.get_first(fields.name_lower)?.as_str()?.to_string();
    let path = doc.get_first(fields.path)?.as_str()?.to_string();
    let ext_str = doc.get_first(fields.ext).and_then(|v| v.as_str());
    let ext = ext_str.filter(|s| !s.is_empty()).map(|s| s.to_string());
    let size = doc.get_first(fields.size)?.as_u64()?;
    let mtime_ns = doc.get_first(fields.mtime_ns)?.as_i64()?;
    let ctime_ns = doc.get_first(fields.ctime_ns)?.as_i64()?;
    let attrs = doc.get_first(fields.attrs)?.as_u64()?;
    let volume = doc
        .get_first(fields.volume)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Some(FileRow {
        file_id,
        path: PathBuf::from(path),
        name,
        name_lower,
        ext,
        size,
        mtime_ns,
        ctime_ns,
        attrs,
        volume,
    })
}

fn path_to_row(
    path: &Path,
    size: u64,
    mtime_ns: i64,
    ctime_ns: i64,
    attrs: u64,
    volumes: &VolumeMap,
) -> FileRow {
    let name = file_name_str(path);
    let lower = name.to_lowercase();
    let ext = file_ext_lower(path);
    FileRow {
        file_id: derive_file_id(path),
        path: path.to_path_buf(),
        name,
        name_lower: lower,
        ext,
        size,
        mtime_ns,
        ctime_ns,
        attrs,
        volume: volumes.resolve(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn open_creates_directory_layout() {
        let dir = tempdir().unwrap();
        let _idx = Index::open(dir.path()).unwrap();
        assert!(dir.path().join("index.tantivy").exists());
        assert!(dir.path().join("files.db").exists());
        assert!(dir.path().join("extracted").exists());
    }

    #[test]
    fn apply_create_then_query_round_trips() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let p = PathBuf::from("/tmp/freally-fixture/Report-Final.txt");
        idx.apply(&[JournalEvent::Create {
            path: p.clone(),
            size: 1024,
            mtime_ns: 1_700_000_000_000_000_000,
            ctime_ns: 1_700_000_000_000_000_000,
            attrs: 0,
        }])
        .unwrap();
        idx.commit().unwrap();

        let want = derive_file_id(&p) as u64;
        let hits = idx.search_name("report", 10).unwrap();
        assert!(hits.contains(&want), "expected {want} in hits {hits:?}");

        let cands = idx.name_index().candidates("report");
        assert!(cands.contains(&want), "trigram candidates miss {want}");
    }

    /// ⛔ A rescan's walk forgets only what the disk no longer holds (found 2026-11-18 reviewing
    /// TASK-031C: the live watcher runs beside a rescan, so a file made in a folder the walk had
    /// already passed was added by the watcher, never seen by the walk, and forgotten at its end).
    #[test]
    fn a_walk_forgets_only_what_is_gone_from_the_disk() {
        let dir = tempdir().unwrap();
        let idx = Index::open(&dir.path().join("index")).unwrap();
        let root = dir.path().join("files");
        std::fs::create_dir_all(&root).unwrap();
        let seen_by_the_walk = root.join("seen.txt");
        let made_during_the_walk = root.join("made-during-the-walk.txt");
        let gone = root.join("gone.txt");
        std::fs::write(&seen_by_the_walk, b"a").unwrap();
        std::fs::write(&made_during_the_walk, b"b").unwrap();
        let create = |path: &Path| JournalEvent::Create {
            path: path.to_path_buf(),
            size: 1,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
        };
        idx.apply(&[
            create(&seen_by_the_walk),
            create(&made_during_the_walk),
            create(&gone),
        ])
        .unwrap();
        idx.commit().unwrap();

        let seen: std::collections::HashSet<i64> = [Index::file_id(&seen_by_the_walk)].into();
        assert_eq!(
            idx.forget_unseen_under(&root, &seen, &[]).unwrap(),
            1,
            "only the file gone from the disk"
        );
        assert_eq!(idx.store().count().unwrap(), 2);
    }

    /// B-21 (Gemini, 2026-12-01): on Windows a path is the same whatever its
    /// case, but rows were matched under the root with an exact comparison,
    /// so a rescan given `...\files` in other letters forgot nothing.
    #[cfg(windows)]
    #[test]
    fn a_rescan_forgets_under_its_root_whatever_the_roots_case() {
        let dir = tempdir().unwrap();
        let idx = Index::open(&dir.path().join("index")).unwrap();
        let root = dir.path().join("Files");
        std::fs::create_dir_all(&root).unwrap();
        let gone = root.join("gone.txt");
        idx.apply(&[JournalEvent::Create {
            path: gone.clone(),
            size: 1,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
        }])
        .unwrap();
        idx.commit().unwrap();

        let shouted = PathBuf::from(root.to_string_lossy().to_uppercase());
        assert_eq!(
            idx.forget_unseen_under(&shouted, &Default::default(), &[])
                .unwrap(),
            1,
            "the file gone from the disk, under the same folder in other letters"
        );
    }

    /// Build 13 (TASK-069): a catalogue forgotten takes its own rows out of the index, and only
    /// its own: another drive's, mounted at a neighbouring path, stay; its totals say what it held.
    #[test]
    fn forgetting_a_volume_takes_only_its_rows() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let a = dir.path().join("drive-a");
        let b = dir.path().join("drive-b");
        idx.set_volume_map(VolumeMap::new([
            (a.clone(), "vol-a".to_string()),
            (b.clone(), "vol-b".to_string()),
        ]));
        let create = |path: PathBuf, size: u64| JournalEvent::Create {
            path,
            size,
            mtime_ns: 1,
            ctime_ns: 0,
            attrs: 0,
        };
        idx.apply(&[
            create(a.join("one.txt"), 10),
            create(a.join("two.txt"), 20),
            create(b.join("three.txt"), 5),
        ])
        .unwrap();
        idx.commit().unwrap();

        assert_eq!(idx.store().volume_totals("vol-a").unwrap(), (2, 30));
        assert_eq!(idx.forget_volume("vol-a").unwrap(), 2);
        assert_eq!(idx.store().volume_totals("vol-a").unwrap(), (0, 0));
        assert_eq!(idx.store().volume_totals("vol-b").unwrap(), (1, 5));
        assert_eq!(idx.store().count().unwrap(), 1);
        assert_eq!(
            idx.forget_volume("").unwrap(),
            0,
            "rows with no volume are never forgotten so"
        );
    }

    #[test]
    fn delete_removes_from_all_three_stores() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let p = PathBuf::from("/tmp/will-go-away.bin");
        idx.apply(&[JournalEvent::Create {
            path: p.clone(),
            size: 8,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
        }])
        .unwrap();
        idx.commit().unwrap();
        assert_eq!(idx.store().count().unwrap(), 1);

        idx.apply(&[JournalEvent::Delete { path: p.clone() }])
            .unwrap();
        idx.commit().unwrap();
        assert_eq!(idx.store().count().unwrap(), 0);
        let want = derive_file_id(&p) as u64;
        assert!(!idx.name_index().candidates("will").contains(&want));
    }

    #[test]
    fn rename_rewrites_both_indexes() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let old_p = PathBuf::from("/tmp/draft-alpha.md");
        let new_p = PathBuf::from("/tmp/draft-beta.md");
        idx.apply(&[JournalEvent::Create {
            path: old_p.clone(),
            size: 4,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
        }])
        .unwrap();
        idx.apply(&[JournalEvent::Rename {
            old_path: old_p.clone(),
            new_path: new_p.clone(),
        }])
        .unwrap();
        idx.commit().unwrap();
        let new_id = derive_file_id(&new_p) as u64;
        assert!(idx.name_index().candidates("beta").contains(&new_id));
        let old_id = derive_file_id(&old_p) as u64;
        assert!(!idx.name_index().candidates("alpha").contains(&old_id));
    }

    /// B-2 (Gemini, 2026-12-01): a rescan reuses the bootstrap path, which
    /// added every document again without deleting the old one, so each
    /// rescan multiplied every search hit.
    #[test]
    fn a_rescan_through_the_bootstrap_path_adds_no_duplicates() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let event = JournalEvent::Create {
            path: PathBuf::from("/tmp/rescanned.txt"),
            size: 3,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
        };
        for _ in 0..2 {
            idx.bootstrap_apply(std::slice::from_ref(&event)).unwrap();
            idx.finalize_bootstrap().unwrap();
        }
        assert_eq!(idx.reader.searcher().num_docs(), 1);
    }

    /// B-1 (Gemini, 2026-12-01): an atomic save renames a temporary file over
    /// one the index already holds. The rename's UPDATE hit the path's UNIQUE
    /// constraint, and the error aborted the whole batch of events.
    #[test]
    fn a_rename_over_an_indexed_file_replaces_it() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let doc = PathBuf::from("/tmp/saved-doc.md");
        let tmp = PathBuf::from("/tmp/saved-doc.md.tmp");
        for (path, size) in [(&doc, 1), (&tmp, 7)] {
            idx.apply(&[JournalEvent::Create {
                path: path.clone(),
                size,
                mtime_ns: 0,
                ctime_ns: 0,
                attrs: 0,
            }])
            .unwrap();
        }
        idx.apply(&[JournalEvent::Rename {
            old_path: tmp.clone(),
            new_path: doc.clone(),
        }])
        .expect("the rename lands");
        idx.commit().unwrap();
        let row = idx
            .store
            .get(derive_file_id(&doc))
            .unwrap()
            .expect("indexed");
        assert_eq!(row.size, 7, "the saved file replaced the old one");
        assert!(idx.store.get(derive_file_id(&tmp)).unwrap().is_none());
    }

    /// Build 8 (TASK-044): a rename the journal reports carries the file's
    /// tags, note and places in collections to its new path, whether or not
    /// the index saw the file created first (it then takes a delete and a
    /// create, and the file is still the same file).
    #[test]
    fn a_rename_carries_what_the_file_was_given() {
        let dir = tempdir().unwrap();
        let idx = Index::open(dir.path()).unwrap();
        let old_p = PathBuf::from("/tmp/tagged-alpha.md");
        let new_p = PathBuf::from("/tmp/tagged-beta.md");
        let unseen_old = PathBuf::from("/tmp/never-created.md");
        let unseen_new = PathBuf::from("/tmp/now-seen.md");
        idx.apply(&[JournalEvent::Create {
            path: old_p.clone(),
            size: 4,
            mtime_ns: 0,
            ctime_ns: 0,
            attrs: 0,
        }])
        .unwrap();
        let path = |p: &PathBuf| p.to_string_lossy().into_owned();
        let notes = idx.annotations();
        notes
            .edit_tags(&[path(&old_p), path(&unseen_old)], &["work".into()], &[])
            .unwrap();
        notes.set_note(&path(&old_p), "first draft").unwrap();
        notes.collection_add("Drafts", &[path(&old_p)]).unwrap();
        idx.apply(&[
            JournalEvent::Rename {
                old_path: old_p.clone(),
                new_path: new_p.clone(),
            },
            JournalEvent::Rename {
                old_path: unseen_old.clone(),
                new_path: unseen_new.clone(),
            },
        ])
        .unwrap();
        idx.commit().unwrap();
        let a = idx.annotations().snapshot();
        assert!(a.has_tag(&path(&new_p), "work"));
        assert_eq!(a.note(&path(&new_p)), "first draft");
        assert!(a.in_collection(&path(&new_p), "Drafts"));
        assert!(a.tags(&path(&old_p)).is_empty());
        assert!(a.has_tag(&path(&unseen_new), "work"));
    }

    /// ⛔ What a person typed is beside the index, never in `files.db`:
    /// reopening the index (a restart, a rebuild's rescan) keeps it.
    #[test]
    fn what_a_file_was_given_survives_reopening_the_index() {
        let dir = tempdir().unwrap();
        {
            let idx = Index::open(dir.path()).unwrap();
            idx.annotations()
                .edit_tags(&["/tmp/kept.md".into()], &["keep".into()], &[])
                .unwrap();
        }
        assert!(dir.path().join(annotations::FILE_NAME).exists());
        let idx = Index::open(dir.path()).unwrap();
        assert!(idx.annotations().snapshot().has_tag("/tmp/kept.md", "keep"));
    }

    #[test]
    fn reopen_after_drop_recovers_name_index_from_sqlite() {
        let dir = tempdir().unwrap();
        let p = PathBuf::from("/tmp/recovery-canary.dat");
        {
            let idx = Index::open(dir.path()).unwrap();
            idx.apply(&[JournalEvent::Create {
                path: p.clone(),
                size: 1,
                mtime_ns: 0,
                ctime_ns: 0,
                attrs: 0,
            }])
            .unwrap();
            idx.commit().unwrap();
            // Drop without explicit shutdown — simulates kill -9.
            drop(idx);
        }
        // Tamper: blow away the on-disk name index files. Open() must
        // re-derive from SQLite.
        let _ = std::fs::remove_file(dir.path().join("name.idx"));
        let _ = std::fs::remove_file(dir.path().join("name.suf"));

        let idx2 = Index::open(dir.path()).unwrap();
        let want = derive_file_id(&p) as u64;
        assert!(idx2.name_index().candidates("canary").contains(&want));
    }

    #[test]
    fn back_pressure_surfaces_queue_full() {
        let q = EventQueue::new(2);
        for i in 0..2 {
            q.try_push(JournalEvent::Delete {
                path: PathBuf::from(format!("/tmp/x{i}")),
            })
            .unwrap();
        }
        let err = q
            .try_push(JournalEvent::Delete {
                path: PathBuf::from("/tmp/overflow"),
            })
            .unwrap_err();
        assert!(matches!(err, IndexError::QueueFull { .. }));
    }
}
