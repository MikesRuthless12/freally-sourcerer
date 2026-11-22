//! Build 7 (v0.27.0) smoke — SRC-N22, duplicates by content (TASK-039).
//!
//! `dupe:content` groups files whose bytes are the same, whatever they
//! are called and wherever they are, on real files:
//!
//!   1. renamed copies group together; a file the same size whose bytes
//!      differ (in its first 64 KiB, or only past them) does not;
//!   2. a file edited after it was hashed is read again (the journal's
//!      new modification time says so);
//!   3. empty files, folders and cloud placeholders are never compared,
//!      and a placeholder is never read;
//!   4. a pass that runs out of time says how many files are left, and
//!      one that cannot read a file does not count it as left;
//!   5. `dupe:name dupe:content` keeps only copies with the same name.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use freally_index::{ATTR_DIRECTORY, ContentHashCache, ContentHashes, Hashed, Index};
use freally_journal::JournalEvent;
use freally_query::{ExecOpts, Lenses, QueryError, ResultSet, execute_with_lenses, parse};
use tempfile::TempDir;

/// `FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`: an online-only cloud file.
const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

fn photo() -> Vec<u8> {
    (0..200_000u32).map(|i| (i % 253) as u8).collect()
}

struct Tree {
    dir: TempDir,
    idx: Arc<Index>,
}

impl Tree {
    fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    fn put(&self, rel: &str, bytes: &[u8]) -> JournalEvent {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        JournalEvent::Create {
            path,
            size: bytes.len() as u64,
            mtime_ns: 1,
            ctime_ns: 0,
            attrs: 0,
        }
    }

    fn apply(&self, events: &[JournalEvent]) {
        self.idx.apply(events).unwrap();
        self.idx.commit().unwrap();
    }
}

/// ```text
/// photos/holiday.jpg          200,000 B   ┐ the same bytes
/// backup/IMG_0042 (copy).jpg  200,000 B   ┘
/// photos/edited.jpg           200,000 B   same first 64 KiB, the last byte apart
/// photos/other.jpg            200,000 B   apart from the first byte
/// notes/a.txt                 10 B        ┐ the same bytes, smaller than a head
/// notes/b.txt                 10 B        ┘
/// notes/empty-1.txt, empty-2.txt   0 B    never compared
/// cloud/holiday.jpg           200,000 B   a placeholder: never read (not even on disk)
/// ```
fn tree() -> Tree {
    let dir = tempfile::tempdir().unwrap();
    let idx = Index::open(&dir.path().join("index")).unwrap();
    let tree = Tree { dir, idx };
    let mut edited = photo();
    *edited.last_mut().unwrap() ^= 1;
    let mut other = photo();
    other[0] ^= 1;
    let events = vec![
        JournalEvent::Create {
            path: tree.path("photos"),
            size: 0,
            mtime_ns: 1,
            ctime_ns: 0,
            attrs: ATTR_DIRECTORY as u32,
        },
        tree.put("photos/holiday.jpg", &photo()),
        tree.put("backup/IMG_0042 (copy).jpg", &photo()),
        tree.put("photos/edited.jpg", &edited),
        tree.put("photos/other.jpg", &other),
        tree.put("notes/a.txt", b"0123456789"),
        tree.put("notes/b.txt", b"0123456789"),
        tree.put("notes/empty-1.txt", b""),
        tree.put("notes/empty-2.txt", b""),
        JournalEvent::Create {
            path: tree.path("cloud/holiday.jpg"),
            size: 200_000,
            mtime_ns: 1,
            ctime_ns: 0,
            attrs: RECALL_ON_DATA_ACCESS,
        },
    ];
    tree.apply(&events);
    tree
}

fn run_with(tree: &Tree, src: &str, hashes: &dyn ContentHashes) -> ResultSet {
    let q = parse(src).unwrap_or_else(|e| panic!("`{src}` failed to parse: {e}"));
    let lenses = Lenses {
        content: Some(hashes),
        ..Lenses::default()
    };
    execute_with_lenses(&tree.idx, lenses, &q, ExecOpts::default())
        .unwrap_or_else(|e| panic!("`{src}` failed: {e}"))
}

/// Each group's members, by name, groups in the order the executor gives.
fn groups(rs: &ResultSet) -> Vec<Vec<String>> {
    rs.dupe_groups
        .iter()
        .map(|g| {
            let mut names: Vec<String> = rs.rows()[g.start..g.start + g.len]
                .iter()
                .map(|r| r.name.clone())
                .collect();
            names.sort();
            names
        })
        .collect()
}

#[test]
fn renamed_copies_group_by_their_bytes() {
    let tree = tree();
    let cache = ContentHashCache::in_memory();
    let rs = run_with(&tree, "dupe:content", &cache);
    let mut found = groups(&rs);
    found.sort();
    assert_eq!(
        found,
        vec![
            vec!["IMG_0042 (copy).jpg".to_string(), "holiday.jpg".to_string()],
            vec!["a.txt".to_string(), "b.txt".to_string()],
        ]
    );
    for g in &rs.dupe_groups {
        assert!(g.key.content, "the header says the contents are the same");
        assert_eq!(g.key.name, None, "dupe:content does not group by name");
        assert!(
            g.key.size.is_some(),
            "the same bytes are the same size, and the header says it"
        );
    }
    // Four photos the same size and two notes; never the empty files or the placeholder.
    assert_eq!(rs.stats.content_candidates, 6);
    assert_eq!(rs.stats.content_pending, 0);
}

