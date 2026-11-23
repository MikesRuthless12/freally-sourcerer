//! The Freally intro (the owner, 2026-11-17: *"i want all my apps to have the same type of intro
//! to start the app as Oscillate does … it will be a "Freally" staple"*): a transparent, frameless
//! window centred on the screen, nothing else in it, playing Sourcerer's own scene and trap beat
//! from the fleet's intro engine (`src/intro-kit/`, synced from `Freally Bugs/intro-kit`). The
//! application's window starts hidden and appears behind it when it ends. The window takes no
//! mouse: clicks go through it to the apps beneath, the system's pointer over it (2026-11-22).
//!
//! After Freally Oscillate's (`src-tauri/src/main.rs`: `open_splash`, `splash_finished`,
//! `SPLASH_MS`): the page hands over when its animation ends, and a watchdog hands over if the
//! page never does, so the application always appears.
//!
//! *Skip the splash screen* (Settings ▸ General ▸ UI) is honoured only once the intro has played
//! all the way through. That record is its own file, `splash.json` beside `settings.json`: the
//! window saves its whole settings object, and a stale copy would otherwise wipe it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow};

use crate::commands::settings::{SettingsStore, app_data_root};

/// The label of the application's window (tauri.conf.json's).
pub const MAIN_WINDOW: &str = "main";

/// The transparent window the intro plays in.
pub const SPLASH_WINDOW: &str = "splash";

/// The intro, plus its fade. ⛔ Must match `PLAY_MS + LEAVE_MS` in `src/splash/Splash.svelte`
/// (`splash_window.test.ts` fails the build if they part): 8127 ms is the scene's own length (a
/// 520 ms lead-in, four bars and the last downbeat's ring at 140 BPM, `music.json`).
pub const SPLASH_MS: u64 = 8127 + 420;

/// How long past the intro the watchdog waits before it hands over itself: a page that threw,
/// a missing asset or a webview that never started must not leave the app without a window.
pub const SPLASH_GRACE_MS: u64 = 4000;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    seen: bool,
}

/// Whether the intro has played all the way through on this install.
pub fn seen_in(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Record>(&text).ok())
        .is_some_and(|record| record.seen)
}

/// Record that the intro has played through, written aside and renamed into place.
pub fn record_seen(path: &Path) -> std::io::Result<()> {
    let json =
        serde_json::to_string_pretty(&Record { seen: true }).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

/// Whether the intro plays: always until it has played through once; after that, unless the
/// person has chosen to skip it.
pub fn plays(seen: bool, skip: bool) -> bool {
    !(seen && skip)
}

fn record_path(app: &tauri::AppHandle) -> PathBuf {
    app_data_root(app).join("splash.json")
}

fn skip_chosen(app: &tauri::AppHandle) -> bool {
    app.try_state::<SettingsStore>().is_some_and(|store| {
        store
            .state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .extras
            .get("skip_splash")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    })
}

/// Opens the intro's window if it plays, arming the watchdog. `false` when it does not play (or
/// cannot open), in which case the caller shows the application at once.
///
/// ⚠ Not on macOS: a transparent window there needs Tauri's private macOS API, which this app
/// does not take; the Mac opens straight onto the app.
pub fn open(app: &tauri::AppHandle) -> bool {
    if cfg!(target_os = "macos") || !plays(seen_in(&record_path(app)), skip_chosen(app)) {
        return false;
    }
    // ⛔ No browser arguments of its own: every webview of the app shares one WebView2
    // environment, and Tauri's defaults are what keep SmartScreen's lookups off and let the intro
    // sound without a click (`--autoplay-policy=no-user-gesture-required`).
    let mut builder = tauri::WebviewWindowBuilder::new(
        app,
        SPLASH_WINDOW,
        tauri::WebviewUrl::App("splash.html".into()),
    )
    .title("Freally Sourcerer")
    .decorations(false)
    .transparent(true)
    .skip_taskbar(true)
    .always_on_top(true)
    .resizable(false)
    .shadow(false)
    .focused(false)
    .focusable(false)
    .visible(true);
    // A portable copy keeps its webview's folder in `Data/`, as the main window does.
    if let Some(data) = freally_rpc::portable::data_dir() {
        builder = builder.data_directory(data.join("webview"));
    }
    let Ok(window) = builder.build() else {
        return false;
    };
    // ⛔ The intro takes no mouse (the owner, 2026-11-22: *"ensure that the mouse cursor doesn't
    // change to the circle with the dot during the intro and that I can still click on other apps
    // while the intro is going"*): every click and move goes through to whatever is beneath it,
    // and the pointer over it is that window's own. A window that cannot would hold the whole
    // screen for the intro's length, so it closes and the app opens at once.
    if window.set_ignore_cursor_events(true).is_err() {
        let _ = window.close();
        return false;
    }
    // The whole monitor, so the transparent window has no edge anywhere near the icon.
    if let Some(monitor) = window.primary_monitor().ok().flatten() {
        let size = monitor.size();
        let position = monitor.position();
        let _ = window.set_size(PhysicalSize::new(size.width, size.height));
        let _ = window.set_position(PhysicalPosition::new(position.x, position.y));
    }
    let watchdog = app.clone();
    let _ = std::thread::Builder::new()
        .name("freally-splash-watchdog".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(SPLASH_MS + SPLASH_GRACE_MS));
            let main = watchdog.clone();
            let _ = watchdog.run_on_main_thread(move || hand_over(&main));
        });
    true
}

/// Closes the intro's window if it is still open and shows the application. Idempotent: the page
/// and the watchdog may both call it; the first wins.
pub fn hand_over<R: Runtime>(app: &AppHandle<R>) {
    if let Some(splash) = app.get_webview_window(SPLASH_WINDOW) {
        let _ = splash.close();
    }
    if let Some(window) = app.get_webview_window(MAIN_WINDOW)
        && !window.is_visible().unwrap_or(false)
    {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Brings the application's window forward from a door that does not ask the intro (the global
/// hotkey, a link to the app, the tray icon): during the intro it ends the intro first, then shows
/// the app, never the app behind it (the owner, 2026-11-18: *"it should be the intro, then the app
/// opens"*). A minimized window is restored (Build 11, TASK-061A).
pub fn bring_forward<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    hand_over(app);
    let window = app.get_webview_window(MAIN_WINDOW)?;
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    Some(window)
}

/// The intro has ended: record it if it played all the way through, then hand over.
#[tauri::command]
pub fn splash_finished(app: tauri::AppHandle, played_through: bool) {
    if played_through {
        let _ = record_seen(&record_path(&app));
    }
    hand_over(&app);
}

/// Whether the intro has played through, for Settings (its *Skip* is offered only then).
#[tauri::command]
pub fn splash_seen(app: tauri::AppHandle) -> bool {
    seen_in(&record_path(&app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_plays_until_seen_and_then_unless_skipped() {
        assert!(plays(false, false));
        assert!(
            plays(false, true),
            "the skip is not offered before it has played through"
        );
        assert!(plays(true, false));
        assert!(!plays(true, true));
    }

    #[test]
    fn the_record_is_kept_and_a_damaged_one_is_not_seen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("splash.json");
        assert!(!seen_in(&path));
        record_seen(&path).unwrap();
        assert!(seen_in(&path));
        std::fs::write(&path, b"{ not json").unwrap();
        assert!(!seen_in(&path));
    }
}
