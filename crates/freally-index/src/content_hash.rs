//! SRC-N22 — files compared by their bytes (Build 7, TASK-039).
//!
//! The one hashing module: `dupe:content` reads files through it, and
//! Build 9's file hashes reuse it rather than writing a second.
//!
//! Two files can only hold the same bytes if they are the same size, so
//! the caller only ever asks about files the index already groups by
//! equal size, and never reads a whole disk. Each file is read at most
//! twice, and usually once: first its [`HEAD_BYTES`] (two files whose
//! first 64 KiB differ are not the same, whatever follows), then the
//! whole of it only when another file of the same size has the same head.
//!
//! Every answer is kept against the size and modification time the index
//! holds for the file, so a file the journal sees change is read again,
//! without this cache subscribing to the journal (the property and audio
//! lenses work the same way). A whole-file hash that runs out of time
//! keeps what it has read, and the next pass carries on from there: a
//! 40 GB film is compared over several passes, never started again.
//!
//! A file that is not on this machine (a cloud placeholder: offline, or
//! recalled on access) is never read, because reading it would download
//! it; nor is a link, which "duplicates" the file it points at.
//!
//! ⛔ Kept outside a live patent (the legal register, 2026-12-05): Magnet
//! Forensics' US 12,182,069 (to 2041) claims size, then a stored size
//! threshold choosing whether to skip the partial hash, then comparing **only
//! a portion** of the partial hash's value, then a full hash. Here the head's
//! whole digest is compared, every same-size file's head is hashed (no
//! threshold skips it), and that is to stay so.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

/// A BLAKE3 hash.
pub type Digest = [u8; 32];

/// How much of a file the first comparison reads.
pub const HEAD_BYTES: u64 = 64 * 1024;

/// How much is read between two looks at the clock.
const CHUNK: usize = 1024 * 1024;

/// `FILE_ATTRIBUTE_REPARSE_POINT`: a link or a junction.
const ATTR_REPARSE: u64 = 0x0000_0400;
/// `FILE_ATTRIBUTE_OFFLINE`.
const ATTR_OFFLINE: u64 = 0x0000_1000;
/// `FILE_ATTRIBUTE_RECALL_ON_OPEN`.
const ATTR_RECALL_ON_OPEN: u64 = 0x0004_0000;
/// `FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`: a cloud placeholder.
const ATTR_RECALL_ON_DATA_ACCESS: u64 = 0x0040_0000;

/// Whether a file with these attributes may be read to compare it.
pub fn readable_here(attrs: u64) -> bool {
    attrs & (ATTR_REPARSE | ATTR_OFFLINE | ATTR_RECALL_ON_OPEN | ATTR_RECALL_ON_DATA_ACCESS) == 0
}

/// One answer. `Later` and `Unreadable` are apart so a caller knows
/// whether asking again will help: a search that runs again while files
/// are left must never run forever on one it can never read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hashed {
    Done(Digest),
    /// The time ran out first; asking again carries on.
    Later,
    /// The file cannot be read (gone, locked, shorter than the index says).
    Unreadable,
}

/// What the executor asks. `size` and `mtime_ns` are what the index
/// holds for the file; an answer kept against others is stale.
pub trait ContentHashes: Send + Sync {
    /// The hash of the file's first [`HEAD_BYTES`] (all of it, when it is
    /// smaller).
    fn head(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed;

    /// The hash of the whole file; what was read before `deadline` is kept
    /// for the next ask.
    fn full(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed;

    /// Build 9 (TASK-053): the file's checksum by `algorithm`; what was read
    /// before `deadline` is kept for the next ask.
    fn checksum(
        &self,
        _path: &Path,
        _size: u64,
        _mtime_ns: i64,
        _algorithm: Algorithm,
        _deadline: Instant,
    ) -> Checked {
        Checked::Unreadable
    }
}

/// The hash of `path`'s first `limit` bytes.
pub fn hash_prefix(path: &Path, limit: u64) -> io::Result<Digest> {
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; CHUNK.min(limit as usize).max(1)];
    let mut file = File::open(path)?.take(limit);
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(*hasher.finalize().as_bytes());
        }
        hasher.update(&buf[..n]);
    }
}

