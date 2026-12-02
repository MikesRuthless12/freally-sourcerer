//! `JournalEvent` + `JournalError` — the Phase-2 macOS public surface.
//!
//! Mirrored from `freally-journal-win` so the facade in `freally-journal`
//! re-exports a single shape on every OS. `JournalEvent` is byte-for-byte
//! identical across platforms; `JournalError` carries OS-specific failure
//! modes (FSEvents-stream creation, `statfs` reads, run-loop scheduling).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JournalEvent {
    Create {
        path: PathBuf,
        size: u64,
        mtime_ns: i128,
        ctime_ns: i128,
        attrs: u32,
    },
    Modify {
        path: PathBuf,
        size: u64,
        mtime_ns: i128,
        attrs: u32,
    },
    Delete {
        path: PathBuf,
    },
    Rename {
        old_path: PathBuf,
        new_path: PathBuf,
    },
    AttrChange {
        path: PathBuf,
        attrs: u32,
    },
}

impl JournalEvent {
    /// Returns the "primary" path of an event, picking `new_path` for
    /// renames. Used by the integration / smoke harness to filter events to
    /// a scratch directory.
    pub fn primary_path(&self) -> &std::path::Path {
        match self {
            JournalEvent::Create { path, .. }
            | JournalEvent::Modify { path, .. }
            | JournalEvent::Delete { path }
            | JournalEvent::AttrChange { path, .. } => path,
            JournalEvent::Rename { new_path, .. } => new_path,
        }
    }

    pub fn variant_name(&self) -> &'static str {
        match self {
            JournalEvent::Create { .. } => "Create",
            JournalEvent::Modify { .. } => "Modify",
            JournalEvent::Delete { .. } => "Delete",
            JournalEvent::Rename { .. } => "Rename",
            JournalEvent::AttrChange { .. } => "AttrChange",
        }
    }
}

/// OS-agnostic snapshot of where a subscriber currently sits in its
/// change stream. Mirrors `freally_journal_win::JournalPosition` so the
/// daemon's watcher supervisor can detect a stream recreate / wrap without
/// knowing the per-OS cursor type.
///
/// `generation` identifies the stream itself — a change means the OS threw
/// away the old stream, so any events between the two are lost and the index
/// needs a rebuild. `offset` is the monotonic position within that stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JournalPosition {
    /// BSD device id (`stat.st_dev`) of the watched root.
    pub generation: u64,
    /// Last FSEvents event id consumed.
    pub offset: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("watch root must be an absolute, existing directory: {0}")]
    InvalidRoot(PathBuf),
    #[error("FSEventStreamCreate returned NULL for `{0}`")]
    StreamCreateFailed(PathBuf),
    #[error("FSEventStreamStart returned false for `{0}`")]
    StreamStartFailed(PathBuf),
    #[error("opening watch root `{0}` failed: {1}")]
    OpenRoot(PathBuf, #[source] std::io::Error),
    #[error("statfs(`{0}`) failed: {1}")]
    Statfs(PathBuf, #[source] std::io::Error),
    #[error("filesystem walk of `{0}` failed: {1}")]
    WalkFailed(PathBuf, #[source] std::io::Error),
    #[error("cursor persistence error: {0}")]
    Cursor(#[from] crate::cursor::CursorError),
    #[error("operation not supported on this platform; freally-journal-mac is macOS-only")]
    UnsupportedPlatform,
}

/// A Unix mode (and the file's name) projected onto the Windows attribute bits
/// the index reads (`FILE_ATTRIBUTE_*`): directory 0x10, link 0x400 (a reparse
/// point there), read-only 0x1 (no owner write), hidden 0x2 (a leading dot).
/// The raw mode was sent, so a plain `rw-r--r--` file read as System (0x4) and
/// a directory not as one (Gemini's review, B-3).
pub fn windows_attrs(mode: u32, name: Option<&std::ffi::OsStr>) -> u32 {
    const S_IFMT: u32 = 0o170_000;
    const S_IFDIR: u32 = 0o040_000;
    const S_IFLNK: u32 = 0o120_000;
    let mut attrs = 0;
    match mode & S_IFMT {
        S_IFDIR => attrs |= 0x10,
        S_IFLNK => attrs |= 0x400,
        _ => {}
    }
    if mode & 0o200 == 0 {
        attrs |= 0x1;
    }
    if name.is_some_and(|n| n.as_encoded_bytes().first() == Some(&b'.')) {
        attrs |= 0x2;
    }
    attrs
}

#[cfg(test)]
mod attrs_tests {
    use super::*;

    /// B-3 (Gemini, 2026-12-01): the index reads `attrs` as Windows
    /// attribute bits, and this subscriber sent the raw Unix mode: a plain
    /// `rw-r--r--` file read as System (0x4), and a directory not as one.
    #[test]
    fn a_unix_mode_is_projected_onto_the_windows_bits() {
        use std::ffi::OsStr;
        let plain = windows_attrs(0o100644, Some(OsStr::new("a.txt")));
        assert_eq!(plain, 0, "no flag at all");
        assert_eq!(
            windows_attrs(0o040755, Some(OsStr::new("dir"))) & 0x10,
            0x10
        );
        assert_eq!(
            windows_attrs(0o120777, Some(OsStr::new("ln"))) & 0x400,
            0x400
        );
        assert_eq!(windows_attrs(0o100444, Some(OsStr::new("ro"))) & 0x1, 0x1);
        assert_eq!(
            windows_attrs(0o100644, Some(OsStr::new(".bashrc"))) & 0x2,
            0x2
        );
    }
}
