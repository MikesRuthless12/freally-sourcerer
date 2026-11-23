//! Monitors (Build 9, TASK-052): a search the app keeps watching.
//!
//! A monitor keeps its search and the files it had already seen; what the
//! search finds now that it had not seen is new (a file that appeared, or
//! was renamed into a match). Opening one lists them and marks them seen.
//! The indexer answers from the index the journal keeps current, never from
//! the disk, and only when the index has changed (`Index::generation`).
//!
//! Kept beside the index in one file, `monitors.json`, written whole to a
//! temporary file and renamed over the old. Never sent anywhere.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

/// The file beside the index.
pub const FILE_NAME: &str = "monitors.json";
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Monitor {
    #[serde(flatten)]
    info: MonitorInfo,
    seen: Vec<String>,
}

/// The monitors kept beside one index.
pub struct MonitorStore {
    path: PathBuf,
    list: Mutex<Vec<Monitor>>,
}

impl MonitorStore {
    /// The store at `path`; a file that cannot be read is no monitors (it
    /// is written again, whole, at the next change).
    pub fn open(path: &Path) -> Self {
        let list = std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path: path.to_path_buf(),
            list: Mutex::new(list),
        }
    }

    /// Every monitor, by name.
    pub fn list(&self) -> Vec<MonitorInfo> {
        let mut out: Vec<MonitorInfo> = self.list.lock().iter().map(|m| m.info.clone()).collect();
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
        next.retain(|m| !m.info.name.eq_ignore_ascii_case(&info.name));
        if next.len() >= MAX_MONITORS {
            return Err(MonitorError::Invalid(format!(
                "at most {MAX_MONITORS} monitors are kept"
            )));
        }
        next.push(Monitor {
            info: info.clone(),
            seen,
        });
        self.write(&next)?;
        *list = next;
        Ok(info)
    }

    /// The monitor named `name` (in any case), and what it has seen.
    pub fn get(&self, name: &str) -> Option<(MonitorInfo, HashSet<String>)> {
        self.list
            .lock()
            .iter()
            .find(|m| m.info.name.eq_ignore_ascii_case(name.trim()))
            .map(|m| (m.info.clone(), m.seen.iter().cloned().collect()))
    }

    /// Mark `seen` as what the monitor has seen (it was opened).
    pub fn set_seen(&self, name: &str, seen: Vec<String>) -> Result<bool, MonitorError> {
        let mut list = self.list.lock();
        let mut next = list.clone();
        let Some(m) = next
            .iter_mut()
            .find(|m| m.info.name.eq_ignore_ascii_case(name.trim()))
        else {
            return Ok(false);
        };
        m.seen = seen.into_iter().take(MAX_SEEN).collect();
        self.write(&next)?;
        *list = next;
        Ok(true)
    }

    /// Stop watching: whether there was a monitor of that name.
    pub fn remove(&self, name: &str) -> Result<bool, MonitorError> {
        let mut list = self.list.lock();
        let mut next = list.clone();
        next.retain(|m| !m.info.name.eq_ignore_ascii_case(name.trim()));
        if next.len() == list.len() {
            return Ok(false);
        }
        self.write(&next)?;
        *list = next;
        Ok(true)
    }

    fn write(&self, list: &[Monitor]) -> Result<(), MonitorError> {
        let io = |source| MonitorError::Io {
            path: self.path.clone(),
            source,
        };
        let bytes = serde_json::to_vec(list).map_err(|e| io(std::io::Error::other(e)))?;
        let tmp = self.path.with_extension("json.tmp");
        {
            let mut f = std::fs::File::create(&tmp).map_err(io)?;
            f.write_all(&bytes).map_err(io)?;
            f.sync_all().map_err(io)?;
        }
        std::fs::rename(&tmp, &self.path).map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str) -> MonitorInfo {
        MonitorInfo {
            name: name.into(),
            source: "ext:pdf".into(),
            filter: String::new(),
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