/// What reads a file a piece at a time: BLAKE3, to compare files, and the
/// checksums a person is given for one (Build 9, [`Algorithm`]). One read
/// loop serves them all ([`hash_from`]).
pub trait Digesting: Clone + Send {
    fn update(&mut self, bytes: &[u8]);
}

impl Digesting for blake3::Hasher {
    fn update(&mut self, bytes: &[u8]) {
        blake3::Hasher::update(self, bytes);
    }
}

/// A whole-file hash under way.
#[derive(Clone)]
pub struct Partial<H = blake3::Hasher> {
    hasher: H,
    read: u64,
}

impl<H: Digesting> Partial<H> {
    fn starting(hasher: H) -> Self {
        Self { hasher, read: 0 }
    }
}

impl Partial {
    fn new() -> Self {
        Self::starting(blake3::Hasher::new())
    }
}

/// How far [`hash_from`] got: the whole file read into the hasher, or where
/// it paused.
pub enum Progress<H = blake3::Hasher> {
    Done(H),
    Paused(Box<Partial<H>>),
}

/// Carries on hashing `path` from where `partial` stopped, until the end
/// of the file or `deadline`. A file that ends before `size` (it changed
/// under us) is an error: its hash would describe neither the old file
/// nor the new.
pub fn hash_from<H: Digesting>(
    path: &Path,
    size: u64,
    mut partial: Partial<H>,
    deadline: Instant,
) -> io::Result<Progress<H>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(partial.read))?;
    let mut buf = vec![0u8; CHUNK];
    while partial.read < size {
        if Instant::now() >= deadline {
            return Ok(Progress::Paused(Box::new(partial)));
        }
        let want = CHUNK.min((size - partial.read) as usize);
        let n = file.read(&mut buf[..want])?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the file is shorter than the index says",
            ));
        }
        partial.hasher.update(&buf[..n]);
        partial.read += n as u64;
    }
    // Read to the size the index holds, and no further: a file that has
    // grown since is not that file any more.
    if file.metadata()?.len() != size {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the file is longer than the index says",
        ));
    }
    Ok(Progress::Done(partial.hasher))
}

/// Build 9 (TASK-053): the checksums a person may be given for a file, to
/// find it by (`sha256:`, `sha1:`, `md5:`, `crc32:`). Read through the same
/// loop as BLAKE3, kept in the same entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Algorithm {
    Sha256,
    Sha1,
    Md5,
    Crc32,
}

impl Algorithm {
    pub const ALL: [Algorithm; 4] = [Self::Sha256, Self::Sha1, Self::Md5, Self::Crc32];

    /// The name a search and the command line use for it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Sha256 => "sha256",
            Self::Sha1 => "sha1",
            Self::Md5 => "md5",
            Self::Crc32 => "crc32",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|a| a.key().eq_ignore_ascii_case(key))
    }

    /// How many hex digits the whole checksum has.
    pub fn hex_len(self) -> usize {
        match self {
            Self::Sha256 => 64,
            Self::Sha1 => 40,
            Self::Md5 => 32,
            Self::Crc32 => 8,
        }
    }
}

/// A checksum being read.
#[derive(Clone)]
pub enum Running {
    Sha256(sha2::Sha256),
    Sha1(sha1::Sha1),
    Md5(md5::Md5),
    Crc32(crc32fast::Hasher),
}

impl Running {
    pub fn new(algorithm: Algorithm) -> Self {
        use sha2::Digest as _;
        match algorithm {
            Algorithm::Sha256 => Self::Sha256(sha2::Sha256::new()),
            Algorithm::Sha1 => Self::Sha1(sha1::Sha1::new()),
            Algorithm::Md5 => Self::Md5(md5::Md5::new()),
            Algorithm::Crc32 => Self::Crc32(crc32fast::Hasher::new()),
        }
    }

    /// The checksum as a person is given it: lowercase hex.
    pub fn finish(self) -> String {
        use sha2::Digest as _;
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        match self {
            Self::Sha256(h) => hex(&h.finalize()),
            Self::Sha1(h) => hex(&h.finalize()),
            Self::Md5(h) => hex(&h.finalize()),
            Self::Crc32(h) => format!("{:08x}", h.finalize()),
        }
    }
}

impl Digesting for Running {
    fn update(&mut self, bytes: &[u8]) {
        use sha2::Digest as _;
        match self {
            Self::Sha256(h) => h.update(bytes),
            Self::Sha1(h) => h.update(bytes),
            Self::Md5(h) => h.update(bytes),
            Self::Crc32(h) => h.update(bytes),
        }
    }
}

