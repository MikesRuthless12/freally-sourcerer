//! File operations. open / reveal / copy_path / copy_name use real OS
//! handlers via Tauri plugins; thumbnail + preview now delegate to the
//! `preview` module which dispatches to OS-native preview hosts on each
//! platform (QuickLook on macOS, Shell preview on Windows, GNOME Sushi
//! / KDE KIO on Linux) and falls back to a text-head + typed-icon
//! response for unsupported types.

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use super::known_paths::{KnownPaths, Provenance};
use crate::preview;
use crate::report;

/// Every file-ops command goes through this gate. Rejects paths the
/// daemon never returned — defense-in-depth against a compromised JS
/// layer (supply-chain on a frontend dep) asking the backend to act on
/// arbitrary filesystem paths.
///
/// ⛔ A search hit the daemon returned, or a path picked in a dialog the
/// backend opened (Gemini's review, S-13). The webview could name any path as
/// "chosen" (`files_whitelist_user_chosen`, gone) and then open it, which runs
/// it, or preview it, which reads it. Every caller acts on a result row
/// (open, reveal, preview, Quick Look, the hover peek, the media player) or
/// on Go To's folder, picked in Rust ([`files_go_to`]).
pub(super) fn verify_readable(path: &str, known: &KnownPaths) -> Result<(), String> {
    known.verify(path, Provenance::QueryHit).map(|_| ())
}

/// Largest payload any command will put on the OS clipboard. Past this,
/// the clipboard stops being the right tool and the OS starts thrashing.
pub const MAX_CLIPBOARD_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PreviewKind {
    Text,
    Image,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewPayload {
    pub kind: PreviewKind,
    pub text: Option<String>,
    pub data_url: Option<String>,
    pub message: Option<String>,
}

#[tauri::command]
pub async fn files_open(
    path: String,
    app: AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    verify_readable(&path, &known)?;
    if !crate::kept_by_the_leg(&format!("open {path}")) {
        app.opener()
            .open_path(&path, None::<&str>)
            .map_err(|e| opener_failed(&path, e))?;
    }
    // Build 11 (TASK-060): a result opened from the app is a run.
    crate::run_history::record(&app, &path).await;
    Ok(())
}

#[tauri::command]
pub async fn files_reveal(
    path: String,
    app: AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    verify_readable(&path, &known)?;
    let parent = std::path::Path::new(&path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| path.clone());
    if crate::kept_by_the_leg(&format!("reveal {path}")) {
        return Ok(());
    }
    app.opener()
        .open_path(&parent, None::<&str>)
        .map_err(|e| opener_failed(&parent, e))
}

/// Options › Logs & Debug › Open log folder: the folder the app writes its
/// log to, opened in the system's file manager. The button handed whatever
/// the "Log file location" field held, a string anyone could type, to the
/// opener (Gemini's review, S-40); only the app's own log folder is opened
/// now. An install that is not portable writes no log file (its log goes to
/// the console), and says so.
#[tauri::command]
pub fn logs_open_folder(app: AppHandle) -> Result<(), String> {
    let dir = freally_rpc::portable::log_dir()
        .ok_or("this install writes no log file: its log goes to the console")?;
    let dir = dir.to_string_lossy().into_owned();
    if crate::kept_by_the_leg(&format!("reveal {dir}")) {
        return Ok(());
    }
    app.opener()
        .open_path(&dir, None::<&str>)
        .map_err(|e| opener_failed(&dir, e))
}

/// The OS opener's `error` on `path`, as the command answers it.
///
/// ⛔ A reportable fault ([`report::faults::OS_FAILED`]) only while the file
/// is still there: an opener that fails on a file deleted since the search
/// found it is the file's news, not the app's failure. `#[track_caller]`:
/// the report names the command that asked.
#[track_caller]
fn opener_failed(path: &str, error: impl std::fmt::Display) -> String {
    let words = error.to_string();
    if std::path::Path::new(path).exists() {
        report::fault(report::faults::OS_FAILED, words)
    } else {
        words
    }
}

/// SRC-M19 — hand the file to macOS's own Quick Look.
///
/// The in-app modal is the cross-platform surface and is what the
/// arrow-key flow drives; this is the escape hatch for a format macOS
/// can render and Freally's preview host cannot (Keynote, Sketch, a
/// signed PDF with an embedded form). It opens a separate OS window, so
/// it is a deliberate action rather than the default: `qlmanage` cannot
/// be driven from Freally's key handling, and silently replacing the
/// modal with it would break the flow the feature exists for.
///
/// The path is gated by the same registry as every other file command,
/// and passed as an argument to `Command` — never through a shell — so
/// a name containing spaces or shell metacharacters is inert.
#[tauri::command]
pub fn quick_look_native(path: String, known: State<'_, KnownPaths>) -> Result<(), String> {
    crate::remote::local_files_only()?;
    verify_readable(&path, &known)?;
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("qlmanage")
            .arg("-p")
            .arg(&path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| {
                report::fault(
                    report::faults::OS_FAILED,
                    format!("could not start Quick Look: {e}"),
                )
            })
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("native Quick Look is a macOS feature".to_string())
    }
}

