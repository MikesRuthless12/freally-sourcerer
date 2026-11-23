//! Monitors (Build 9, TASK-052): a search the app keeps watching.
//!
//! A monitor keeps its search and the files it had already seen; what the
//! search finds now that it had not seen is new (a file that appeared, or
//! was renamed into a match). Opening one lists them and marks them seen.
//! The indexer answers from the index the journal keeps current, never from
//! the disk, and only when the index has changed (`Index::generation`).
//!
//! Kept beside the index: the names and searches in `monitors.json`, what
//! each has seen in `monitors/` (one file each), every file written whole to
//! a temporary file and renamed over the old. Never sent anywhere.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

/// The file beside the index.
pub const FILE_NAME: &str = "monitors.json";
/// The folder beside it that holds what each monitor has seen.
pub const DIR_NAME: &str = "monitors";
/// The most monitors kept.
pub const MAX_MONITORS: usize = 32;
/// The most files one monitor remembers having seen: a search that finds
/// more is too wide to watch.
pub const MAX_SEEN: usize = 100_000;
/// The longest monitor name, in characters.
pub const MAX_NAME_CHARS: usize = 128;

#[derive(Debug, thiserror::Error)]
pub enum MonitorError {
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

/// A monitor without the files it has seen: what the list shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub name: String,
    pub source: String,
    #[serde(default)]
    pub filter: String,
    /// The search exactly as it was asked (its match options too), so its
    /// count asks the same (Build 9's review).
    #[serde(default)]
    pub request: serde_json::Value,
}

/// The monitors kept beside one index: their names and searches in one
/// small file, what each has seen in a file of its own (`monitors/`), read
/// only when that monitor is counted or opened (Build 9's review: in the one
/// file, 32 monitors of 100,000 files each were some 300 MB held in memory
/// and rewritten whenever any one was opened).
pub struct MonitorStore {
    path: PathBuf,
    dir: PathBuf,
    list: Mutex<Vec<MonitorInfo>>,
}