/// A checksum answer; `Later` and `Unreadable` as for [`Hashed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checked {
    Done(String),
    Later,
    Unreadable,
}

/// One file's answers, kept against its size and modification time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    size: u64,
    mtime_ns: i64,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "hex_opt")]
    head: Option<Digest>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "hex_opt")]
    full: Option<Digest>,
    /// Build 9: the checksums read, by algorithm, as lowercase hex.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    checksums: std::collections::BTreeMap<Algorithm, String>,
}

#[derive(Default)]
struct Inner {
    entries: HashMap<PathBuf, Entry>,
    /// Whole-file hashes under way, in memory only.
    partial: HashMap<PathBuf, (u64, i64, Partial)>,
    /// Build 9: checksums under way, in memory only.
    checksums_partial: HashMap<(PathBuf, Algorithm), (u64, i64, Partial<Running>)>,
}

/// On-disk schema. A bump discards the old file: every entry is
/// re-derivable from the file it describes.
const SCHEMA_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct OnDisk {
    version: u32,
    entries: HashMap<String, Entry>,
}

/// The daemon's [`ContentHashes`]: answers kept in memory, written to
/// `path` by [`flush`](Self::flush).
pub struct ContentHashCache {
    inner: Mutex<Inner>,
    path: Option<PathBuf>,
    dirty: AtomicBool,
}

impl ContentHashCache {
    /// A cache that lives in memory only.
    pub fn in_memory() -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            path: None,
            dirty: AtomicBool::new(false),
        }
    }

    /// Opens the cache at `path`. A missing, damaged or older file starts
    /// it empty: every entry can be read again.
    pub fn open(path: &Path) -> Self {
        let entries = std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<OnDisk>(&bytes).ok())
            .filter(|disk| disk.version == SCHEMA_VERSION)
            .map(|disk| {
                disk.entries
                    .into_iter()
                    .map(|(k, v)| (PathBuf::from(k), v))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            inner: Mutex::new(Inner {
                entries,
                ..Inner::default()
            }),
            path: Some(path.to_path_buf()),
            dirty: AtomicBool::new(false),
        }
    }

    /// Writes the cache aside and renames it into place. A no-op when
    /// nothing has changed, or the cache lives in memory only.
    pub fn flush(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if !self.dirty.swap(false, Ordering::AcqRel) {
            return Ok(());
        }
        let disk = OnDisk {
            version: SCHEMA_VERSION,
            entries: self
                .inner
                .lock()
                .entries
                .iter()
                .map(|(k, v)| (k.to_string_lossy().into_owned(), v.clone()))
                .collect(),
        };
        let json = serde_json::to_vec(&disk).map_err(io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)
    }

    /// The entry for `path` if it was kept against this size and time.
    fn fresh(&self, path: &Path, size: u64, mtime_ns: i64) -> Option<Entry> {
        self.inner
            .lock()
            .entries
            .get(path)
            .filter(|e| e.size == size && e.mtime_ns == mtime_ns)
            .cloned()
    }

    fn keep(&self, path: &Path, size: u64, mtime_ns: i64, set: impl FnOnce(&mut Entry)) {
        let mut inner = self.inner.lock();
        let entry = inner.entries.entry(path.to_path_buf()).or_insert(Entry {
            size,
            mtime_ns,
            head: None,
            full: None,
            checksums: Default::default(),
        });
        if entry.size != size || entry.mtime_ns != mtime_ns {
            *entry = Entry {
                size,
                mtime_ns,
                head: None,
                full: None,
                checksums: Default::default(),
            };
        }
        set(entry);
        self.dirty.store(true, Ordering::Release);
    }
}

