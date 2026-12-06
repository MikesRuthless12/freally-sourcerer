//! Filesystem scanner used by `folders.add` / `folders.rescan_all` /
//! `index.rebuild`. Feeds `JournalEvent::Create`s into the existing
//! `Index::apply` + `commit` pipeline.
//!
//! Two paths:
//!   1. **MFT fast path (Windows)** — when the requested root is on an
//!      NTFS volume and we can open the volume handle, use the existing
//!      `freally_journal_win::JournalSubscriber::bootstrap()` (which
//!      drives `FSCTL_ENUM_USN_DATA` over the entire MFT). This is the
//!      same mechanism Everything uses; it walks ~1M files in seconds.
//!      Events are filtered by path-prefix so picking a sub-folder still
//!      works. Only for a folder of 50,000 entries or more: it reads the
//!      whole volume first, which a small folder never waits for.
//!   2. **`walkdir` fallback** — used for a smaller folder, on non-Windows, on non-NTFS
//!      volumes, when the user lacks the privileges needed to open
//!      `\\.\C:` (FILE_FLAG_BACKUP_SEMANTICS — usually admin), or when
//!      the MFT path errors out.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, UNIX_EPOCH};

use freally_index::Index;
use freally_journal::JournalEvent;
use tracing::{info, warn};
use walkdir::WalkDir;

use crate::permissions::PermissionLedger;

/// SRC-M21 — shared handle to the skipped-path ledger.
///
/// `Option` at every call site because the scanner is also driven from
/// smoke tests and the MFT path, neither of which has a `DaemonState`
/// to hang a ledger on.
pub type Ledger = Arc<std::sync::Mutex<PermissionLedger>>;

/// Batch size — how many `JournalEvent`s to accumulate before
/// flushing into Tantivy's writer. Bumped vs. the legacy
/// per-commit batch so the bootstrap path spends more time in
/// `add_document` and less time in syscalls.
const BATCH_SIZE: usize = 8192;

/// Progress-log cadence: emit a `scan progress` line every N events
/// applied to Tantivy. No commit happens here — the Tantivy writer
/// holds everything in its in-memory heap until `finalize_bootstrap`.
const PROGRESS_EVERY: u64 = 50_000;