#[tauri::command]
pub fn files_copy_path(
    paths: Vec<String>,
    app: AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    for p in &paths {
        verify_readable(p, &known)?;
    }
    app.clipboard()
        .write_text(paths.join("\n"))
        .map_err(|e| report::fault(report::faults::OS_FAILED, e.to_string()))
}

#[tauri::command]
pub fn files_copy_name(
    paths: Vec<String>,
    app: AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    for p in &paths {
        verify_readable(p, &known)?;
    }
    let names: Vec<String> = paths
        .iter()
        .map(|p| {
            std::path::Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| p.clone())
        })
        .collect();
    app.clipboard()
        .write_text(names.join("\n"))
        .map_err(|e| report::fault(report::faults::OS_FAILED, e.to_string()))
}

#[tauri::command]
pub async fn files_delete(paths: Vec<String>, app: AppHandle) -> Result<(), String> {
    crate::remote::local_files_only()?;
    super::off_the_window(move || delete(paths, &app.state::<KnownPaths>())).await
}

fn delete(paths: Vec<String>, known: &KnownPaths) -> Result<(), String> {
    // Destructive, so it demands a **daemon-attested** hit: nothing the
    // webview names on its own may be trashed.
    known.verify_all(&paths, Provenance::QueryHit)?;
    // Sends to OS trash / recycle bin (recoverable). UI confirms before
    // calling. The `trash` crate routes to the right native API on each
    // OS — Recycle Bin on Windows, Trash on macOS, ~/.local/share/Trash
    // (XDG) on Linux.
    //
    // Journal what actually went, not what was asked for: the loop stops at
    // the first failure, so recording `paths` up front would offer an undo
    // for files still sitting on disk.
    let mut trashed = Vec::with_capacity(paths.len());
    let outcome = paths.iter().try_for_each(|p| {
        trash::delete(p)
            .map(|()| trashed.push(p.clone()))
            .map_err(|e| format!("failed to trash {p}: {e}"))
    });
    record_delete(&trashed);
    super::rename::tell_index_touched(
        &trashed
            .iter()
            .map(std::path::PathBuf::from)
            .collect::<Vec<_>>(),
    );
    outcome
}

/// Record a delete so Undo can offer it back.
///
/// Undoability is the platform's answer, not an assumption: Windows and
/// freedesktop Linux can enumerate and restore the trash, macOS cannot —
/// Finder owns Put Back and exposes no API. Recording the entry anyway, with
/// the reason attached, is what makes the gap visible in the UI instead of
/// leaving Undo silently doing nothing after a delete.
fn record_delete(trashed: &[String]) {
    if trashed.is_empty() {
        return;
    }
    super::rename::record_operation(
        freally_rpc::OperationKind::Delete,
        trashed
            .iter()
            .map(|p| freally_rpc::OperationItem {
                from: p.clone(),
                // Empty by construction — `validate_shape` rejects a delete
                // that carries a destination, since that would be a rename
                // wearing a delete's label.
                to: String::new(),
            })
            .collect(),
        (!freally_rpc::trash_restore_supported())
            .then_some(freally_rpc::NotUndoable::TrashRestoreUnsupported),
    );
}

#[tauri::command]
pub async fn files_thumbnail(
    path: String,
    size: u32,
    known: State<'_, KnownPaths>,
) -> Result<Option<String>, String> {
    crate::remote::local_files_only()?;
    verify_readable(&path, &known)?;
    // Clamp size so a hostile caller can't ask the system for a 4-billion-pixel bitmap.
    let size = size.clamp(16, 512);
    // Build 10 (TASK-056): `None` where the system has no thumbnail of the file's own; the
    // result's tile then shows the file's type icon.
    tokio::task::spawn_blocking(move || preview::thumbnail(&path, size))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e: anyhow::Error| e.to_string())
}