impl ContentHashes for ContentHashCache {
    fn head(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed {
        if let Some(head) = self.fresh(path, size, mtime_ns).and_then(|e| e.head) {
            return Hashed::Done(head);
        }
        if Instant::now() >= deadline {
            return Hashed::Later;
        }
        // A file no bigger than its head is judged by its head alone, so it
        // must still be the size the index holds.
        if size <= HEAD_BYTES && std::fs::metadata(path).map(|m| m.len()).ok() != Some(size) {
            return Hashed::Unreadable;
        }
        let Ok(head) = hash_prefix(path, HEAD_BYTES) else {
            return Hashed::Unreadable;
        };
        self.keep(path, size, mtime_ns, |e| {
            e.head = Some(head);
            // A file no bigger than its head has been read whole.
            if size <= HEAD_BYTES {
                e.full = Some(head);
            }
        });
        Hashed::Done(head)
    }

    fn full(&self, path: &Path, size: u64, mtime_ns: i64, deadline: Instant) -> Hashed {
        if let Some(full) = self.fresh(path, size, mtime_ns).and_then(|e| e.full) {
            return Hashed::Done(full);
        }
        // Past its time nothing is opened (Build 9's review): the files after
        // it wait for the next pass.
        if Instant::now() >= deadline {
            return Hashed::Later;
        }
        let started = {
            let mut inner = self.inner.lock();
            match inner.partial.remove(path) {
                Some((s, m, partial)) if s == size && m == mtime_ns => partial,
                _ => Partial::new(),
            }
        };
        match hash_from(path, size, started, deadline) {
            Ok(Progress::Done(hasher)) => {
                let full = *hasher.finalize().as_bytes();
                self.keep(path, size, mtime_ns, |e| e.full = Some(full));
                Hashed::Done(full)
            }
            Ok(Progress::Paused(partial)) => {
                self.inner
                    .lock()
                    .partial
                    .insert(path.to_path_buf(), (size, mtime_ns, *partial));
                Hashed::Later
            }
            Err(_) => Hashed::Unreadable,
        }
    }

    fn checksum(
        &self,
        path: &Path,
        size: u64,
        mtime_ns: i64,
        algorithm: Algorithm,
        deadline: Instant,
    ) -> Checked {
        if let Some(kept) = self
            .fresh(path, size, mtime_ns)
            .and_then(|e| e.checksums.get(&algorithm).cloned())
        {
            return Checked::Done(kept);
        }
        if Instant::now() >= deadline {
            return Checked::Later;
        }
        let key = (path.to_path_buf(), algorithm);
        let started = {
            let mut inner = self.inner.lock();
            match inner.checksums_partial.remove(&key) {
                Some((s, m, partial)) if s == size && m == mtime_ns => partial,
                _ => Partial::starting(Running::new(algorithm)),
            }
        };
        match hash_from(path, size, started, deadline) {
            Ok(Progress::Done(running)) => {
                let sum = running.finish();
                let kept = sum.clone();
                self.keep(path, size, mtime_ns, |e| {
                    e.checksums.insert(algorithm, kept);
                });
                Checked::Done(sum)
            }
            Ok(Progress::Paused(partial)) => {
                self.inner
                    .lock()
                    .checksums_partial
                    .insert(key, (size, mtime_ns, *partial));
                Checked::Later
            }
            Err(_) => Checked::Unreadable,
        }
    }
}

/// A digest as 64 hex characters on disk, not 32 numbers.
mod hex_opt {
    use serde::{Deserialize, Deserializer, Serializer};

    use super::Digest;

    pub fn serialize<S: Serializer>(value: &Option<Digest>, s: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(d) => s.serialize_str(&d.iter().map(|b| format!("{b:02x}")).collect::<String>()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Digest>, D::Error> {
        let Some(text) = Option::<String>::deserialize(d)? else {
            return Ok(None);
        };
        if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(serde::de::Error::custom("a digest is 64 hex characters"));
        }
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16)
                .map_err(serde::de::Error::custom)?;
        }
        Ok(Some(out))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn later() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    /// Found by Build 9's review: once a pass's time was up, every file
    /// after it was still opened, only to pause at once (and a checksum kept
    /// an empty state for each). Past its time nothing is opened: a path
    /// that does not exist says "later", not "unreadable".
    #[test]
    fn past_its_time_nothing_is_opened() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("never-written.bin");
        let cache = ContentHashCache::in_memory();
        let gone = Instant::now();
        assert_eq!(
            cache.checksum(&missing, 3, 1, Algorithm::Sha256, gone),
            Checked::Later
        );
        assert_eq!(cache.full(&missing, 3, 1, gone), Hashed::Later);
        assert!(cache.inner.lock().checksums_partial.is_empty());
    }