/// Walk `root`, indexing every file via the fast bootstrap path
/// (Tantivy-only ingest + one bulk SQLite/name_index rebuild at the
/// end). Returns the number of files indexed.
///
/// Skips directories that fail to read (permission denied, locked,
/// missing) with a warn log rather than aborting the whole scan.
pub fn scan_folder(
    idx: Arc<Index>,
    root: PathBuf,
    ledger: Option<Ledger>,
) -> Result<u64, anyhow::Error> {
    let started = Instant::now();
    info!(root = %root.display(), "scan start");

    // SRC-M21 — a rescan re-walks the tree, so last pass's findings for
    // this root are stale before the first entry is read. Dropping them
    // up front is what makes a fixed permission stop being reported.
    if let Some(l) = &ledger {
        l.lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear_under(&root);
    }
    let volume = root.to_string_lossy().to_string();

    let mut total: u64 = 0;
    let mut batch: Vec<JournalEvent> = Vec::with_capacity(BATCH_SIZE);
    let mut since_progress: u64 = 0;
    // What this walk found, and what it could not read (still there, only unseen): the rest
    // of the rows under `root` are files gone since the last walk (`forget_gone`).
    let mut seen: HashSet<i64> = HashSet::new();
    let mut spared: Vec<PathBuf> = Vec::new();
    let mut unreadable: Vec<PathBuf> = Vec::new();

    for entry in WalkDir::new(&root)
        .follow_links(false)
        .same_file_system(false)
        .into_iter()
        .filter_map(|res| match res {
            Ok(e) => Some(e),
            Err(e) => {
                // SRC-M21 — this used to be the whole story: a warn line
                // in a log nobody opens, and a result list that looks
                // identical whether a subtree was empty or unreadable.
                warn!(error = %e, "walk entry skipped");
                if let Some(p) = e.path() {
                    unreadable.push(p.to_path_buf());
                }
                if let (Some(l), Some(p), Some(io)) = (&ledger, e.path(), e.io_error()) {
                    l.lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .record(p, io, &volume);
                }
                None
            }
        })
    {
        // Index both files and directories so "Everything" mode (voidtools
        // parity) can list folders too. Skip symlinks/junctions to avoid
        // walking outside the requested root.
        let ft = entry.file_type();
        if !(ft.is_file() || ft.is_dir()) {
            continue;
        }
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(e) => {
                warn!(path = %entry.path().display(), error = %e, "metadata read failed; skipping");
                spared.push(entry.path().to_owned());
                continue;
            }
        };
        let mtime_ns = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as i128)
            .unwrap_or(0);
        let ctime_ns = metadata
            .created()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as i128)
            .unwrap_or(mtime_ns);
        // On Windows, the file's own attributes, as the MFT scan and the
        // journal record them: the walk kept only the folder bit, so
        // `attrib:` missed every file it scanned, and a cloud-only OneDrive
        // file looked readable here, so `dupe:content` downloaded it
        // (Gemini's review, B-11).
        #[cfg(windows)]
        let attrs: u32 = {
            use std::os::windows::fs::MetadataExt;
            metadata.file_attributes()
        };
        // Elsewhere, directories via the `attrs` bit so downstream UI / lens
        // code can distinguish them. Bit 0x10 matches Win32's
        // FILE_ATTRIBUTE_DIRECTORY for cross-platform consistency.
        #[cfg(not(windows))]
        let attrs: u32 = if ft.is_dir() { 0x10 } else { 0 };
        seen.insert(Index::file_id(entry.path()));
        batch.push(JournalEvent::Create {
            path: entry.path().to_owned(),
            size: if ft.is_dir() { 0 } else { metadata.len() },
            mtime_ns,
            ctime_ns,
            attrs,
        });
        if batch.len() >= BATCH_SIZE {
            if let Err(e) = idx.bootstrap_apply(&batch) {
                warn!(error = %e, "index bootstrap_apply failed for batch; aborting scan");
                return Err(anyhow::anyhow!("index.bootstrap_apply: {e}"));
            }
            total += batch.len() as u64;
            since_progress += batch.len() as u64;
            batch.clear();
            if since_progress >= PROGRESS_EVERY {
                info!(total, "scan progress");
                since_progress = 0;
            }
        }
    }
    if !batch.is_empty() {
        if let Err(e) = idx.bootstrap_apply(&batch) {
            warn!(error = %e, "index bootstrap_apply failed for tail batch");
            return Err(anyhow::anyhow!("index.bootstrap_apply: {e}"));
        }
        total += batch.len() as u64;
    }
    let walk_elapsed = started.elapsed();
    info!(
        root = %root.display(),
        total,
        walk_ms = walk_elapsed.as_millis() as u64,
        "scan: walk done; finalizing"
    );

    // Single big commit + bulk SQLite/name_index rebuild from Tantivy.
    let finalize_start = Instant::now();
    let rebuilt = match idx.finalize_bootstrap() {
        Ok(n) => n,
        Err(e) => {
            warn!(error = %e, "finalize_bootstrap failed");
            return Err(anyhow::anyhow!("index.finalize_bootstrap: {e}"));
        }
    };
    spared.append(&mut unreadable);
    forget_gone(&idx, &root, &seen, &spared);
    let finalize_elapsed = finalize_start.elapsed();
    let total_elapsed = started.elapsed();
    info!(
        root = %root.display(),
        total,
        rebuilt,
        walk_ms = walk_elapsed.as_millis() as u64,
        finalize_ms = finalize_elapsed.as_millis() as u64,
        total_ms = total_elapsed.as_millis() as u64,
        "scan complete"
    );
    Ok(total)
}

