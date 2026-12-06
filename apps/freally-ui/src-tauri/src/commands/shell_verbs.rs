//! Result-row verbs added by Build 1 — SRC-M04 (Open with…),
//! SRC-M05 (advanced copy), SRC-M06 (terminal-here + custom commands).
//!
//! Every command here re-checks the path against the known-path
//! registry, exactly like `commands::files`: the daemon's result set is
//! the only source of paths this backend will act on.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use super::command_approvals;
use super::files::MAX_CLIPBOARD_BYTES;
use super::known_paths::{KnownPaths, Provenance};
use super::settings::SettingsStore;
use crate::report;
use crate::shell_actions::{self, AppHandler, CustomCommand, ShellError};

/// A shell verb's outcome, as the command answers it.
///
/// ⛔ The OS failing at what the app asked of it (`Os`, `Io`) is kept as a
/// reportable fault ([`report::faults::OS_FAILED`]), at the verb that asked
/// (`#[track_caller]`). What the OS simply has not got — no handler, no
/// terminal, no parent folder — or a handler that is not this file's is an
/// answer, not a fault.
#[track_caller]
fn os_result<T>(result: shell_actions::Result<T>) -> Result<T, String> {
    // Taken here: the closure below is not `#[track_caller]`.
    let at = std::panic::Location::caller();
    result.map_err(|error| {
        let words = error.to_string();
        match error {
            ShellError::Os(_) | ShellError::Io(_) => {
                report::fault_at(report::faults::OS_FAILED, words, at)
            }
            ShellError::NoHandlers
            | ShellError::UnknownHandler(_)
            | ShellError::NoParent
            | ShellError::NoTerminal { .. } => words,
        }
    })
}

// ---------- SRC-M04 ----------------------------------------------------

#[tauri::command]
pub async fn open_with_candidates(
    path: String,
    known: State<'_, KnownPaths>,
) -> Result<Vec<AppHandler>, String> {
    crate::remote::local_files_only()?;
    let p = known.verify(&path, Provenance::QueryHit)?;
    shell_actions::open_with_candidates(&p).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_with(
    path: String,
    handler_id: String,
    app: tauri::AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    let p = known.verify(&path, Provenance::QueryHit)?;
    if !crate::kept_by_the_leg(&format!("open {path} with {handler_id}")) {
        os_result(shell_actions::open_with(&p, &handler_id))?;
    }
    // Build 11 (TASK-060): opened with a program the person chose, it is a run all the same.
    crate::run_history::record(&app, &path).await;
    Ok(())
}

// ---------- SRC-M05 ----------------------------------------------------

/// Copy a text file's *contents* to the clipboard. Binary files are
/// refused rather than pasted as replacement characters.
#[tauri::command]
pub async fn copy_file_contents(
    path: String,
    app: AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    let p = known.verify(&path, Provenance::QueryHit)?;
    let meta = std::fs::metadata(&p).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        return Err("a folder has no contents to copy".into());
    }
    if meta.len() > MAX_CLIPBOARD_BYTES as u64 {
        return Err(format!(
            "file is {} MB — larger than the {} MB clipboard limit",
            meta.len() / (1024 * 1024),
            MAX_CLIPBOARD_BYTES / (1024 * 1024)
        ));
    }
    let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes)
        .map_err(|_| "file is not UTF-8 text — use Copy as File instead".to_string())?;
    app.clipboard()
        .write_text(text)
        .map_err(|e| report::fault(report::faults::OS_FAILED, e.to_string()))
}

/// Copy the files themselves, as OS clipboard file objects, so pasting
/// into the file manager copies the files.
#[tauri::command]
pub async fn copy_files_as_objects(
    paths: Vec<String>,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    let verified = known.verify_all(&paths, Provenance::QueryHit)?;
    os_result(shell_actions::copy_files_to_clipboard(&verified))
}