impl MonitorStore {
    /// The store at `path`, its seen files in [`DIR_NAME`] beside it; a list
    /// that cannot be read is no monitors (written again at the next change).
    pub fn open(path: &Path) -> Self {
        let list = std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path: path.to_path_buf(),
            dir: path.parent().unwrap_or(Path::new(".")).join(DIR_NAME),
            list: Mutex::new(list),
        }
    }

    /// Every monitor, by name.
    pub fn list(&self) -> Vec<MonitorInfo> {
        let mut out = self.list.lock().clone();
        out.sort_by_key(|i| i.name.to_lowercase());
        out
    }

    /// Watch `info`'s search, having seen `seen` (what it finds now), over a
    /// monitor of the same name in any case.
    pub fn add(&self, info: &MonitorInfo, seen: Vec<String>) -> Result<MonitorInfo, MonitorError> {
        let name = crate::annotations::label(&info.name, "monitor name", MAX_NAME_CHARS)
            .map_err(|e| MonitorError::Invalid(e.to_string()))?;
        if seen.len() > MAX_SEEN {
            return Err(MonitorError::Invalid(format!(
                "a monitor watches a search of at most {MAX_SEEN} files; this one finds more"
            )));
        }
        let info = MonitorInfo {
            name,
            ..info.clone()
        };
        let mut list = self.list.lock();
        let mut next = list.clone();
        next.retain(|m| !m.name.eq_ignore_ascii_case(&info.name));
        if next.len() >= MAX_MONITORS {
            return Err(MonitorError::Invalid(format!(
                "at most {MAX_MONITORS} monitors are kept"
            )));
        }
        next.push(info.clone());
        // What it has seen first: the list naming it says it is whole.
        self.write_seen(&info.name, &seen)?;
        self.write(&self.path, &next)?;
        *list = next;
        Ok(info)
    }

    /// The monitor named `name` (in any case), and what it has seen (none,
    /// should its file be missing: everything it finds is then new).
    pub fn get(&self, name: &str) -> Option<(MonitorInfo, HashSet<String>)> {
        let info = self
            .list
            .lock()
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name.trim()))
            .cloned()?;
        let seen = std::fs::read(self.seen_path(&info.name))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Vec<String>>(&bytes).ok())
            .unwrap_or_default()
            .into_iter()
            .collect();
        Some((info, seen))
    }

    /// Mark `seen` as what the monitor has seen (it was opened).
    pub fn set_seen(&self, name: &str, seen: Vec<String>) -> Result<bool, MonitorError> {
        let Some(info) = self
            .list
            .lock()
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name.trim()))
            .cloned()
        else {
            return Ok(false);
        };
        let seen: Vec<String> = seen.into_iter().take(MAX_SEEN).collect();
        self.write_seen(&info.name, &seen)?;
        Ok(true)
    }

    /// Stop watching: whether there was a monitor of that name.
    pub fn remove(&self, name: &str) -> Result<bool, MonitorError> {
        let mut list = self.list.lock();
        let Some(gone) = list
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name.trim()))
            .cloned()
        else {
            return Ok(false);
        };
        let next: Vec<MonitorInfo> = list.iter().filter(|m| **m != gone).cloned().collect();
        self.write(&self.path, &next)?;
        *list = next;
        let seen = self.seen_path(&gone.name);
        if let Err(source) = std::fs::remove_file(&seen) {
            if source.kind() != std::io::ErrorKind::NotFound {
                return Err(MonitorError::Io { path: seen, source });
            }
        }
        Ok(true)
    }

    fn seen_path(&self, name: &str) -> PathBuf {
        self.dir
            .join(format!("{}.seen.json", crate::snapshots::id_of(name)))
    }

    fn write_seen(&self, name: &str, seen: &[String]) -> Result<(), MonitorError> {
        std::fs::create_dir_all(&self.dir).map_err(|source| MonitorError::Io {
            path: self.dir.clone(),
            source,
        })?;
        self.write(&self.seen_path(name), seen)
    }

    fn write<T: Serialize + ?Sized>(&self, path: &Path, value: &T) -> Result<(), MonitorError> {
        crate::snapshots::write_whole_io(path, value).map_err(|source| MonitorError::Io {
            path: path.to_path_buf(),
            source,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Found by Build 9's review: each monitor's seen files (up to 100,000)
    /// sat in the one shared file and in memory, so 32 monitors meant some
    /// 300 MB held and rewritten whenever any one was opened. Each monitor's
    /// are kept apart now, read only when that monitor is asked about.
    #[test]
    fn what_a_monitor_has_seen_is_kept_apart_from_the_list() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join(FILE_NAME);
        let store = MonitorStore::open(&path);
        store
            .add(&info("Invoices"), vec!["C:/inbox/march-seen.pdf".into()])
            .unwrap();
        store
            .add(&info("Photos"), vec!["C:/photos/one.jpg".into()])
            .unwrap();
        let shared = std::fs::read_to_string(&path).unwrap();
        assert!(!shared.contains("march-seen.pdf"), "{shared}");
        store
            .set_seen("photos", vec!["C:/photos/two.jpg".into()])
            .unwrap();
        let again = MonitorStore::open(&path);
        assert!(
            again
                .get("invoices")
                .unwrap()
                .1
                .contains("C:/inbox/march-seen.pdf")
        );
        assert!(again.get("photos").unwrap().1.contains("C:/photos/two.jpg"));
        assert!(again.remove("photos").unwrap());
        assert_eq!(
            std::fs::read_dir(d.path().join(DIR_NAME)).unwrap().count(),
            1,
            "a removed monitor's seen files go with it"
        );
    }

    fn info(name: &str) -> MonitorInfo {
        MonitorInfo {
            name: name.into(),
            source: "ext:pdf".into(),
            filter: String::new(),
            request: serde_json::Value::Null,
        }
    }

    #[test]
    fn a_monitor_is_kept_seen_and_removed_by_name_in_any_case() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join(FILE_NAME);
        let store = MonitorStore::open(&path);
        assert!(store.list().is_empty());
        store.add(&info(" Invoices "), vec!["a".into()]).unwrap();
        assert_eq!(store.list(), [info("Invoices")]);
        let (_, seen) = store.get("invoices").unwrap();
        assert!(seen.contains("a"));
        assert!(
            store
                .set_seen("INVOICES", vec!["a".into(), "b".into()])
                .unwrap()
        );
        // Kept: a store opened again reads what was written.
        let again = MonitorStore::open(&path);
        assert_eq!(again.get("Invoices").unwrap().1.len(), 2);
        assert!(again.remove("invoices").unwrap());
        assert!(!again.remove("invoices").unwrap());
        assert!(MonitorStore::open(&path).list().is_empty());
        assert!(!d.path().join("monitors.json.tmp").exists());
    }

    #[test]
    fn a_monitor_of_the_same_name_is_replaced_and_the_count_is_bounded() {
        let d = tempfile::tempdir().unwrap();
        let store = MonitorStore::open(&d.path().join(FILE_NAME));
        for i in 0..MAX_MONITORS {
            store.add(&info(&format!("m{i}")), Vec::new()).unwrap();
        }
        // The same name again replaces it, past the bound or not.
        store.add(&info("M0"), Vec::new()).unwrap();
        assert_eq!(store.list().len(), MAX_MONITORS);
        assert!(matches!(
            store.add(&info("one more"), Vec::new()),
            Err(MonitorError::Invalid(_))
        ));
        let wide = vec![String::new(); MAX_SEEN + 1];
        assert!(matches!(
            store.add(&info("m1"), wide),
            Err(MonitorError::Invalid(_))
        ));
        for bad in ["", "a\"b"] {
            assert!(
                matches!(
                    store.add(&info(bad), Vec::new()),
                    Err(MonitorError::Invalid(_))
                ),
                "{bad:?}"
            );
        }
    }
}
