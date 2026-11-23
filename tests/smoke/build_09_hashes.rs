//! Build 9 (v0.29.0) smoke — file hashes (TASK-053), read through Build 7's
//! content hashing (`ContentHashCache`):
//!
//!   1. `sha256:`, `sha1:`, `md5:` and `crc32:` find a file by the checksum a
//!      person was given, from its first 8 hex digits, in any case, with the
//!      rest of the search;
//!   2. a checksum under OR or NOT is refused, not quietly dropped;
//!   3. a value that cannot be the checksum (fewer than 8 hex digits, more
//!      than it has, a letter that is not hex, nothing) reads as words, as it
//!      did before Build 9 (Standing Rule #8);
//!   4. `--strict-everything` refuses them by name.

use std::path::PathBuf;
use std::sync::Arc;

use freally_index::{ContentHashCache, Index};
use freally_journal::JournalEvent;
use freally_query::{
    ExecOpts, Lenses, ParseError, ParseOpts, QueryError, execute_with_lenses, parse, parse_with,
};
use tempfile::TempDir;

struct Tree {
    _dir: TempDir,
    idx: Arc<Index>,
}

/// `abc.txt` holds `abc`; `other.txt` holds something else; `empty.txt`
/// nothing at all.
fn tree() -> Tree {
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(&dir.path().join("index")).unwrap();
    let mut events = Vec::new();
    for (name, bytes) in [
        ("abc.txt", &b"abc"[..]),
        ("other.txt", b"something else"),
        ("empty.txt", b""),
    ] {
        let path: PathBuf = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        events.push(JournalEvent::Create {
            path,
            size: bytes.len() as u64,
            mtime_ns: 1,
            ctime_ns: 0,
            attrs: 0,
        });
    }
    idx.apply(&events).unwrap();
    idx.commit().unwrap();
    Tree { _dir: dir, idx }
}

fn run(tree: &Tree, src: &str) -> Result<Vec<String>, QueryError> {
    let q = parse(src).unwrap_or_else(|e| panic!("`{src}` failed to parse: {e}"));
    let hashes = ContentHashCache::in_memory();
    let lenses = Lenses {
        content: Some(&hashes),
        ..Lenses::default()
    };
    let mut names: Vec<String> = execute_with_lenses(&tree.idx, lenses, &q, ExecOpts::default())?
        .collect()
        .into_iter()
        .map(|r| r.name)
        .collect();
    names.sort();
    Ok(names)
}

#[test]
fn each_checksum_finds_the_file_it_was_given_for() {
    let tree = tree();
    for src in [
        "sha256:ba7816bf",
        "SHA256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
        "sha1:a9993e36",
        "md5:90015098 ext:txt",
        "crc32:352441c2",
        "abc sha256:ba7816bf",
    ] {
        assert_eq!(run(&tree, src).unwrap(), ["abc.txt"], "{src}");
    }
    assert!(run(&tree, "sha256:00000000").unwrap().is_empty());
    // Two checksums of one file: both must agree.
    assert_eq!(
        run(&tree, "sha256:ba7816bf md5:90015098").unwrap(),
        ["abc.txt"]
    );
    assert!(
        run(&tree, "sha256:ba7816bf md5:00000000")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_checksum_under_or_or_not_is_refused() {
    let tree = tree();
    for src in [
        "sha256:ba7816bf OR abc",
        "!sha256:ba7816bf",
        "abc (other OR md5:90015098)",
    ] {
        let got = run(&tree, src);
        assert!(
            matches!(got, Err(QueryError::UnsupportedChecksumPosition)),
            "{src}: {got:?}"
        );
    }
}

#[test]
fn a_value_that_cannot_be_a_checksum_reads_as_words_as_before() {
    use freally_query::{QueryNode, TextPattern};
    for src in ["sha256:ba7816b", "md5:notes", "crc32:352441c2a", "sha1:"] {
        let q = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(
            matches!(q.root(), QueryNode::Text(TextPattern::Literal(_))),
            "{src} read as {:?}",
            q.root()
        );
    }
}

#[test]
fn strict_everything_refuses_checksums_by_name() {
    let err = parse_with("sha256:ba7816bf", ParseOpts::strict()).unwrap_err();
    assert!(
        matches!(err, ParseError::StrictEverythingViolation { .. }),
        "{err:?}"
    );
}
