//! Global hotkey registration. Default chord per OS — overridable from
//! Settings. On fire, brings the main window forward and emits a
//! `hotkey:fired` event so the UI can focus the search bar.
//!
//! Build 4 (found 2026-11-17, Live-To-Do record 16): the chord registered
//! was always the built-in one, so the Keyboard setting did nothing, and a
//! chord that could not be had (Windows keeps Win+Space for itself) failed
//! into a log line no one reads. The setting's chord is registered now, at
//! start and whenever it changes, and the outcome is kept for the panel.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// What the last registration did: the chord asked for, and why it could
/// not be had, if it could not.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct HotkeyStatus {
    pub chord: String,
    pub error: Option<String>,
}

static STATUS: Mutex<Option<HotkeyStatus>> = Mutex::new(None);

/// Registers `chord` as the one global hotkey, in place of whatever was.
/// An empty chord means none. The outcome is kept for [`hotkey_status`].
pub fn register<R: Runtime>(app: &AppHandle<R>, chord: &str) -> Result<(), String> {
    let chord = chord.trim();
    let shortcuts = app.global_shortcut();
    let outcome = shortcuts
        .unregister_all()
        .map_err(|e| e.to_string())
        .and_then(|()| {
            if chord.is_empty() {
                return Ok(());
            }
            let app_clone = app.clone();
            let fired = chord.to_string();
            shortcuts
                .on_shortcut(chord, move |_app, _shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if let Some(window) = app_clone.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = window.emit("hotkey:fired", fired.as_str());
                    }
                })
                .map_err(|e| e.to_string())
        });
    *STATUS.lock().unwrap_or_else(|p| p.into_inner()) = Some(HotkeyStatus {
        chord: chord.to_string(),
        error: outcome.as_ref().err().cloned(),
    });
    outcome
}

/// Whether the hotkey in the settings is the one that works.
#[tauri::command]
pub fn hotkey_status() -> HotkeyStatus {
    STATUS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone()
        .unwrap_or_default()
}
