//! The first-run EULA gate (the owner, 2026-11-17: every app's EULA form is
//! Freally File Manager's, from `Freally Bugs/eula-kit`; this is the gate
//! behind it, after File Manager's `eula.rs`).
//!
//! The agreement is the repository's `EULA.md`, embedded at build time, so
//! the text a person accepts is exactly the text this build ships. The
//! window shows nothing else until the current [`EULA_VERSION`] is
//! accepted. Bump the version whenever `EULA.md` changes in a way that
//! needs accepting again: an older acceptance asks again.
//!
//! The acceptance lives in its own small file, `eula.json` beside
//! `settings.json` (in the portable folder when portable), so no settings
//! save, reset or profile load can clear it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::commands::settings::app_data_root;

/// The agreement, embedded from the repository's `EULA.md`.
pub const EULA_TEXT: &str = include_str!("../../../../EULA.md");

/// The agreement's version, date-stamped for a person reading the record.
pub const EULA_VERSION: &str = "2026-11-17";

/// What the window needs to draw and gate on the agreement.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EulaStatus {
    pub version: String,
    pub text: String,
    pub accepted: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    accepted_version: Option<String>,
}

/// The version accepted on record at `path`, if any. A missing or damaged
/// record is no acceptance: the gate shows, it never lets through.
pub fn accepted_version_in(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Record>(&text).ok()?.accepted_version
}

/// Record that the current version is accepted, written to a temporary file
/// and renamed into place, so a crash mid-write leaves the old record whole.
pub fn record_acceptance(path: &Path) -> std::io::Result<()> {
    let record = Record {
        accepted_version: Some(EULA_VERSION.to_string()),
    };
    let json = serde_json::to_string_pretty(&record).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

fn record_path(app: &tauri::AppHandle) -> PathBuf {
    app_data_root(app).join("eula.json")
}

/// The agreement and whether this exact version is accepted.
#[tauri::command]
pub fn eula_status(app: tauri::AppHandle) -> EulaStatus {
    EulaStatus {
        version: EULA_VERSION.to_string(),
        text: EULA_TEXT.to_string(),
        accepted: accepted_version_in(&record_path(&app)).as_deref() == Some(EULA_VERSION),
    }
}

/// Record acceptance of the current version. Persisted before it is
/// reported: if the write fails the gate stays up and says why. Then the
/// indexer may start (see [`wait_until_accepted`]).
#[tauri::command]
pub fn eula_accept(app: tauri::AppHandle) -> Result<(), String> {
    record_acceptance(&record_path(&app)).map_err(|e| e.to_string())?;
    ACCEPTANCE.open();
    Ok(())
}

/// Hold the calling thread until the current version is accepted: at once
/// when it already is on record, else when [`eula_accept`] has saved it.
/// The indexer's boot waits here. It booted beside the form, and read the
/// person's files, before they had agreed (Gemini's review, S-39); Decline
/// quits, so it never starts.
pub fn wait_until_accepted(app: &tauri::AppHandle) {
    if accepted_version_in(&record_path(app)).as_deref() == Some(EULA_VERSION) {
        return;
    }
    ACCEPTANCE.wait();
}

static ACCEPTANCE: Gate = Gate::new();

/// A latch: shut until opened, then open for good.
struct Gate {
    open: std::sync::Mutex<bool>,
    opened: std::sync::Condvar,
}

impl Gate {
    const fn new() -> Self {
        Self {
            open: std::sync::Mutex::new(false),
            opened: std::sync::Condvar::new(),
        }
    }

    fn open(&self) {
        *self.open.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.opened.notify_all();
    }

    fn wait(&self) {
        let mut open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        while !*open {
            open = self.opened.wait(open).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// Decline: quit, recording nothing. The gate's only way out, here where it
/// can be read.
#[tauri::command]
pub fn eula_decline_quit(app: tauri::AppHandle) {
    app.exit(0);
}

#[cfg(test)]
mod gate_tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    /// S-39 (Gemini, 2026-12-01): the indexer booted, and read the person's
    /// files, before they had agreed. Its boot waits on this gate.
    #[test]
    fn the_gate_holds_until_it_is_opened() {
        let gate = Arc::new(Gate::new());
        let waiter = {
            let gate = gate.clone();
            std::thread::spawn(move || gate.wait())
        };
        std::thread::sleep(Duration::from_millis(100));
        assert!(!waiter.is_finished(), "went through before acceptance");
        gate.open();
        let started = std::time::Instant::now();
        while !waiter.is_finished() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(waiter.is_finished(), "still held after acceptance");
        // Opened once, it stays open.
        gate.wait();
    }
}
