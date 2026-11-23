//! Tauri command surface for the Phase 12 UI.
//!
//! Phase 12 swapped Phase 11's mock IPC layer for a real
//! `freally-indexd` connection over `freally-rpc`. Each command
//! body runs inside the daemon's tokio runtime — see `daemon.rs` —
//! and dispatches via `RpcClient::call(method, params)`. Streaming
//! results (`query.run`) flow through Tauri events emitted by the
//! daemon's notification stream.
//!
//! `query_parse` remains the single in-process command: live
//! tokenization in the search bar must match the production parser
//! exactly, and round-tripping through the daemon would add a
//! sub-millisecond keystroke-rate cost we don't need.

pub mod annotations;
pub mod app_env;
pub mod bookmarks;
pub mod command_approvals;
pub mod content_view;
pub mod custom_extractors;
pub mod excludes;
pub mod extractors;
pub mod file_lists;
pub mod files;
pub mod folders;
pub mod fonts;
pub mod history;
pub mod icons;
pub mod index_state;
pub mod known_paths;
pub mod media;
pub mod monitors;
pub mod network;
pub mod query;
pub mod regex_test;
pub mod rename;
pub mod settings;
pub mod shell_verbs;
pub mod snapshots;
pub mod text_files;
pub mod trash_undo;
pub mod volumes;

/// Work that waits (files moved, the indexer asked through a helper that
/// blocks), run on the async runtime's blocking pool, so a command never
/// holds the window's thread while it works (2026-11-17: a synchronous
/// command runs on that thread, and the window stopped responding).
pub(crate) async fn off_the_window<T, F>(work: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    /// Build 4 (found 2026-11-17 by the app leg and the owner's "Not
    /// Responding" window): a command that is not `async` runs on the
    /// window's own thread, so one that waits on the indexer froze the whole
    /// window for as long as the indexer was busy (a rescan, a rebuild, a
    /// slow Apply). Every command that asks the indexer is `async`.
    #[test]
    fn no_command_waits_on_the_indexer_on_the_windows_thread() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands");
        // Every top-level function of the commands: its file, name, whether
        // it is a command, whether `async`, and its body.
        struct Item {
            file: String,
            name: String,
            command: bool,
            asynchronous: bool,
            body: String,
        }
        let mut items = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("the commands folder") {
            let path = entry.expect("an entry").path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let file = path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            let text = std::fs::read_to_string(&path).expect("a command file");
            let lines: Vec<&str> = text.lines().collect();
            for (at, line) in lines.iter().enumerate() {
                // Top level only: rustfmt starts it in column 0 and closes it with `}` there.
                let signature = [
                    "pub fn ",
                    "pub async fn ",
                    "fn ",
                    "async fn ",
                    "pub(crate) fn ",
                    "pub(crate) async fn ",
                ];
                if !signature.iter().any(|s| line.starts_with(s)) {
                    continue;
                }
                let end = (at..lines.len())
                    .find(|&j| lines[j] == "}")
                    .unwrap_or(lines.len() - 1);
                let command = at > 0
                    && (0..at)
                        .rev()
                        .take_while(|&j| lines[j].starts_with('#') || lines[j].starts_with("///"))
                        .any(|j| lines[j].starts_with("#[tauri::command"));
                let name = line
                    .split("fn ")
                    .nth(1)
                    .and_then(|s| s.split(['(', '<']).next())
                    .unwrap_or("?")
                    .to_string();
                items.push(Item {
                    file: file.clone(),
                    name,
                    command,
                    asynchronous: line.contains("async fn"),
                    body: lines[at + 1..=end].join("\n"),
                });
            }
        }
        // What asks the indexer: the client itself, and any function that
        // calls one that does, until nothing new is found.
        let mut asking: std::collections::HashSet<String> = std::collections::HashSet::new();
        let direct = [
            "daemon::require",
            "daemon::get",
            ".call(",
            ".call_void(",
            ".ask(",
            ".ask_void(",
            "block_on(",
        ];
        loop {
            let before = asking.len();
            for item in &items {
                let reaches = direct.iter().any(|a| item.body.contains(a))
                    || asking.iter().any(|f| item.body.contains(&format!("{f}(")));
                if reaches {
                    asking.insert(item.name.clone());
                }
            }
            if asking.len() == before {
                break;
            }
        }
        let commands_asking = items
            .iter()
            .filter(|i| i.command && asking.contains(&i.name))
            .count();
        let on_window_thread: Vec<String> = items
            .iter()
            .filter(|i| i.command && !i.asynchronous && asking.contains(&i.name))
            .map(|i| format!("{}: {}", i.file, i.name))
            .collect();
        let asking = commands_asking;
        assert!(
            asking > 20,
            "the commands that ask the indexer were found ({asking})"
        );
        assert_eq!(
            on_window_thread,
            Vec::<String>::new(),
            "commands that wait on the indexer on the window's thread"
        );
    }
}