    /// Build 9: each checksum as the tools a person checks with print it,
    /// for the bytes `abc`.
    #[test]
    fn each_checksum_is_the_one_a_person_is_given() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("abc.txt");
        std::fs::write(&a, b"abc").unwrap();
        let cache = ContentHashCache::in_memory();
        let sum = |algorithm| cache.checksum(&a, 3, 1, algorithm, later());
        assert_eq!(
            sum(Algorithm::Sha256),
            Checked::Done(
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into()
            )
        );
        assert_eq!(
            sum(Algorithm::Sha1),
            Checked::Done("a9993e364706816aba3e25717850c26c9cd0d89d".into())
        );
        assert_eq!(
            sum(Algorithm::Md5),
            Checked::Done("900150983cd24fb0d6963f7d28e17f72".into())
        );
        assert_eq!(sum(Algorithm::Crc32), Checked::Done("352441c2".into()));
        for a in Algorithm::ALL {
            if let Checked::Done(hex) = sum(a) {
                assert_eq!(hex.len(), a.hex_len(), "{a:?}");
            }
            assert_eq!(Algorithm::from_key(&a.key().to_uppercase()), Some(a));
        }
    }

    /// A checksum out of time keeps what it read; the next ask carries on to
    /// the same answer as one read whole.
    #[test]
    fn a_checksum_out_of_time_carries_on() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("big.bin");
        let bytes: Vec<u8> = (0..(3 * CHUNK) as u32).map(|i| (i % 253) as u8).collect();
        std::fs::write(&a, &bytes).unwrap();
        let size = bytes.len() as u64;
        let cache = ContentHashCache::in_memory();
        assert_eq!(
            cache.checksum(&a, size, 1, Algorithm::Sha256, Instant::now()),
            Checked::Later
        );
        let whole = ContentHashCache::in_memory().checksum(&a, size, 1, Algorithm::Sha256, later());
        assert_eq!(
            cache.checksum(&a, size, 1, Algorithm::Sha256, later()),
            whole
        );
        assert!(matches!(whole, Checked::Done(_)));
    }

    #[test]
    fn same_bytes_same_hash_and_one_byte_apart_differ() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("renamed copy.bin");
        let c = dir.path().join("c.bin");
        let bytes: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&a, &bytes).unwrap();
        std::fs::write(&b, &bytes).unwrap();
        let mut last_differs = bytes.clone();
        *last_differs.last_mut().unwrap() ^= 1;
        std::fs::write(&c, &last_differs).unwrap();
        let cache = ContentHashCache::in_memory();
        let size = bytes.len() as u64;
        // The heads agree (the difference is past 64 KiB); the whole files do not.
        assert_eq!(
            cache.head(&a, size, 1, later()),
            cache.head(&c, size, 1, later())
        );
        assert_eq!(
            cache.full(&a, size, 1, later()),
            cache.full(&b, size, 1, later())
        );
        assert_ne!(
            cache.full(&a, size, 1, later()),
            cache.full(&c, size, 1, later())
        );
    }

    #[test]
    fn a_file_kept_against_another_time_is_read_again() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, b"first").unwrap();
        let cache = ContentHashCache::in_memory();
        let first = cache.full(&a, 5, 1, later());
        assert!(matches!(first, Hashed::Done(_)));
        std::fs::write(&a, b"other").unwrap();
        // Same size and time: the kept answer (the journal has not seen the change).
        assert_eq!(cache.full(&a, 5, 1, later()), first);
        // The journal's new time: read again.
        assert_ne!(cache.full(&a, 5, 2, later()), first);
    }

    #[test]
    fn a_hash_out_of_time_carries_on_where_it_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("big.bin");
        let bytes = vec![7u8; 3 * CHUNK + 5];
        std::fs::write(&a, &bytes).unwrap();
        let size = bytes.len() as u64;
        let cache = ContentHashCache::in_memory();
        // Out of time before a byte is read: nothing read, nothing lost, and
        // (Build 9's review) the file not even opened, no state kept for it.
        assert_eq!(cache.full(&a, size, 1, Instant::now()), Hashed::Later);
        assert!(!cache.inner.lock().partial.contains_key(&a));
        assert_eq!(
            cache.full(&a, size, 1, later()),
            Hashed::Done(*blake3::hash(&bytes).as_bytes())
        );
    }

    /// The kept state is what the next pass continues from, never started
    /// again: its first chunk was read before the file's first chunk changed
    /// on disk, so only a continued hash covers the old chunk. A state kept
    /// against another time is never continued.
    #[test]
    fn the_next_pass_continues_the_kept_state() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let old = vec![1u8; 2 * CHUNK];
        let mut now = old.clone();
        now[..CHUNK].fill(2);
        std::fs::write(&a, &now).unwrap();
        let size = now.len() as u64;
        let cache = ContentHashCache::in_memory();
        let mut kept = Partial::new();
        kept.hasher.update(&old[..CHUNK]);
        kept.read = CHUNK as u64;
        cache
            .inner
            .lock()
            .partial
            .insert(a.clone(), (size, 1, kept.clone()));
        assert_eq!(
            cache.full(&a, size, 1, later()),
            Hashed::Done(*blake3::hash(&old).as_bytes())
        );
        let b = dir.path().join("b.bin");
        std::fs::write(&b, &now).unwrap();
        cache
            .inner
            .lock()
            .partial
            .insert(b.clone(), (size, 1, kept));
        assert_eq!(
            cache.full(&b, size, 2, later()),
            Hashed::Done(*blake3::hash(&now).as_bytes())
        );
    }

    /// A file that grew since the index last saw it is not judged by the
    /// bytes the index knew of: two files the index holds at one size,
    /// one of which has grown since, would otherwise hash alike (found
    /// reviewing Build 7). The journal's next word puts it right.
    #[test]
    fn a_file_longer_than_the_index_says_has_no_hash() {
        let dir = tempfile::tempdir().unwrap();
        let cache = ContentHashCache::in_memory();
        let small = dir.path().join("small.txt");
        std::fs::write(&small, vec![1u8; 200]).unwrap();
        assert_eq!(cache.head(&small, 100, 1, later()), Hashed::Unreadable);
        let big = dir.path().join("big.bin");
        std::fs::write(&big, vec![1u8; 80_000]).unwrap();
        assert_eq!(cache.full(&big, 70_000, 1, later()), Hashed::Unreadable);
    }

    /// A damaged cache file never takes the indexer down: a digest of 64
    /// bytes that are not hex (here, 21 three-byte signs and a letter, so a
    /// two-byte slice would cut a sign in half) is refused, and
    /// the cache starts empty.
    #[test]
    fn a_damaged_digest_is_refused_not_a_crash() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("content-hashes.json");
        let bad = format!("{}a", "€".repeat(21));
        std::fs::write(
            &store,
            format!(
                r#"{{"version":1,"entries":{{"/a":{{"size":4,"mtime_ns":9,"full":"{bad}"}}}}}}"#
            ),
        )
        .unwrap();
        let cache = ContentHashCache::open(&store);
        assert!(cache.inner.lock().entries.is_empty());
    }

    #[test]
    fn a_file_shorter_than_the_index_says_has_no_hash() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        std::fs::write(&a, vec![1u8; 100]).unwrap();
        let cache = ContentHashCache::in_memory();
        assert_eq!(cache.full(&a, 200_000, 1, later()), Hashed::Unreadable);
        assert_eq!(
            cache.head(&dir.path().join("gone.bin"), 100, 1, later()),
            Hashed::Unreadable
        );
    }

    #[test]
    fn kept_on_disk_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        std::fs::write(&a, b"kept").unwrap();
        let store = dir.path().join("content-hashes.json");
        let cache = ContentHashCache::open(&store);
        let full = cache.full(&a, 4, 9, later());
        assert!(matches!(full, Hashed::Done(_)));
        cache.flush().unwrap();
        std::fs::remove_file(&a).unwrap();
        // Read back without the file: the answer came from the disk.
        assert_eq!(ContentHashCache::open(&store).full(&a, 4, 9, later()), full);
        std::fs::write(&store, b"{ damaged").unwrap();
        assert_eq!(
            ContentHashCache::open(&store).full(&a, 4, 9, later()),
            Hashed::Unreadable
        );
    }

    #[test]
    fn placeholders_and_links_are_never_read() {
        assert!(readable_here(0x20));
        for attrs in [
            ATTR_REPARSE,
            ATTR_OFFLINE,
            ATTR_RECALL_ON_OPEN,
            ATTR_RECALL_ON_DATA_ACCESS,
        ] {
            assert!(!readable_here(attrs | 0x20), "{attrs:#x}");
        }
    }
}
