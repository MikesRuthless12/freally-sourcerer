//! Snapshots (Build 9, TASK-051): a search's results kept as they are now,
//! to see later what changed.
//!
//! A snapshot keeps the search it was taken from and each file it found:
//! the path, the size and the modified time. **Compare with now** runs the
//! same search again and says what was added, what is gone and what changed
//! (a different size or modified time) ([`compare`]); `snapshot:"name"`
//! finds the files it holds that still exist.
//!
//! Kept beside the index, in `snapshots/`, never sent anywhere: a snapshot is
//! a list of a person's files. Each is two files, named by its name: the
//! list (`<id>.files.json`) written first, then a small header
//! (`<id>.meta.json`) whose presence marks it whole, so the list of
//! snapshots never reads a million files to show their names. Each written
//! whole to a temporary file and renamed over the old.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// The folder beside the index.
pub const DIR_NAME: &str = "snapshots";
/// The most files one snapshot keeps.
pub const MAX_FILES: usize = 1_000_000;
/// The longest snapshot name, in characters.
pub const MAX_NAME_CHARS: usize = 128;

#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    /// What was asked for is not allowed; the message says why.
    #[error("{0}")]
    Invalid(String),
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// One file as the snapshot saw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotFile {
    pub path: String,
    pub size: u64,
    pub mtime_ns: i64,
}

/// What a snapshot is, without its files: what the list shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub name: String,
    /// The search it was taken from, and the kinds it was narrowed to.
    pub source: String,
    #[serde(default)]
    pub filter: String,
    /// When it was taken, milliseconds since the epoch.
    pub taken_ms: i64,
    pub count: usize,
    /// The search exactly as it was asked (its match options too), so
    /// Compare with Now asks the same (Build 9's review). Empty in a
    /// snapshot kept before: its words and kinds are asked again.
    #[serde(default)]
    pub request: serde_json::Value,
}

/// What changed between a snapshot and now, each list sorted by path.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comparison {
    pub added: Vec<SnapshotFile>,
    pub gone: Vec<SnapshotFile>,
    /// As they are now.
    pub changed: Vec<SnapshotFile>,
}

/// What changed from `then` to `now`, by path: added, gone, and changed in
/// size or modified time.
pub fn compare(then: &[SnapshotFile], now: &[SnapshotFile]) -> Comparison {
    let before: HashMap<&str, &SnapshotFile> = then.iter().map(|f| (f.path.as_str(), f)).collect();
    let after: HashSet<&str> = now.iter().map(|f| f.path.as_str()).collect();
    let mut out = Comparison::default();
    for f in now {
        match before.get(f.path.as_str()) {
            None => out.added.push(f.clone()),
            Some(old) if old.size != f.size || old.mtime_ns != f.mtime_ns => {
                out.changed.push(f.clone())
            }
            Some(_) => {}
        }
    }
    out.gone = then
        .iter()
        .filter(|f| !after.contains(f.path.as_str()))
        .cloned()
        .collect();
    for list in [&mut out.added, &mut out.gone, &mut out.changed] {
        list.sort_by(|a, b| a.path.cmp(&b.path));
    }
    out
}

/// The paths each snapshot a search names holds, by its name in lower case.
pub type SnapshotPaths = HashMap<String, Arc<HashSet<String>>>;

/// A snapshot's list as `snapshot:` read it, with its file's time then.
type HeldList = (std::time::SystemTime, Arc<HashSet<String>>);

/// The snapshots kept beside one index.
pub struct SnapshotStore {
    dir: PathBuf,
    /// The lists `snapshot:` has read, by snapshot id, with their file's
    /// time: read again only when the snapshot is kept again (Build 9's
    /// review: the box searches as you type, and a list can be a million
    /// paths).
    held: parking_lot::Mutex<HashMap<String, HeldList>>,
}

