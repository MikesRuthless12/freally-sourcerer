//! Per-OS shell integration for Build 1's result verbs.
//!
//! Three features share this module because they share one problem —
//! "what can this OS do with this file, and how do I ask it to":
//!
//! * **SRC-M04** — enumerate the applications registered for a file
//!   type and launch one of them.
//! * **SRC-M05** — put a file's *contents*, or the file itself, or a
//!   list of paths, on the OS clipboard.
//! * **SRC-M06** — open a terminal in a file's folder, and run
//!   user-defined commands against a result.
//!
//! Every launch path here spawns a local process and nothing else: no
//! shell interpretation of user data, no network, no elevation.

use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
// Build 10 (TASK-056): the thumbnails' shell calls take the same apartment.
#[cfg(windows)]
pub(crate) use windows::Apartment;

// One alias per target so every entry point below is a single
// delegation rather than a four-arm `#[cfg]` cascade — whose last arm
// could never be compiled for a platform this app ships to, and so was
// never tested.
#[cfg(target_os = "linux")]
use linux as sys;
#[cfg(target_os = "macos")]
use macos as sys;
#[cfg(windows)]
use windows as sys;

/// One application the OS says can open a given file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppHandler {
    /// Opaque, OS-specific launch token. Windows: the executable path
    /// from the registered verb. macOS: the `.app` bundle path. Linux:
    /// the `.desktop` file's basename. Never shown to the user.
    pub id: String,
    /// Human-readable name for the menu.
    pub name: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error("{0}")]
    Os(String),
    #[error("no application is registered for this file type")]
    NoHandlers,
    #[error("`{0}` is not a known handler for this file")]
    UnknownHandler(String),
    #[error("path has no parent directory")]
    NoParent,
    #[error("no terminal emulator found — tried: {tried}")]
    NoTerminal { tried: String },
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, ShellError>;

/// A Windows tool by its full System32 path.
///
/// `CreateProcessW` with a null application name searches the launching
/// image's directory and the **current directory** before System32, and
/// Rust's `Command` still searches the image's directory first. Portable
/// mode is a supported shape here and puts this executable in user-writable
/// places with a CWD the app never chose (a `freally://` launch, for one),
/// so a planted `rundll32.exe` beside it would run as the user the moment
/// they pressed Report.
#[cfg(windows)]
pub(crate) fn system32(exe: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join("System32").join(exe)
}

/// Applications registered to open `path`, in the OS's own preference
/// order. An empty list is not an error — plenty of extensions have no
/// registered handler at all.
pub fn open_with_candidates(path: &Path) -> Result<Vec<AppHandler>> {
    sys::candidates(path)
}

/// Launch `path` with the handler identified by `handler_id`. The id
/// must have come from [`open_with_candidates`] for this same file —
/// we re-enumerate and verify rather than trusting the caller, so a
/// compromised UI layer cannot turn this into "run arbitrary binary".
pub fn open_with(path: &Path, handler_id: &str) -> Result<()> {
    let known = open_with_candidates(path)?;
    if !known.iter().any(|h| h.id == handler_id) {
        return Err(ShellError::UnknownHandler(handler_id.to_string()));
    }
    sys::launch(path, handler_id)
}

/// Open the platform's terminal with its working directory set to
/// `path`'s folder (or to `path` itself when it is a directory).
pub fn open_terminal_here(path: &Path) -> Result<()> {
    sys::open_terminal(&working_dir_for(path)?)
}

/// The directory a "here"-style action should act in: the file's parent,
/// or the directory itself.
pub fn working_dir_for(path: &Path) -> Result<PathBuf> {
    if path.is_dir() {
        return Ok(path.to_path_buf());
    }
    path.parent()
        .map(Path::to_path_buf)
        .ok_or(ShellError::NoParent)
}

/// Put `paths` on the clipboard as real file objects, so pasting into
/// the OS file manager copies the files themselves rather than their
/// names.
pub fn copy_files_to_clipboard(paths: &[PathBuf]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    sys::copy_files(paths)
}

