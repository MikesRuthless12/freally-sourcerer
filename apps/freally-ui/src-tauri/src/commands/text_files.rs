//! A text file saved or opened where the person picks: Options › Backup's
//! settings and bookmarks bundle, File Lists' new list.
//!
//! As in `file_lists`, **the shell opens the dialog itself**, and the path it
//! writes or reads is one it watched the person pick, never one the page
//! names; the page gives only the text to write, or takes the text read.
//! Found 2026-11-23 by Build 8's app leg: these called the fs plugin, which
//! the app's capability never allowed, so on the release app each said
//! "not allowed by ACL" and did nothing.

use std::path::Path;

use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use super::file_lists::picked;

/// Refuse to open a file larger than this: a settings file or a bookmarks
/// bundle is a few kilobytes, and the whole text goes to the page.
const MAX_OPEN_BYTES: u64 = 16 * 1024 * 1024;

/// Ask where to save, then write `contents` there. The path written, or
/// `None` for Cancel.
#[tauri::command]
pub async fn text_file_save(
    app: AppHandle,
    contents: String,
    file_name: String,
    filter: String,
    extensions: Vec<String>,
) -> Result<Option<String>, String> {
    let extensions: Vec<&str> = extensions.iter().map(String::as_str).collect();
    let dialog = app
        .dialog()
        .file()
        .set_file_name(file_name)
        .add_filter(filter, &extensions);
    // Safe to block: an `async` command runs off the main thread.
    let Some(target) = picked(move || dialog.blocking_save_file())? else {
        return Ok(None);
    };
    std::fs::write(&target, contents).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(Some(target.to_string_lossy().into_owned()))
}

/// Ask for a file, then read it. Its text, or `None` for Cancel.
#[tauri::command]
pub async fn text_file_open(
    app: AppHandle,
    filter: String,
    extensions: Vec<String>,
) -> Result<Option<String>, String> {
    let extensions: Vec<&str> = extensions.iter().map(String::as_str).collect();
    let dialog = app.dialog().file().add_filter(filter, &extensions);
    let Some(source) = picked(move || dialog.blocking_pick_file())? else {
        return Ok(None);
    };
    read_text(&source).map(Some)
}

/// The text of a picked file, refused when it is larger than any file these
/// dialogs are for.
fn read_text(path: &Path) -> Result<String, String> {
    let at = |e: std::io::Error| format!("{}: {e}", path.display());
    let len = std::fs::metadata(path).map_err(at)?.len();
    if len > MAX_OPEN_BYTES {
        return Err(format!(
            "{} is {len} bytes, larger than a settings file or a bookmarks bundle can be",
            path.display()
        ));
    }
    std::fs::read_to_string(path).map_err(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_file_is_read_whole() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("freally-settings.toml");
        std::fs::write(&file, r#"{"theme":"light"}"#).unwrap();
        assert_eq!(read_text(&file).unwrap(), r#"{"theme":"light"}"#);
    }

    #[test]
    fn a_file_larger_than_any_backup_is_refused_unread() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("huge.json");
        let f = std::fs::File::create(&file).unwrap();
        f.set_len(MAX_OPEN_BYTES + 1).unwrap();
        let refused = read_text(&file).unwrap_err();
        assert!(refused.contains("larger than"), "{refused}");
    }
}