#[tauri::command]
pub async fn files_preview(
    path: String,
    known: State<'_, KnownPaths>,
) -> Result<PreviewPayload, String> {
    crate::remote::local_files_only()?;
    let t0 = std::time::Instant::now();
    tracing::info!(target: "freally::preview", path = %path, "files_preview ENTER");
    if let Err(e) = verify_readable(&path, &known) {
        tracing::warn!(target: "freally::preview", path = %path, error = %e,
            "files_preview verify_readable REJECTED");
        return Err(e);
    }
    // The actual preview work (file read + base64 encode for images,
    // text decode for the fallback) is CPU/IO heavy. Run it on a
    // blocking thread so Tauri's IPC dispatcher stays responsive —
    // otherwise multi-MB images freeze the entire UI while encoding.
    let path_for_task = path.clone();
    let res = tokio::task::spawn_blocking(move || preview::preview(&path_for_task))
        .await
        .map_err(|e| {
            tracing::error!(target: "freally::preview", error = %e,
                "files_preview spawn_blocking JOIN FAILED");
            e.to_string()
        })?;
    tracing::info!(target: "freally::preview", path = %path,
        ms = t0.elapsed().as_millis() as u64, "files_preview EXIT");
    match res {
        Ok(Some(p)) => Ok(p),
        Ok(None) => Ok(PreviewPayload {
            kind: PreviewKind::Unsupported,
            text: None,
            data_url: None,
            message: Some("Preview not available for this file type".into()),
        }),
        Err(e) => Ok(PreviewPayload {
            kind: PreviewKind::Unsupported,
            text: None,
            data_url: None,
            message: Some(e.to_string()),
        }),
    }
}

#[tauri::command]
pub fn files_copy_text(text: String, app: AppHandle) -> Result<(), String> {
    // Typed counterpart to copy_path: writes arbitrary text (not paths) to
    // the OS clipboard. Used by edit.advanced.copy_as_json /
    // copy_with_metadata so we don't abuse the path-shaped `copy_path`.
    // Cap to bound clipboard pressure.
    if text.len() > MAX_CLIPBOARD_BYTES {
        return Err("text too large for clipboard".into());
    }
    app.clipboard()
        .write_text(text)
        .map_err(|e| report::fault(report::faults::OS_FAILED, e.to_string()))
}

/// Edit › Go To: a folder the user picks in a dialog the **backend** opens,
/// shown in the file manager. The dialog was the webview's, which then named
/// the folder to `files_whitelist_user_chosen`, a command that took any
/// string; the folder is granted here, from the answer Rust read itself
/// (Gemini's review, S-13).
#[tauri::command]
pub async fn files_go_to(app: AppHandle, known: State<'_, KnownPaths>) -> Result<(), String> {
    crate::remote::local_files_only()?;
    let dialog = app.dialog().file();
    let Some(folder) = super::file_lists::picked(move || dialog.blocking_pick_folder())? else {
        return Ok(());
    };
    let folder = folder.to_string_lossy().into_owned();
    known.whitelist_user_chosen(&folder);
    files_reveal(folder, app, known).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{global, tests::made};

    /// S-13 (Gemini, 2026-12-01): the webview could name any path as
    /// "chosen", then open (run) or preview (read) it. A path is read only
    /// as a search hit or a backend-dialog pick, and the command that let
    /// the webview grant one is gone.
    #[test]
    fn only_a_search_hit_or_a_backend_pick_is_read() {
        let known = KnownPaths::new();
        assert!(verify_readable("C:/Windows/System32/cmd.exe", &known).is_err());
        known.add("D:/vault/report.pdf");
        assert!(verify_readable("D:/vault/report.pdf", &known).is_ok());
        known.whitelist_user_chosen("D:/vault");
        assert!(verify_readable("D:/vault", &known).is_ok());
        assert!(!include_str!("../lib.rs").contains("files_whitelist_user_chosen"));
    }

    /// ⛔ The opener failing on a file that is there is the app's failure,
    /// at the command that asked; failing on one deleted since the search
    /// found it is not.
    #[test]
    fn an_opener_failure_is_a_fault_only_while_the_file_is_there() {
        let here = env!("CARGO_MANIFEST_DIR");
        let line = line!() + 1;
        let words = opener_failed(here, "the opener refused a report test");
        let fault = made(&words);
        assert_eq!(fault.facts.error_type, report::faults::OS_FAILED);
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("src/commands/files.rs:{line}:")),
            "{}",
            fault.facts.location
        );

        let gone = "/no/such/file/for/a/report/test.txt";
        let words = opener_failed(gone, "the opener refused a report test's ghost");
        assert_eq!(global().find(&words), None, "the file's news");
    }
}
