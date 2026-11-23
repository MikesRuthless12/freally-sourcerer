//! Build 10 (TASK-056): File › New Search Window. Another window of the app, its own search and
//! results over the same index, built from the first window's own config (the title bar
//! Sourcerer draws, its sizes) and, for a portable copy, with its webview's folder in `Data/`, as
//! the first window's is. Each closes on its own; when the first window goes, they go with it, so
//! the app still ends with its first window.

use std::sync::atomic::{AtomicU32, Ordering};

use tauri::{AppHandle, Manager, Runtime};

/// The label of every search window: this, then a number (`search-1`, `search-2`, …). The
/// capability (`capabilities/default.json`) lets `search-*` call what the first window calls, and
/// the page reads its role from it (`window_role.ts`).
pub const SEARCH_WINDOW_PREFIX: &str = "search-";

static OPENED: AtomicU32 = AtomicU32::new(0);

/// The label of the `n`th search window.
fn label_of(n: u32) -> String {
    format!("{SEARCH_WINDOW_PREFIX}{n}")
}

/// Opens a new search window, shown and in front, and answers its label.
///
/// ⛔ Async: on Windows a webview built inside a synchronous command deadlocks WebView2 (Tauri's
/// known issue). Found 2026-11-23 by the app leg's `@new-window`: the window opened on
/// `about:blank` and never loaded, and the app stopped answering.
#[tauri::command]
pub async fn window_new_search<R: Runtime>(app: AppHandle<R>) -> Result<String, String> {
    let mut config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or("tauri.conf.json has no window")?;
    config.label = label_of(OPENED.fetch_add(1, Ordering::Relaxed) + 1);
    let mut builder = tauri::WebviewWindowBuilder::from_config(&app, &config)
        .map_err(|e| e.to_string())?
        .visible(true)
        .focused(true);
    if let Some(data) = freally_rpc::portable::data_dir() {
        builder = builder.data_directory(data.join("webview"));
    }
    builder.build().map_err(|e| e.to_string())?;
    Ok(config.label)
}

/// The first window has gone: every search window goes with it, so the app ends as it always has.
pub fn close_with_the_first<R: Runtime>(app: &AppHandle<R>) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(SEARCH_WINDOW_PREFIX) {
            let _ = window.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_windows_are_numbered_under_their_prefix() {
        assert_eq!(label_of(1), "search-1");
        assert_eq!(label_of(12), "search-12");
    }

    /// A search window the capability does not name can call nothing: its page would load and
    /// answer no search at all.
    #[test]
    fn the_capability_lets_search_windows_call_what_the_first_window_calls() {
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        let windows: Vec<&str> = capability["windows"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|w| w.as_str())
            .collect();
        assert!(windows.contains(&"main"), "{windows:?}");
        assert!(
            windows.contains(&format!("{SEARCH_WINDOW_PREFIX}*").as_str()),
            "{windows:?}"
        );
    }
}