/// Every row under `root` the walk did not find, forgotten: the files gone since the last walk
/// (TASK-031C, found 2026-11-17: a rescan never forgot a deleted file). A failure is only
/// logged: the walk's own rows landed, and the next walk tries again.
fn forget_gone(idx: &Index, root: &Path, seen: &HashSet<i64>, spared: &[PathBuf]) {
    match idx.forget_unseen_under(root, seen, spared) {
        Ok(0) => {}
        Ok(n) => info!(root = %root.display(), forgotten = n, "scan: forgot what is gone"),
        Err(e) => warn!(root = %root.display(), error = %e, "scan: forgetting what is gone failed"),
    }
}

/// A folder with fewer entries than this is walked, never read from the MFT: the MFT path
/// enumerates the whole volume before any of the folder's files land, which on a large disk
/// takes far longer than walking a small folder (found 2026-12-05: a few files waited 31.5 s
/// on GitHub's runner). Walking this many entries takes about a second.
#[cfg(windows)]
const MFT_FROM_ENTRIES: usize = 50_000;

/// Spawn the scan on a blocking thread so the RPC handler returns
/// immediately and the indexd worker pool isn't held by a multi-minute
/// directory walk. Tries the MFT fast path on Windows for a folder of
/// `MFT_FROM_ENTRIES` or more; falls back to `walkdir` if that errors.
pub fn spawn_scan(idx: Arc<Index>, root: &Path, ledger: Option<Ledger>) {
    let root = root.to_path_buf();
    // Review of Build 13: a share whose walk outlasts its schedule (every 30 minutes), or a
    // Rescan Now pressed twice, must never run two walks of one folder at once.
    let Some(claim) = ScanClaim::of(&root) else {
        info!(root = %root.display(), "scan: already under way; not started again");
        return;
    };
    tokio::task::spawn_blocking(move || {
        let _claim = claim;
        // A network folder is walked: it has no volume journal here, and counting it first
        // would read the share twice (Build 13, TASK-072).
        #[cfg(windows)]
        if !crate::network_paths::is_network_path(&root.to_string_lossy())
            && !mft::fewer_entries_than(&root, MFT_FROM_ENTRIES)
        {
            match mft::try_mft_scan(idx.clone(), &root) {
                Ok(n) => {
                    info!(root = %root.display(), files = n, "MFT scan ok");
                    return;
                }
                Err(e) => {
                    warn!(
                        root = %root.display(),
                        error = %e,
                        "MFT scan unavailable; falling back to walkdir"
                    );
                }
            }
        }
        if let Err(e) = scan_folder(idx, root.clone(), ledger) {
            warn!(root = %root.display(), error = %e, "scan failed");
        }
    });
}

/// The folders being scanned now: one walk a folder at a time. Released when dropped.
pub(crate) struct ScanClaim(PathBuf);

fn scanning() -> &'static std::sync::Mutex<HashSet<PathBuf>> {
    static SCANNING: std::sync::OnceLock<std::sync::Mutex<HashSet<PathBuf>>> =
        std::sync::OnceLock::new();
    SCANNING.get_or_init(Default::default)
}

impl ScanClaim {
    /// The folder claimed for one scan, or `None` while another scan of it runs.
    pub(crate) fn of(root: &Path) -> Option<Self> {
        let mut now = scanning().lock().unwrap_or_else(|e| e.into_inner());
        now.insert(root.to_path_buf())
            .then(|| Self(root.to_path_buf()))
    }
}

impl Drop for ScanClaim {
    fn drop(&mut self) {
        scanning()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.0);
    }
}

#[cfg(test)]
mod claim_tests {
    use super::*;

    /// Review of Build 13: one walk of a folder at a time; the next may start once it ends.
    #[test]
    fn a_folder_is_scanned_once_at_a_time() {
        let root = std::env::temp_dir().join("freally-claim-test-one-at-a-time");
        let first = ScanClaim::of(&root).expect("free");
        assert!(
            ScanClaim::of(&root).is_none(),
            "a second scan of it while the first runs"
        );
        assert!(
            ScanClaim::of(&root.join("other")).is_some(),
            "another folder is free"
        );
        drop(first);
        assert!(ScanClaim::of(&root).is_some(), "free again once it ended");
    }
}