impl SnapshotStore {
    /// The store in `dir`; the folder is made when the first is kept.
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
            held: parking_lot::Mutex::new(HashMap::new()),
        }
    }

    /// Keep `files` under `info.name`, over one of the same name (in any
    /// case). The name follows a collection's rules; at most [`MAX_FILES`].
    pub fn save(
        &self,
        info: &SnapshotInfo,
        files: &[SnapshotFile],
    ) -> Result<SnapshotInfo, SnapshotError> {
        let name = crate::annotations::label(&info.name, "snapshot name", MAX_NAME_CHARS)
            .map_err(|e| SnapshotError::Invalid(e.to_string()))?;
        if files.len() > MAX_FILES {
            return Err(SnapshotError::Invalid(format!(
                "a snapshot keeps at most {MAX_FILES} files; this search found more"
            )));
        }
        let info = SnapshotInfo {
            name,
            count: files.len(),
            ..info.clone()
        };
        std::fs::create_dir_all(&self.dir).map_err(|source| SnapshotError::Io {
            path: self.dir.clone(),
            source,
        })?;
        let id = id_of(&info.name);
        // The list first: the header's presence says the list is whole.
        write_whole(&self.dir.join(format!("{id}.files.json")), &files)?;
        write_whole(&self.dir.join(format!("{id}.meta.json")), &info)?;
        Ok(info)
    }

    /// Every snapshot kept, by name; one that cannot be read is left out.
    pub fn list(&self) -> Vec<SnapshotInfo> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut out: Vec<SnapshotInfo> = entries
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".meta.json"))
            .filter_map(|e| serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok())
            .collect();
        out.sort_by_key(|i| i.name.to_lowercase());
        out
    }

    /// The snapshot named `name` (in any case), and its files.
    pub fn load(&self, name: &str) -> Option<(SnapshotInfo, Vec<SnapshotFile>)> {
        let id = id_of(name.trim());
        let info =
            serde_json::from_slice(&std::fs::read(self.dir.join(format!("{id}.meta.json"))).ok()?)
                .ok()?;
        let files =
            serde_json::from_slice(&std::fs::read(self.dir.join(format!("{id}.files.json"))).ok()?)
                .ok()?;
        Some((info, files))
    }

    /// Take a snapshot away: whether there was one of that name.
    pub fn delete(&self, name: &str) -> Result<bool, SnapshotError> {
        let id = id_of(name.trim());
        let meta = self.dir.join(format!("{id}.meta.json"));
        if !meta.exists() {
            return Ok(false);
        }
        // The header first: without it the snapshot is gone, whatever
        // happens to the list after.
        for path in [meta, self.dir.join(format!("{id}.files.json"))] {
            if let Err(source) = std::fs::remove_file(&path) {
                if source.kind() != std::io::ErrorKind::NotFound {
                    return Err(SnapshotError::Io { path, source });
                }
            }
        }
        Ok(true)
    }

    /// The paths each named snapshot holds, by its name in lower case, for
    /// `snapshot:` (a name with no snapshot holds nothing).
    pub fn paths_of<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> SnapshotPaths {
        names
            .into_iter()
            .map(|name| {
                let id = id_of(name.trim());
                let list = self.dir.join(format!("{id}.files.json"));
                let paths = match std::fs::metadata(&list).and_then(|m| m.modified()) {
                    Ok(at) => {
                        let read = self
                            .held
                            .lock()
                            .get(&id)
                            .filter(|(when, _)| *when == at)
                            .map(|(_, p)| Arc::clone(p));
                        read.unwrap_or_else(|| {
                            let fresh: Arc<HashSet<String>> = Arc::new(
                                self.load(name)
                                    .map(|(_, files)| files.into_iter().map(|f| f.path).collect())
                                    .unwrap_or_default(),
                            );
                            self.held.lock().insert(id, (at, Arc::clone(&fresh)));
                            fresh
                        })
                    }
                    Err(_) => {
                        self.held.lock().remove(&id);
                        Arc::default()
                    }
                };
                (name.trim().to_lowercase(), paths)
            })
            .collect()
    }
}

/// A file name for a snapshot name: its lower case, hashed, so any name a
/// person types is a safe file name and the same name in another case is
/// the same snapshot.
pub(crate) fn id_of(name: &str) -> String {
    blake3::hash(name.to_lowercase().as_bytes()).to_hex()[..32].to_string()
}

