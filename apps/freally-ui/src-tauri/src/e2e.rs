//! The app leg's test doors (`scripts/e2e-app.mjs`; Build 4, TASK-005) —
//! only in a build with the `e2e` feature. The leg builds the release app
//! with it to drive, then again without it, and refuses a shipped binary
//! that carries [`MARK`].
//!
//! - every command the app handled during the run (`e2e_commands`), so the
//!   leg can name a command no test drove;
//! - everything it would have opened outside its window (e2e_opened): a
//!   file, a folder, a page — noted, never opened on the owner's screen;
//! - every fault the app made and every panic it survived (`e2e_faults`),
//!   whether or not this build can sign a report: the guard asks after every
//!   test, and anything new fails it, naming the fault and where;
//! - whether the app's window is shown (`e2e_main_shown`): the intro first.

use std::collections::{BTreeSet, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A sentence only this module holds: the leg looks for it in each binary.
pub const MARK: &str = "the app leg's own door, never in a shipped build";

static HANDLED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
static FAULTS: Mutex<Vec<SeenFault>> = Mutex::new(Vec::new());
static OPENED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static DIALOGS: Mutex<VecDeque<serde_json::Value>> = Mutex::new(VecDeque::new());

fn locked<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A fault the app made, as the leg's guard reads it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SeenFault {
    pub error_type: String,
    pub shown: String,
    pub at: String,
}

/// A command the app handled.
pub fn handled(command: &str) {
    locked(&HANDLED).insert(command.to_owned());
}

/// A fault the app made, or a panic it survived. ⚠ Called from the panic
/// hook too: it never panics, and never waits on a lock another thread
/// holds.
pub fn saw(error_type: &str, shown: &str, at: &str) {
    let Ok(mut faults) = FAULTS.try_lock() else {
        return;
    };
    faults.push(SeenFault {
        error_type: error_type.to_owned(),
        shown: shown.to_owned(),
        at: at.to_owned(),
    });
}

/// Something the app would have opened outside its window — a file in its
/// own app, a folder in Explorer, a report page in the browser: noted for the
/// leg, never opened on the owner's screen.
pub fn opened(what: &str) {
    locked(&OPENED).push(what.to_owned());
}

/// The answer the next native dialog the backend would open gives, as the
/// leg queued it (`e2e_answer_dialog`): a path or `null` for a file dialog
/// (`null` is Cancel), `true` or `false` for a question. A dialog asked with
/// nothing queued is the leg's error, never a window on the owner's screen.
pub fn dialog_answer() -> Result<serde_json::Value, String> {
    locked(&DIALOGS)
        .pop_front()
        .ok_or_else(|| "the app leg queued no answer for this dialog".to_owned())
}

#[tauri::command]
pub fn e2e_answer_dialog(answer: serde_json::Value) {
    locked(&DIALOGS).push_back(answer);
}

#[tauri::command]
pub fn e2e_opened() -> Vec<String> {
    locked(&OPENED).clone()
}

#[tauri::command]
pub fn e2e_commands() -> Vec<String> {
    locked(&HANDLED).iter().cloned().collect()
}

#[tauri::command]
pub fn e2e_faults() -> Vec<SeenFault> {
    locked(&FAULTS).clone()
}

#[tauri::command]
pub fn e2e_mark() -> &'static str {
    MARK
}

/// Whether the application's window is shown, read from the app: the intro first, then the app
/// (TASK-037A), never guessed from the page.
#[tauri::command]
pub fn e2e_main_shown<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> bool {
    use tauri::Manager;
    app.get_webview_window(crate::splash::MAIN_WINDOW)
        .is_some_and(|window| window.is_visible().unwrap_or(false))
}

/// Build 11 (TASK-061A): the tray icon's menu words while the icon is shown, none while it is
/// not, read from the app (a tray icon is the system's, out of a page's reach).
#[tauri::command]
pub fn e2e_tray<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Option<crate::tray::Labels> {
    crate::tray::shown_with(&app)
}

/// Build 11 (TASK-061A): the tray icon pressed (`click`, `double_click`) or one of its menu's
/// items chosen (`tray.show`, …), through the very handlers the system's events reach.
#[tauri::command]
pub fn e2e_tray_press<R: tauri::Runtime>(app: tauri::AppHandle<R>, what: String) {
    match what.as_str() {
        "click" => crate::tray::pressed(&app, crate::tray::Press::Click),
        "double_click" => crate::tray::pressed(&app, crate::tray::Press::DoubleClick),
        item => crate::tray::chosen(&app, item),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_and_a_command_are_kept_for_the_leg() {
        handled("query_run");
        saw("indexer", "the indexer stopped", "src/daemon.rs:1:1");
        assert!(e2e_commands().contains(&"query_run".to_owned()));
        assert!(
            e2e_faults()
                .iter()
                .any(|f| f.shown == "the indexer stopped")
        );
        assert_eq!(e2e_mark(), MARK);
    }
}