/// How a multi-selection path list is written to the clipboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteStyle {
    /// One path per line, unquoted. The default.
    Lines,
    /// One path per line, each wrapped in double quotes.
    Quoted,
    /// Space-separated on one line, quoted only where needed.
    SpaceSeparated,
    /// Space-separated on one line with POSIX backslash escaping.
    Escaped,
}

/// Render a path list in the requested style. Pure so the quoting rules
/// are testable without a clipboard.
pub fn format_path_list(paths: &[PathBuf], style: QuoteStyle) -> String {
    let render = |s: &str| -> String {
        match style {
            QuoteStyle::Lines => s.to_string(),
            QuoteStyle::Quoted => double_quote(s),
            QuoteStyle::SpaceSeparated if needs_quoting(s) => double_quote(s),
            QuoteStyle::SpaceSeparated => s.to_string(),
            QuoteStyle::Escaped => escape_posix(s),
        }
    };
    let separator = match style {
        QuoteStyle::Lines | QuoteStyle::Quoted => "\n",
        QuoteStyle::SpaceSeparated | QuoteStyle::Escaped => " ",
    };
    paths
        .iter()
        .map(|p| render(&p.to_string_lossy()))
        .collect::<Vec<_>>()
        .join(separator)
}

/// Wrap in double quotes, escaping the characters that stay special
/// inside them. `$` and `` ` `` are the ones that bite: an unescaped
/// `/vault/$USER report.txt` pastes into bash as a different path, and
/// backticks would execute.
fn double_quote(s: &str) -> String {
    // Windows: Explorer's own Copy as path. A Windows path holds no `"`, and
    // `\` is its separator, not an escape: escaping it doubled every one
    // (found 2026-11-17 by the app leg).
    if cfg!(windows) {
        return format!("\"{s}\"");
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        if matches!(c, '"' | '\\' | '$' | '`') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// Characters that make a bare argument unsafe to paste. Whitespace is
/// not the only one — `/vault/a&b.txt` has none and still backgrounds
/// the command at the `&`.
fn needs_quoting(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_whitespace() || " \"'\\$`&|;<>()*?[]{}~!#".contains(c))
}

/// POSIX single-quote wrapping: everything inside `'...'` is literal,
/// and an embedded `'` is closed, escaped, and reopened.
///
/// Backslash-escaping each metacharacter individually cannot express a
/// literal newline — in POSIX sh a backslash-newline is a *line
/// continuation*, so both characters vanish and a legal Linux filename
/// containing a newline pastes as a different path.
fn escape_posix(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

#[tauri::command]
pub async fn copy_path_list(
    paths: Vec<String>,
    style: QuoteStyle,
    app: AppHandle,
    known: State<'_, KnownPaths>,
) -> Result<(), String> {
    let verified = known.verify_all(&paths, Provenance::QueryHit)?;
    let text = format_path_list(&verified, style);
    app.clipboard()
        .write_text(text)
        .map_err(|e| report::fault(report::faults::OS_FAILED, e.to_string()))
}

// ---------- SRC-M06 ----------------------------------------------------

#[tauri::command]
pub async fn open_terminal_here(path: String, known: State<'_, KnownPaths>) -> Result<(), String> {
    crate::remote::local_files_only()?;
    let p = known.verify(&path, Provenance::QueryHit)?;
    if crate::kept_by_the_leg(&format!("terminal at {path}")) {
        return Ok(());
    }
    os_result(shell_actions::open_terminal_here(&p))
}

/// Run one of the user's configured commands against a result.
///
/// Takes the command's **id**, not its body. The set of programs this
/// can launch is therefore fixed by what the user saved in Settings —
/// resolved here from the backend's own persisted copy. Accepting the
/// `program` field over IPC would make this an arbitrary-process-
/// execution primitive: argv-safety is no protection when the caller
/// also chooses the executable, and `/bin/sh -c …` is one call away.
///
/// That reasoning holds only as far as the saved set is trustworthy, and
/// `settings_set` — the write path a compromised webview would use — is what
/// saves it. So a program also has to be approved once, at a native dialog,
/// before it can run. See [`command_approvals`].
#[tauri::command]
pub async fn run_custom_command(
    command_id: String,
    path: String,
    app: AppHandle,
    known: State<'_, KnownPaths>,
    settings: State<'_, SettingsStore>,
) -> Result<(), String> {
    crate::remote::local_files_only()?;
    let p = known.verify(&path, Provenance::QueryHit)?;
    let command = configured_command(&settings, &command_id)
        .ok_or_else(|| "no such custom command".to_string())?;
    if command.program.trim().is_empty() {
        return Err("custom command has no program set".into());
    }
    if !command.applies_to(Path::new(&path)) {
        return Err(format!(
            "`{}` is not configured for this file type",
            command.name
        ));
    }
    // `spawn_blocking`: the approval both reads a file and parks on a native
    // modal that a user can leave open for minutes. Doing that on the async
    // runtime holds one of its workers for the whole time. A panic in it is
    // one the app survives: `catching` answers with the words its report was
    // kept under.
    let for_approval = command.clone();
    let approved = tauri::async_runtime::spawn_blocking(move || {
        report::catching(|| approve_program_blocking(&app, &for_approval))
    })
    .await
    .map_err(|e| e.to_string())???;
    if !approved {
        // Not an error the user needs to see twice — they just declined.
        return Ok(());
    }
    if crate::kept_by_the_leg(&format!("run {} for {path}", command.program)) {
        return Ok(());
    }
    shell_actions::run_custom_command(&command, &p).map_err(|e| e.to_string())
}

/// Has this program been approved to run? Asks once, natively, if not.
///
/// Blocking rather than async because the answer gates a spawn: returning
/// early and launching on a callback would reintroduce exactly the
/// no-user-gesture path this closes. The caller runs it on a blocking
/// thread so neither the file read nor the modal occupies a runtime worker.
fn approve_program_blocking(app: &AppHandle, command: &CustomCommand) -> Result<bool, String> {
    let path = command_approvals::approvals_path(app);
    let mut approvals = command_approvals::Approvals::load(&path);
    if approvals.contains(&command.program, &command.args) {
        return Ok(true);
    }
    // In the app leg's build the leg answers (`dialog_kept_by_the_leg`).
    let approved = match crate::dialog_kept_by_the_leg() {
        Some(answer) => answer?.as_bool().unwrap_or(false),
        None => app
            .dialog()
            .message(command_approvals::prompt_body(
                &command.name,
                &command.program,
                &command.args,
            ))
            .title("Run this program?")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom(
                "Run".into(),
                "Cancel".into(),
            ))
            .blocking_show(),
    };
    if !approved {
        return Ok(false);
    }
    approvals.insert(&command.program, &command.args);
    approvals.save(&path);
    Ok(true)
}

/// Look one command up in the persisted settings. Returns `None` for an
/// unknown id, and for a `custom_commands` value that has been
/// hand-edited into a shape we can't read.
fn configured_command(settings: &SettingsStore, id: &str) -> Option<CustomCommand> {
    let raw = settings
        .state
        .lock()
        .ok()?
        .extras
        .get("custom_commands")
        .cloned()?;
    serde_json::from_value::<Vec<CustomCommand>>(raw)
        .ok()?
        .into_iter()
        .find(|c| c.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{global, tests::made};

    /// ⛔ The OS failing at a verb is the app's failure, at the verb that
    /// asked; what the OS has not got is an answer.
    #[test]
    fn the_os_failing_is_a_fault_at_the_verb_and_what_it_lacks_is_not() {
        let failed = ShellError::Os("the OS refused a report test".into());
        let line = line!() + 1;
        let words = os_result::<()>(Err(failed)).unwrap_err();
        let fault = made(&words);
        assert_eq!(fault.facts.error_type, report::faults::OS_FAILED);
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("src/commands/shell_verbs.rs:{line}:")),
            "{}",
            fault.facts.location
        );

        let lacking = ShellError::NoTerminal {
            tried: "a report test's own terminals".into(),
        };
        let words = os_result::<()>(Err(lacking)).unwrap_err();
        assert_eq!(global().find(&words), None, "an answer");
        assert_eq!(os_result(Ok(7)), Ok(7));
    }

    fn paths() -> Vec<PathBuf> {
        vec![
            PathBuf::from("/vault/plain.txt"),
            PathBuf::from("/vault/two words.txt"),
        ]
    }

    #[test]
    fn lines_style_is_bare_paths() {
        assert_eq!(
            format_path_list(&paths(), QuoteStyle::Lines),
            "/vault/plain.txt\n/vault/two words.txt"
        );
    }

    #[test]
    fn quoted_style_wraps_every_path() {
        assert_eq!(
            format_path_list(&paths(), QuoteStyle::Quoted),
            "\"/vault/plain.txt\"\n\"/vault/two words.txt\""
        );
    }

    #[test]
    fn space_separated_quotes_only_what_needs_it() {
        assert_eq!(
            format_path_list(&paths(), QuoteStyle::SpaceSeparated),
            "/vault/plain.txt \"/vault/two words.txt\""
        );
    }

    #[test]
    fn escaped_style_neutralises_shell_metacharacters() {
        let p = vec![PathBuf::from("/vault/a b&c$(x).txt")];
        assert_eq!(
            format_path_list(&p, QuoteStyle::Escaped),
            "'/vault/a b&c$(x).txt'"
        );
    }

    #[test]
    fn escaped_style_survives_an_embedded_newline_and_quote() {
        // Backslash-newline is a line continuation in POSIX sh, so the
        // per-character escape used to delete the newline outright.
        let p = vec![PathBuf::from("/vault/we\nird's.txt")];
        assert_eq!(
            format_path_list(&p, QuoteStyle::Escaped),
            "'/vault/we\nird'\\''s.txt'"
        );
    }

    /// Windows: Explorer's own Copy as path, the path between quotes. Found
    /// 2026-11-17 by the app leg: every backslash came out doubled.
    #[cfg(windows)]
    #[test]
    fn quoted_style_on_windows_is_explorers_copy_as_path() {
        let p = vec![
            PathBuf::from(r"C:\Users\a b\notes.txt"),
            PathBuf::from(r"D:\plain.txt"),
        ];
        assert_eq!(
            format_path_list(&p, QuoteStyle::Quoted),
            "\"C:\\Users\\a b\\notes.txt\"\n\"D:\\plain.txt\""
        );
        assert_eq!(
            format_path_list(&p, QuoteStyle::SpaceSeparated),
            "\"C:\\Users\\a b\\notes.txt\" \"D:\\plain.txt\""
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn quoted_style_neutralises_dollar_and_backtick() {
        let p = vec![PathBuf::from("/vault/$USER `id`.txt")];
        assert_eq!(
            format_path_list(&p, QuoteStyle::Quoted),
            "\"/vault/\\$USER \\`id\\`.txt\""
        );
    }

    #[test]
    fn space_separated_quotes_metacharacters_not_just_whitespace() {
        let p = vec![PathBuf::from("/vault/a&b.txt")];
        assert_eq!(
            format_path_list(&p, QuoteStyle::SpaceSeparated),
            "\"/vault/a&b.txt\"",
            "a bare & would background the command at paste time"
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn embedded_quotes_are_escaped_not_dropped() {
        let p = vec![PathBuf::from("/vault/say \"hi\".txt")];
        assert_eq!(
            format_path_list(&p, QuoteStyle::Quoted),
            "\"/vault/say \\\"hi\\\".txt\""
        );
    }
}