#[cfg(windows)]
mod mft {
    use super::*;
    use futures::StreamExt;
    use futures::executor::block_on;

    /// Try the FSCTL_ENUM_USN_DATA fast path. Returns `Err` if the
    /// requested root isn't a Windows drive letter, the volume can't be
    /// opened, or any other MFT-specific failure — caller falls back to
    /// `walkdir`.
    pub fn try_mft_scan(idx: Arc<Index>, root: &Path) -> Result<u64, anyhow::Error> {
        let volume_root = volume_root_of(root)
            .ok_or_else(|| anyhow::anyhow!("path is not on a drive-letter volume"))?;
        info!(
            volume = %volume_root.display(),
            root = %root.display(),
            "MFT scan: opening journal"
        );
        let subscriber = freally_journal_win::open(&volume_root)
            .map_err(|e| anyhow::anyhow!("open journal: {e}"))?;
        let stream = subscriber.bootstrap();
        let mut stream = Box::pin(stream);

        let prefix_with_sep = mft_prefix(root);
        let prefix = prefix_with_sep.trim_end_matches('\\').to_string();

        let started = Instant::now();
        let mut total: u64 = 0;
        let mut seen: u64 = 0;
        let mut batch: Vec<JournalEvent> = Vec::with_capacity(BATCH_SIZE);
        let mut since_progress: u64 = 0;

        while let Some(event) = block_on(stream.next()) {
            seen += 1;
            let keep = match &event {
                JournalEvent::Create { path, .. } => {
                    let p = path.to_string_lossy().to_lowercase();
                    // Either an exact match for the root itself (rare —
                    // bootstrap skips dirs) or a descendant under it.
                    p == prefix || p.starts_with(&prefix_with_sep)
                }
                _ => false,
            };
            if !keep {
                continue;
            }
            batch.push(event);
            if batch.len() >= BATCH_SIZE {
                idx.bootstrap_apply(&batch)?;
                total += batch.len() as u64;
                since_progress += batch.len() as u64;
                batch.clear();
                if since_progress >= PROGRESS_EVERY {
                    info!(total, seen, "MFT scan progress");
                    since_progress = 0;
                }
            }
        }
        if !batch.is_empty() {
            idx.bootstrap_apply(&batch)?;
            total += batch.len() as u64;
        }
        // Nothing under a folder that holds something: the journal names it
        // some other way (a junction, a mounted folder). The walk finds it
        // instead of a scan that "succeeded" with nothing.
        if total == 0 && std::fs::read_dir(root).is_ok_and(|mut d| d.next().is_some()) {
            return Err(anyhow::anyhow!(
                "the journal named nothing under {}",
                root.display()
            ));
        }
        let walk_elapsed = started.elapsed();
        info!(
            volume = %volume_root.display(),
            total,
            seen,
            walk_ms = walk_elapsed.as_millis() as u64,
            "MFT scan: walk done; finalizing"
        );

        let finalize_start = Instant::now();
        // ⚠ No `forget_gone` here: this walk yields no folders, so it would forget every folder
        // a plain walk found; and the volume this walk reads is one whose journal it follows,
        // which tells the index of every deletion as it happens.
        let rebuilt = idx.finalize_bootstrap()?;
        let finalize_elapsed = finalize_start.elapsed();
        let total_elapsed = started.elapsed();
        info!(
            volume = %volume_root.display(),
            total,
            rebuilt,
            seen,
            walk_ms = walk_elapsed.as_millis() as u64,
            finalize_ms = finalize_elapsed.as_millis() as u64,
            total_ms = total_elapsed.as_millis() as u64,
            "MFT scan complete"
        );
        Ok(total)
    }

