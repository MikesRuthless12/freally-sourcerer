//! Gemini's review, B-11 (2026-12-01): the folder scan recorded no Windows
//! file attributes, only the folder bit. `attrib:` missed every file it
//! scanned, and a cloud-only OneDrive file looked readable here
//! (`content_hash::readable_here`), so `dupe:content` downloaded it. The
//! scan records each file's own attributes, as the MFT scan and the journal
//! do.

#![cfg(windows)]

use std::sync::Arc;

use freally_index::Index;
use tempfile::tempdir;

#[test]
fn a_scanned_files_windows_attributes_are_kept() {
    const HIDDEN: u64 = 0x2;
    const DIRECTORY: u64 = 0x10;
    let files = tempdir().unwrap();
    let hidden = files.path().join("srcfx-hidden.txt");
    std::fs::write(&hidden, b"h").unwrap();
    let marked = std::process::Command::new("attrib")
        .arg("+h")
        .arg(&hidden)
        .status()
        .unwrap();
    assert!(marked.success(), "attrib +h");
    let folder = files.path().join("srcfx-folder");
    std::fs::create_dir(&folder).unwrap();

    let index_dir = tempdir().unwrap();
    let index: Arc<Index> = Index::open(index_dir.path()).unwrap();
    freally_indexd::scanner::scan_folder(index.clone(), files.path().to_path_buf(), None).unwrap();

    let attrs = |path: &std::path::Path| {
        index
            .store()
            .get(Index::file_id(path))
            .unwrap()
            .expect("scanned")
            .attrs
    };
    assert_ne!(attrs(&hidden) & HIDDEN, 0, "the hidden file is hidden");
    assert_ne!(attrs(&folder) & DIRECTORY, 0, "a folder is still a folder");
}