// ---------- custom commands (SRC-M06) ----------------------------------

/// A user-defined command. `program` is an executable path or name;
/// `args` are templates expanded per-invocation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CustomCommand {
    pub id: String,
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// Lowercase extensions this command applies to. Empty = every file.
    #[serde(default)]
    pub extensions: Vec<String>,
}

impl CustomCommand {
    /// Should this command appear for `path`?
    pub fn applies_to(&self, path: &Path) -> bool {
        if self.extensions.is_empty() {
            return true;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        self.extensions.iter().any(|e| e.eq_ignore_ascii_case(&ext))
    }
}

/// Expand `{path}` / `{dir}` / `{name}` / `{stem}` / `{ext}` in one
/// argument template.
///
/// Substitution happens on the *argument vector*, never on a shell
/// command line — the expanded values are passed to `Command::arg`
/// verbatim, so a filename containing `&&` or `$(...)` is inert.
pub fn expand_placeholders(template: &str, path: &Path) -> String {
    let dir = path.parent().unwrap_or(path).to_string_lossy().into_owned();
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    // One pass, left to right: each placeholder of the template is replaced,
    // and what a value holds is never read again. They were replaced one
    // after another over the result, so a name holding `{dir}` had it
    // expanded inside the path (Gemini's review, S-44).
    let full = path.to_string_lossy();
    let tokens = [
        ("{path}", full.as_ref()),
        ("{dir}", dir.as_str()),
        ("{name}", name.as_str()),
        ("{stem}", stem.as_str()),
        ("{ext}", ext.as_str()),
    ];
    let mut out = String::with_capacity(template.len() + full.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let at = &rest[open..];
        match tokens.iter().find(|(token, _)| at.starts_with(token)) {
            Some((token, value)) => {
                out.push_str(value);
                rest = &at[token.len()..];
            }
            None => {
                out.push('{');
                rest = &at[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Run a user-defined command against `path`.
pub fn run_custom_command(cmd: &CustomCommand, path: &Path) -> Result<()> {
    let mut c = std::process::Command::new(&cmd.program);
    for a in &cmd.args {
        c.arg(expand_placeholders(a, path));
    }
    // Templates that name no placeholder still want the file; appending
    // it unconditionally would double it up for the ones that do.
    if !cmd.args.iter().any(|a| a.contains('{')) {
        c.arg(path);
    }
    c.current_dir(working_dir_for(path)?);
    detach(&mut c);
    c.spawn()?;
    Ok(())
}

/// Don't hold a console window (Windows) or the child's stdio open.
fn detach(cmd: &mut std::process::Command) {
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW — a GUI app spawning a console child would
        // otherwise flash a black box.
        cmd.creation_flags(0x0800_0000);
    }
}

/// osascript's arguments for putting `paths` on the macOS pasteboard as
/// files (`NSURL`s, the flavour Finder pastes as files). ⛔ The paths are
/// arguments to the script's `run` handler, never text in it: they were
/// written into the source, escaping only `\` and `"`, so a file name with a
/// line break ended the string and ran the rest as script (Gemini's review,
/// S-15).
#[cfg(any(target_os = "macos", test))]
pub(crate) fn copy_files_osascript_args(paths: &[PathBuf]) -> Vec<std::ffi::OsString> {
    const SCRIPT: &str = "use framework \"AppKit\"\n\
        on run argv\n\
        set pb to current application's NSPasteboard's generalPasteboard()\n\
        pb's clearContents()\n\
        set urls to {}\n\
        repeat with p in argv\n\
        set end of urls to (current application's NSURL's fileURLWithPath:(p as text))\n\
        end repeat\n\
        pb's writeObjects:urls\n\
        end run\n";
    let mut args: Vec<std::ffi::OsString> = vec!["-e".into(), SCRIPT.into(), "--".into()];
    args.extend(paths.iter().map(|p| p.clone().into_os_string()));
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-15 (Gemini, 2026-12-01): the paths were written into the AppleScript
    /// source, escaping only `\` and `"`, so a file name with a line break
    /// ended the string and ran the rest as script when it was copied. They
    /// go to osascript as arguments now, never into the script.
    #[test]
    fn copied_paths_are_osascript_arguments_never_script() {
        let evil = PathBuf::from(
            "/Users/a/x\"
do shell script \"id\"
--.txt",
        );
        let plain = PathBuf::from("/Users/a/report.pdf");
        let args = copy_files_osascript_args(&[evil.clone(), plain.clone()]);
        let script = args
            .iter()
            .position(|a| a == "-e")
            .map(|i| args[i + 1].clone())
            .unwrap();
        let script = script.to_string_lossy();
        assert!(script.contains("on run argv"), "{script}");
        assert!(!script.contains("do shell script"), "{script}");
        assert!(!script.contains("report.pdf"), "{script}");
        let tail = &args[args.iter().position(|a| a == "--").unwrap() + 1..];
        assert_eq!(tail, [evil.into_os_string(), plain.into_os_string()]);
    }

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn placeholders_expand_every_token() {
        let path = p("/vault/docs/report.final.pdf");
        assert_eq!(
            expand_placeholders("{name}", &path),
            "report.final.pdf",
            "name keeps every dot"
        );
        assert_eq!(expand_placeholders("{stem}", &path), "report.final");
        // S-44 (Gemini, 2026-12-01): each placeholder was replaced over the
        // result of the one before, so a name holding `{dir}` had it
        // expanded inside the path.
        let odd = p("/vault/report_{dir}.txt");
        assert_eq!(
            expand_placeholders("{path}", &odd),
            "/vault/report_{dir}.txt"
        );
        assert_eq!(
            expand_placeholders("{name}|{dir}", &odd),
            "report_{dir}.txt|/vault"
        );
        assert_eq!(
            expand_placeholders("{unknown} {{ext}", &path),
            "{unknown} {pdf"
        );
        assert_eq!(expand_placeholders("{ext}", &path), "pdf");
        assert_eq!(expand_placeholders("{dir}", &path), "/vault/docs");
        assert_eq!(
            expand_placeholders("--in={path}", &path),
            "--in=/vault/docs/report.final.pdf"
        );
    }

    #[test]
    fn a_template_without_placeholders_is_left_alone() {
        assert_eq!(
            expand_placeholders("--verbose", &p("/a/b.txt")),
            "--verbose"
        );
    }

    #[test]
    fn shell_metacharacters_in_a_filename_are_not_expanded() {
        // The value lands in one argv slot; nothing re-parses it.
        let path = p("/vault/$(rm -rf ~) && evil.txt");
        let arg = expand_placeholders("{path}", &path);
        assert_eq!(arg, "/vault/$(rm -rf ~) && evil.txt");
    }

    #[test]
    fn extension_scoping_filters_commands() {
        let scoped = CustomCommand {
            id: "1".into(),
            name: "Edit".into(),
            program: "code".into(),
            args: vec!["{path}".into()],
            extensions: vec!["rs".into(), "TOML".into()],
        };
        assert!(scoped.applies_to(&p("/a/lib.rs")));
        assert!(
            scoped.applies_to(&p("/a/Cargo.toml")),
            "match is case-insensitive"
        );
        assert!(!scoped.applies_to(&p("/a/notes.md")));

        let unscoped = CustomCommand {
            extensions: vec![],
            ..scoped
        };
        assert!(unscoped.applies_to(&p("/a/anything.xyz")));
    }

    #[test]
    fn working_dir_of_a_file_is_its_parent() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("x.txt");
        std::fs::write(&file, b"hi").unwrap();
        assert_eq!(working_dir_for(&file).unwrap(), dir.path());
        assert_eq!(working_dir_for(dir.path()).unwrap(), dir.path());
    }
}
