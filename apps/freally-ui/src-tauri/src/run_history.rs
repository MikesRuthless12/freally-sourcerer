//! Build 11 (TASK-060): the launcher's run history, what View › Sort by › Run Count and Date Run
//! sort by (*Everything*'s run history). A run is a result opened from the app (Open, Open
//! With); each file's count, and when it last ran, are kept in `run_history.json` beside
//! `settings.json`.
//!
//! The app keeps it, not the indexer: on Windows the installed indexer serves every user of the
//! machine, and what one person opens is theirs alone.
//!
//! Nothing is recorded while Privacy Mode is on or Options › History › Run History is off, as
//! recent searches behave. The indexer keeps those settings and is asked at each run, so a
//! change made in one window holds in every other at once; asked and not answered, nothing is
//! recorded. A run is kept for the days that panel says; its Clear Now forgets every one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::daemon;

/// Told to every window when the history changes, so each sorts by what it is now.
pub const CHANGED: &str = "run-history-changed";

/// The most files kept: past it, the ones run longest ago are forgotten first.
const RUNS_KEPT: usize = 10_000;

const DAY_MS: i64 = 86_400_000;

/// One file's runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub count: u32,
    /// When it last ran, in milliseconds since the Unix epoch.
    pub last_ms: i64,
}

/// Every file's runs, by its path.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunHistory {
    #[serde(default)]
    runs: BTreeMap<String, Run>,
}

impl RunHistory {
    /// The history kept at `path`; none when it is missing or cannot be read.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Written to a file of its own first, then put in place, so a crash mid-write leaves the
    /// last history whole.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&tmp, json)
            .and_then(|()| std::fs::rename(&tmp, path))
            .inspect_err(|_| {
                let _ = std::fs::remove_file(&tmp);
            })
    }

    /// One more run of `file`, at `now_ms`.
    pub fn record(&mut self, file: &str, now_ms: i64) {
        let run = self.runs.entry(file.to_owned()).or_insert(Run {
            count: 0,
            last_ms: now_ms,
        });
        run.count = run.count.saturating_add(1);
        run.last_ms = now_ms;
    }

    /// Forget the runs older than `keep_days`, then all but the [`RUNS_KEPT`] latest.
    pub fn forget_old(&mut self, keep_days: u32, now_ms: i64) {
        let since = now_ms.saturating_sub(i64::from(keep_days).saturating_mul(DAY_MS));
        self.runs.retain(|_, run| run.last_ms >= since);
        if self.runs.len() > RUNS_KEPT {
            let mut latest: Vec<(String, Run)> =
                std::mem::take(&mut self.runs).into_iter().collect();
            latest.sort_by_key(|(_, run)| std::cmp::Reverse(run.last_ms));
            latest.truncate(RUNS_KEPT);
            self.runs = latest.into_iter().collect();
        }
    }

    pub fn runs(&self) -> &BTreeMap<String, Run> {
        &self.runs
    }

    pub fn clear(&mut self) {
        self.runs.clear();
    }
}

/// What Options › History says about runs, as the indexer keeps it (`history.get`).
#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub privacy_mode: bool,
    pub run_history_enabled: bool,
    pub run_history_keep_days: u32,
}

/// The days a run is kept for, when runs may be recorded at all: never in Privacy Mode, never
/// with Run History off, and never when the settings could not be read.
pub fn keeps_runs(rules: Option<&Rules>) -> Option<u32> {
    let rules = rules?;
    (!rules.privacy_mode && rules.run_history_enabled).then_some(rules.run_history_keep_days)
}

/// The history, and the file it is kept in.
pub struct RunHistoryStore {
    path: PathBuf,
    history: Mutex<RunHistory>,
}

impl RunHistoryStore {
    pub fn new(app: &AppHandle) -> Self {
        let path = crate::commands::settings::app_data_root(app).join("run_history.json");
        let history = Mutex::new(RunHistory::load(&path));
        Self { path, history }
    }