    /// The folder as the journal names its files, lowercased (NTFS is
    /// case-preserving but case-insensitive at the API level), with a
    /// trailing separator: what a descendant's path starts with.
    ///
    /// The journal names files by their long, backslashed path, so the folder
    /// is first made the same: canonical (no `..`, its 8.3 short names made
    /// long, forward slashes made back), without the `\\?\` verbatim prefix
    /// (found 2026-12-05: any other spelling of the folder matched nothing).
    fn mft_prefix(root: &Path) -> String {
        let long = long_form(root);
        let prefix = long.to_string_lossy().to_lowercase();
        if prefix.ends_with('\\') {
            prefix
        } else {
            format!("{prefix}\\")
        }
    }

    /// `root` canonical, as a plain drive path; as given, its slashes turned,
    /// when it can't be read.
    fn long_form(root: &Path) -> PathBuf {
        match std::fs::canonicalize(root) {
            Ok(canon) => {
                let s = canon.to_string_lossy();
                PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string())
            }
            Err(_) => PathBuf::from(root.to_string_lossy().replace('/', "\\")),
        }
    }

    /// Whether `root` holds fewer than `cap` entries (itself included), counted by walking
    /// it and stopping at `cap`: at most `cap` entries are ever read.
    pub fn fewer_entries_than(root: &Path, cap: usize) -> bool {
        WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .take(cap)
            .count()
            < cap
    }

    /// Returns the volume root (e.g. `C:\`) for a path like `C:\Users\…`.
    /// Returns `None` for UNC paths, paths without a drive letter, etc.
    fn volume_root_of(p: &Path) -> Option<PathBuf> {
        let s = p.to_string_lossy();
        let bytes = s.as_bytes();
        if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
            let mut out = String::with_capacity(3);
            out.push(bytes[0] as char);
            out.push_str(":\\");
            Some(PathBuf::from(out))
        } else {
            None
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Found 2026-12-05 by the hosted Windows run (`build_12_cli_parity`): elevated, a
        /// folder of a few files waited on the whole volume's MFT before any of them landed
        /// (31.5 s on the runner's C:, the test's 30 s gone). A folder that small is walked.
        #[test]
        fn a_small_folder_is_walked_and_a_large_one_journal_scanned() {
            let tmp = tempfile::tempdir().unwrap();
            for i in 0..3 {
                std::fs::write(tmp.path().join(format!("{i}.txt")), b"x").unwrap();
            }
            assert!(fewer_entries_than(tmp.path(), 10), "4 entries, under 10");
            for i in 3..12 {
                std::fs::write(tmp.path().join(format!("{i}.txt")), b"x").unwrap();
            }
            assert!(
                !fewer_entries_than(tmp.path(), 10),
                "13 entries, not under 10"
            );
        }

        /// Found 2026-12-05 by the hosted Windows run (an elevated runner,
        /// so the MFT path): a folder added by another spelling of its path
        /// (the runner's 8.3 temp folder, forward slashes, a `..`) matched
        /// none of the journal's names, and the scan "succeeded" with 0 files.
        /// Every spelling of one folder filters by the same prefix.
        #[test]
        fn every_spelling_of_a_folder_is_one_prefix() {
            let tmp = tempfile::tempdir().unwrap();
            let files = tmp.path().join("Files");
            std::fs::create_dir_all(&files).unwrap();
            std::fs::create_dir_all(tmp.path().join("x")).unwrap();
            let want = mft_prefix(&files);
            let dotted = tmp.path().join("x").join("..").join("Files");
            let slashed = PathBuf::from(files.to_string_lossy().replace('\\', "/"));
            let shouted = PathBuf::from(files.to_string_lossy().to_uppercase());
            for spelling in [dotted, slashed, shouted] {
                assert_eq!(mft_prefix(&spelling), want, "{}", spelling.display());
            }
            assert!(want.ends_with('\\') && !want.starts_with(r"\\?\"), "{want}");
        }
    }
}