fn write_whole<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), SnapshotError> {
    write_whole_io(path, value).map_err(|source| SnapshotError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// `value` as JSON, written whole to a temporary file and renamed over
/// `path`, so an interrupted write never leaves half of one (snapshots and
/// monitors).
pub(crate) fn write_whole_io<T: Serialize + ?Sized>(path: &Path, value: &T) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, size: u64, mtime_ns: i64) -> SnapshotFile {
        SnapshotFile {
            path: path.into(),
            size,
            mtime_ns,
        }
    }

    fn info(name: &str) -> SnapshotInfo {
        SnapshotInfo {
            name: name.into(),
            source: "ext:pdf".into(),
            filter: String::new(),
            taken_ms: 1,
            count: 0,
            request: serde_json::Value::Null,
        }
    }

    #[test]
    fn compare_says_what_was_added_what_is_gone_and_what_changed() {
        let then = [
            file("a", 1, 1),
            file("b", 2, 2),
            file("c", 3, 3),
            file("d", 4, 4),
        ];
        let now = [
            file("a", 1, 1),
            file("b", 9, 2),
            file("c", 3, 7),
            file("e", 5, 5),
        ];
        let c = compare(&then, &now);
        assert_eq!(c.added, [file("e", 5, 5)]);
        assert_eq!(c.gone, [file("d", 4, 4)]);
        assert_eq!(c.changed, [file("b", 9, 2), file("c", 3, 7)]);
        assert_eq!(compare(&now, &now), Comparison::default());
    }

    #[test]
    fn a_snapshot_is_kept_listed_loaded_and_deleted_by_name_in_any_case() {
        let d = tempfile::tempdir().unwrap();
        let store = SnapshotStore::new(&d.path().join(DIR_NAME));
        assert!(store.list().is_empty());
        let files = [file(r"C:\a.pdf", 1, 1), file(r"C:\b.pdf", 2, 2)];
        let kept = store.save(&info("  Taxes 2026 "), &files).unwrap();
        assert_eq!((kept.name.as_str(), kept.count), ("Taxes 2026", 2));
        assert_eq!(store.list(), std::slice::from_ref(&kept));
        let (again, back) = store.load("taxes 2026").unwrap();
        assert_eq!((again, back.as_slice()), (kept, files.as_slice()));
        let held = store.paths_of(["TAXES 2026", "none"]);
        assert_eq!(held["taxes 2026"].len(), 2);
        assert!(held["none"].is_empty());
        assert!(store.delete("TAXES 2026").unwrap());
        assert!(!store.delete("taxes 2026").unwrap());
        assert!(store.list().is_empty() && store.load("taxes 2026").is_none());
        assert!(
            !d.path()
                .join(DIR_NAME)
                .read_dir()
                .unwrap()
                .any(|e| { e.unwrap().file_name().to_string_lossy().ends_with(".tmp") })
        );
    }

    #[test]
    fn a_name_follows_a_collection_s_rules_and_the_size_is_bounded() {
        let d = tempfile::tempdir().unwrap();
        let store = SnapshotStore::new(d.path());
        for bad in ["", "   ", "a\"b", "line\nbreak"] {
            assert!(
                matches!(store.save(&info(bad), &[]), Err(SnapshotError::Invalid(_))),
                "{bad:?}"
            );
        }
        let too_many = vec![file("x", 0, 0); MAX_FILES + 1];
        assert!(matches!(
            store.save(&info("big"), &too_many),
            Err(SnapshotError::Invalid(_))
        ));
        assert!(store.list().is_empty());
    }

    /// Found by Build 9's review: `snapshot:` read the snapshot's whole list
    /// on every search, and the box searches as you type. It is read once,
    /// and again only when the snapshot is kept again.
    #[test]
    fn a_snapshot_s_list_is_read_once_until_it_is_kept_again() {
        let d = tempfile::tempdir().unwrap();
        let store = SnapshotStore::new(d.path());
        store.save(&info("before"), &[file("a", 1, 1)]).unwrap();
        assert_eq!(store.paths_of(["before"])["before"].len(), 1);
        // Its list emptied behind its back, the file's time kept as it was:
        // the list read before is what answers (a store that read again
        // would find nothing).
        let list = d.path().join(format!("{}.files.json", id_of("before")));
        let when = std::fs::metadata(&list).unwrap().modified().unwrap();
        std::fs::write(&list, b"[]").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&list)
            .unwrap()
            .set_modified(when)
            .unwrap();
        assert_eq!(store.paths_of(["before"])["before"].len(), 1);
        // Kept again with other files: read again.
        store
            .save(&info("before"), &[file("a", 1, 1), file("b", 2, 2)])
            .unwrap();
        assert_eq!(store.paths_of(["BEFORE"])["before"].len(), 2);
        assert!(store.delete("before").unwrap());
        assert!(store.paths_of(["before"])["before"].is_empty());
    }

    #[test]
    fn a_header_without_its_list_is_not_a_snapshot_to_load() {
        let d = tempfile::tempdir().unwrap();
        let store = SnapshotStore::new(d.path());
        store.save(&info("half"), &[file("a", 1, 1)]).unwrap();
        std::fs::remove_file(d.path().join(format!("{}.files.json", id_of("half")))).unwrap();
        assert!(store.load("half").is_none());
    }
}