    /// Change the history with `change` and keep it.
    fn change(&self, change: impl FnOnce(&mut RunHistory)) {
        let mut history = self.history.lock().unwrap_or_else(|p| p.into_inner());
        change(&mut history);
        if let Err(e) = history.save(&self.path) {
            tracing::warn!("the run history could not be kept: {e}");
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

async fn rules() -> Option<Rules> {
    daemon::ask::<Rules>("history.get", serde_json::Value::Null)
        .await
        .ok()
}

/// A run of `file`, just opened from the app, counted if the history settings let it be.
pub async fn record(app: &AppHandle, file: &str) {
    let Some(keep_days) = keeps_runs(rules().await.as_ref()) else {
        return;
    };
    let now = now_ms();
    app.state::<RunHistoryStore>().change(|history| {
        history.forget_old(keep_days, now);
        history.record(file, now);
    });
    let _ = app.emit(CHANGED, ());
}

/// Every file's runs, for the sort.
#[tauri::command]
pub fn run_history_get(store: State<'_, RunHistoryStore>) -> BTreeMap<String, Run> {
    store
        .history
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .runs()
        .clone()
}

/// Options › History › Clear Now: every run forgotten.
#[tauri::command]
pub fn run_history_clear(app: AppHandle, store: State<'_, RunHistoryStore>) {
    store.change(RunHistory::clear);
    let _ = app.emit(CHANGED, ());
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000_000;

    fn rules(privacy_mode: bool, run_history_enabled: bool) -> Rules {
        Rules {
            privacy_mode,
            run_history_enabled,
            run_history_keep_days: 90,
        }
    }

    #[test]
    fn a_run_counts_once_and_stamps_when() {
        let mut h = RunHistory::default();
        h.record("C:\\tools\\a.exe", NOW - 5);
        h.record("C:\\tools\\a.exe", NOW);
        h.record("C:\\tools\\b.exe", NOW - 1);
        assert_eq!(
            h.runs()["C:\\tools\\a.exe"],
            Run {
                count: 2,
                last_ms: NOW
            }
        );
        assert_eq!(h.runs()["C:\\tools\\b.exe"].count, 1);
    }

    #[test]
    fn privacy_mode_or_run_history_off_records_nothing() {
        assert_eq!(keeps_runs(Some(&rules(false, true))), Some(90));
        assert_eq!(keeps_runs(Some(&rules(true, true))), None, "Privacy Mode");
        assert_eq!(
            keeps_runs(Some(&rules(false, false))),
            None,
            "Run History off"
        );
        assert_eq!(
            keeps_runs(None),
            None,
            "the settings not read: nothing recorded"
        );
    }

    #[test]
    fn a_run_older_than_the_days_kept_is_forgotten() {
        let mut h = RunHistory::default();
        h.record("old", NOW - 31 * DAY_MS);
        h.record("recent", NOW - 29 * DAY_MS);
        h.forget_old(30, NOW);
        assert_eq!(h.runs().keys().collect::<Vec<_>>(), ["recent"]);
    }

    #[test]
    fn past_the_most_kept_the_latest_runs_stay() {
        let mut h = RunHistory::default();
        for i in 0..RUNS_KEPT + 3 {
            h.record(&format!("f{i:05}"), NOW - 1000 + i as i64 / 2);
        }
        h.forget_old(90, NOW);
        assert_eq!(h.runs().len(), RUNS_KEPT);
        assert!(!h.runs().contains_key("f00000"), "run longest ago");
        assert!(h.runs().contains_key(&format!("f{:05}", RUNS_KEPT + 2)));
    }

    #[test]
    fn kept_and_read_back_and_a_damaged_file_is_no_history() {
        let dir = std::env::temp_dir().join(format!("freally-run-history-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("run_history.json");

        assert_eq!(RunHistory::load(&path), RunHistory::default(), "none yet");
        let mut h = RunHistory::default();
        h.record("a", NOW);
        h.save(&path).unwrap();
        assert_eq!(RunHistory::load(&path), h);

        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(RunHistory::load(&path), RunHistory::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clear_forgets_every_run() {
        let mut h = RunHistory::default();
        h.record("a", NOW);
        h.clear();
        assert!(h.runs().is_empty());
    }
}