#[test]
fn a_file_edited_after_hashing_is_read_again() {
    let tree = tree();
    let cache = ContentHashCache::in_memory();
    assert_eq!(
        groups(&run_with(&tree, "dupe:content ext:jpg", &cache)).len(),
        1
    );
    let mut changed = photo();
    changed[100_000] ^= 1;
    let copy = tree.path("backup/IMG_0042 (copy).jpg");
    std::fs::write(&copy, &changed).unwrap();
    tree.apply(&[JournalEvent::Modify {
        path: copy,
        size: 200_000,
        mtime_ns: 2,
        attrs: 0,
    }]);
    assert_eq!(
        groups(&run_with(&tree, "dupe:content ext:jpg", &cache)),
        Vec::<Vec<String>>::new()
    );
}

/// Answers every file as it is told, and remembers what it was asked.
struct Scripted {
    answer: Hashed,
    asked: std::sync::Mutex<Vec<PathBuf>>,
}

impl ContentHashes for Scripted {
    fn head(&self, path: &Path, _: u64, _: i64, _: Instant) -> Hashed {
        self.asked.lock().unwrap().push(path.to_path_buf());
        self.answer
    }
    fn full(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed {
        self.head(path, size, mtime_ns, deadline)
    }
}

#[test]
fn a_placeholder_is_never_read() {
    let tree = tree();
    let scripted = Scripted {
        answer: Hashed::Later,
        asked: Default::default(),
    };
    run_with(&tree, "dupe:content", &scripted);
    let asked = scripted.asked.lock().unwrap();
    assert!(
        !asked.iter().any(|p| p.starts_with(tree.path("cloud"))),
        "{asked:?}"
    );
    assert!(
        !asked.iter().any(|p| p.ends_with("empty-1.txt")),
        "{asked:?}"
    );
}

#[test]
fn out_of_time_says_how_many_are_left_and_unreadable_is_not_left() {
    let tree = tree();
    let later = Scripted {
        answer: Hashed::Later,
        asked: Default::default(),
    };
    let rs = run_with(&tree, "dupe:content", &later);
    assert!(rs.dupe_groups.is_empty());
    assert_eq!(
        (rs.stats.content_candidates, rs.stats.content_pending),
        (6, 6)
    );

    let unreadable = Scripted {
        answer: Hashed::Unreadable,
        asked: Default::default(),
    };
    let rs = run_with(&tree, "dupe:content", &unreadable);
    assert!(rs.dupe_groups.is_empty());
    assert_eq!(
        (rs.stats.content_candidates, rs.stats.content_pending),
        (6, 0)
    );
}

/// The real cache, out of time for its first `refuse` answers.
struct Slow {
    cache: ContentHashCache,
    refuse: std::sync::atomic::AtomicUsize,
}

impl Slow {
    fn first(&self) -> bool {
        use std::sync::atomic::Ordering;
        self.refuse
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
    }
}

impl ContentHashes for Slow {
    fn head(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed {
        if self.first() {
            Hashed::Later
        } else {
            self.cache.head(path, size, mtime_ns, deadline)
        }
    }
    fn full(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed {
        if self.first() {
            Hashed::Later
        } else {
            self.cache.full(path, size, mtime_ns, deadline)
        }
    }
}

#[test]
fn a_later_pass_finishes_what_one_left() {
    let tree = tree();
    let slow = Slow {
        cache: ContentHashCache::in_memory(),
        refuse: 3.into(),
    };
    let first = run_with(&tree, "dupe:content", &slow);
    assert_eq!(first.stats.content_pending, 3);
    let second = run_with(&tree, "dupe:content", &slow);
    assert_eq!(second.stats.content_pending, 0);
    assert_eq!(groups(&second).len(), 2);
}

#[test]
fn same_name_and_same_bytes_compose() {
    let tree = tree();
    let cache = ContentHashCache::in_memory();
    let extra = photo();
    tree.apply(&[tree.put("backup/holiday.jpg", &extra)]);
    let rs = run_with(&tree, "dupe:name dupe:content", &cache);
    assert_eq!(
        groups(&rs),
        vec![vec!["holiday.jpg".to_string(), "holiday.jpg".to_string()]]
    );
    assert_eq!(rs.dupe_groups[0].key.name.as_deref(), Some("holiday.jpg"));
}

#[test]
fn content_needs_its_lens() {
    let tree = tree();
    let q = parse("dupe:content").unwrap();
    let err =
        execute_with_lenses(&tree.idx, Lenses::default(), &q, ExecOpts::default()).unwrap_err();
    assert!(
        matches!(err, QueryError::ContentHashesUnavailable),
        "{err:?}"
    );
}
