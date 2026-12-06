//! Freally Tauri 2 backend (Phase 12 — real `freally-indexd` IPC).
//!
//! Phase 11 shipped the desktop UI on top of a *mock* backend. Phase 12
//! replaced the mock with a live `freally-rpc` client connected to an
//! in-process `freally-indexd`. The TS contract in
//! `src/lib/ipc/types.ts` is stable across the swap; `commands/` types
//! mirror that contract byte-for-byte.

pub mod commands;
pub mod daemon;
#[cfg(feature = "e2e")]
pub mod e2e;
pub mod eula;
pub mod hotkey;
mod identity;
pub mod menu_spec;
pub mod native_menu;
pub mod preview;
pub mod remote;
pub mod report;
pub mod run_history;
pub mod search_windows;
pub mod shell_actions;
pub mod splash;
pub mod tray;
pub mod updates;
pub mod url_protocol;

use std::sync::Arc;

use tauri::Manager;

/// The saved settings, told to the indexer the moment it can hear them: at
/// boot, and when [`daemon::keep_alive`] has started it again. The indexer
/// keeps none of these across its own start, and the page's send at startup
/// comes before it listens after an app restart (found 2026-11-17 by the app
/// leg: an image group switched off answered again).
pub(crate) async fn tell_saved_settings(app: &tauri::AppHandle) {
    let saved = app
        .state::<SettingsStore>()
        .state
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    if let Err(e) = commands::settings::settings_apply_to_daemon(saved).await {
        tracing::warn!("the saved settings did not reach the indexer: {e}");
    }
}

/// Real macOS-style quit. The UI's `file.exit` handler invokes this so
/// Cmd+Q quits the app process (window.close() alone doesn't on macOS).
#[tauri::command]
fn app_exit(app: tauri::AppHandle) {
    app.exit(0);
}

use commands::bookmarks::BookmarksStore;
use commands::known_paths::KnownPaths;
use commands::settings::SettingsStore;

/// Default raises the floor to `info` for our own crates so the targeted
/// instrumentation (freally::preview, freally::icons, freally_ui_lib) is
/// visible without forcing RUST_LOG. Third-party noisy crates stay at
/// `warn` so the console doesn't get swamped.
///
/// A portable install is normally double-clicked and has no console, so
/// it logs to `Data/logs/freally-ui.log` instead — falling back to the
/// console if that file cannot be opened, rather than losing the
/// diagnostics that would explain why.
fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        tracing_subscriber::EnvFilter::new(
            "warn,freally=info,freally_ui_lib=info,freally_indexd=info",
        )
    });
    if let Some(file) = freally_rpc::portable::open_log("freally-ui.log") {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(file))
            .try_init();
        return;
    }
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

/// Single-instance enforcement: end any other running copy of *this* app —
/// the same program (`freally-sourcerer.exe`), by its full path, and the `freally-indexd.exe`
/// beside it — before this one boots, so the new launch can take ownership
/// of the tantivy writer lock + the RPC pipe.
///
/// ⛔ By path, never by image name (found 2026-11-16, Build 4): Freally File
/// Manager's binary was named as Sourcerer's (`freally-ui.exe`), and `taskkill /IM` ended it
/// too, whatever it was in the middle of.
#[cfg(windows)]
fn kill_other_freally_instances() {
    // SRC-M17 — never in portable mode. A stick plugged into a machine
    // that already runs Freally would take down the installed app the
    // user was in the middle of using. A portable instance binds its own
    // pipe and its own index, so it has nothing to take ownership of.
    if freally_rpc::portable::is_active() {
        return;
    }
    // Give Windows a beat to release the tantivy writer lock + named pipe
    // before the new daemon tries to claim them.
    if end_own_processes(single_instance::is_this_apps) {
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

/// Ends this app's own running processes that `pick(path, me)` chooses, by
/// pid, never this one. Whether any was ended.
///
/// Through System32's `taskkill`, never a bare name (found 2026-11-17 by
/// /simplify): Windows looks for a bare name in the app's own folder first,
/// so a `taskkill.exe` planted beside the app would have run instead.
#[cfg(windows)]
pub(crate) fn end_own_processes(pick: impl Fn(&std::path::Path, &std::path::Path) -> bool) -> bool {
    use std::process::{Command, Stdio};
    let Ok(me) = std::env::current_exe() else {
        return false;
    };
    let mine = std::process::id();
    let mut ended = false;
    for (pid, path) in single_instance::running() {
        if pid != mine && pick(&path, &me) {
            let _ = Command::new(shell_actions::system32("taskkill.exe"))
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            ended = true;
        }
    }
    ended
}

/// Which running processes are this app's own (Windows).
///
/// ⚠ Windows only, its tests too (found by ci:linux, 2026-11-17): they check Windows' own rules,
/// paths without case and `C:\` names, which a Linux build read as one long file name.
#[cfg(windows)]
mod single_instance {
    use std::path::{Path, PathBuf};

    /// Whether `path` is this app's executable `me`, or the indexer beside it.
    /// Paths on Windows compare without case.
    pub(crate) fn is_this_apps(path: &Path, me: &Path) -> bool {
        let same = |a: &Path, b: &Path| {
            a.to_string_lossy()
                .eq_ignore_ascii_case(&b.to_string_lossy())
        };
        same(path, me) || same(path, &me.with_file_name("freally-indexd.exe"))
    }

    /// Whether a process image named `name` may be one of this app's: its own program, named as
    /// `me_name` is, or its indexer.
    pub(crate) fn by_name(name: &str, me_name: &str) -> bool {
        (!me_name.is_empty() && name.eq_ignore_ascii_case(me_name))
            || name.eq_ignore_ascii_case("freally-indexd.exe")
    }

    /// Every running process named as this app's program or its indexer, with the full
    /// path of the file it runs (a process whose path cannot be read is left
    /// out: it is not one this user can end anyway).
    #[cfg(windows)]
    pub(crate) fn running() -> Vec<(u32, PathBuf)> {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        };
        use windows::Win32::System::Threading::{
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        };
        use windows::core::PWSTR;

        let mut found = Vec::new();
        let me_name = std::env::current_exe()
            .ok()
            .and_then(|me| me.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default();
        // SAFETY: a process snapshot read with its own entry struct, sized as
        // the API asks; every handle opened here is closed here.
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return found;
            };
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
            while more {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if by_name(&name, &me_name)
                    && let Ok(process) = OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION,
                        false,
                        entry.th32ProcessID,
                    )
                {
                    let mut buf = [0u16; 1024];
                    let mut size = buf.len() as u32;
                    if QueryFullProcessImageNameW(
                        process,
                        PROCESS_NAME_WIN32,
                        PWSTR(buf.as_mut_ptr()),
                        &mut size,
                    )
                    .is_ok()
                    {
                        let path = String::from_utf16_lossy(&buf[..size as usize]);
                        found.push((entry.th32ProcessID, PathBuf::from(path)));
                    }
                    let _ = CloseHandle(process);
                }
                more = Process32NextW(snapshot, &mut entry).is_ok();
            }
            let _ = CloseHandle(snapshot);
        }
        found
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// ⛔ The program is `freally-sourcerer.exe` since 2026-11-18 (Freally File Manager's was
        /// `freally-ui.exe` too): the copies looked for are named as this one is, never by a fixed name.
        #[test]
        fn the_copies_looked_for_are_named_as_this_program_is() {
            assert!(by_name("freally-sourcerer.exe", "freally-sourcerer.exe"));
            assert!(by_name("FREALLY-SOURCERER.EXE", "freally-sourcerer.exe"));
            assert!(by_name("freally-indexd.exe", "freally-sourcerer.exe"));
            assert!(
                !by_name("freally-ui.exe", "freally-sourcerer.exe"),
                "File Manager's"
            );
        }

        #[test]
        fn only_this_apps_own_files_are_its_own() {
            let me = Path::new(r"C:\Program Files\Freally Sourcerer\freally-sourcerer.exe");
            assert!(is_this_apps(me, me));
            // the same file, as Windows spells it in another case
            assert!(is_this_apps(
                Path::new(r"c:\program files\freally sourcerer\FREALLY-SOURCERER.EXE"),
                me
            ));
            // its own indexer, beside it
            assert!(is_this_apps(
                Path::new(r"C:\Program Files\Freally Sourcerer\freally-indexd.exe"),
                me
            ));
            // ⛔ Freally File Manager's program (Sourcerer's old name): never this app's.
            assert!(!is_this_apps(
                Path::new(r"C:\Program Files\Freally File Manager\freally-ui.exe"),
                me
            ));
            // nor a portable copy elsewhere, nor another indexer
            assert!(!is_this_apps(
                Path::new(r"E:\Sourcerer\freally-sourcerer.exe"),
                me
            ));
            assert!(!is_this_apps(
                Path::new(r"E:\Sourcerer\freally-indexd.exe"),
                me
            ));
        }
    }
}

#[cfg(not(windows))]
fn kill_other_freally_instances() {
    // No-op for non-Windows; equivalent pkill-based logic can land later.
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // SRC-M17 — `--portable` has to be read before anything resolves a
    // path. Tauri owns the argv it forwards to the webview, so this is a
    // raw scan rather than a clap parse: the shell takes no other
    // arguments, and adding a parser here would mean rejecting the
    // OS-supplied ones (`freally://…` deep links on Linux, `-psn_…` on
    // macOS) that Tauri expects to see.
    if std::env::args_os().any(|a| a == "--portable") {
        freally_rpc::portable::activate();
    }
    init_tracing();

    // Surface Rust panics in the console with the panic message + a
    // best-effort backtrace location, so a panicking command thread
    // doesn't disappear silently.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(target: "freally::panic", panic = %info,
            "Rust panic — check the location above for the panicking thread");
        prev_hook(info);
    }));

    kill_other_freally_instances();

    // The identifier moved to com.freallyproducts.sourcerer (owner,
    // 2026-10-02: "move all of them to com.freallyproducts"). Its folder holds
    // settings and the whole index, so it moves to the new name now: after
    // the old copies are gone, before the builder makes the new folders. See
    // `identity.rs`.
    identity::migrate_identifier_folders();

    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_os::init())
        .setup(|app| {
            let handle = app.handle();
            // "Report this" (owner, 2026-10-01) — keep a crash for the next
            // launch, in a build that can report one. Chained onto the
            // tracing hook installed before the builder, and installed here
            // rather than there because the folder comes from
            // `app_data_root`: a panicking thread cannot ask Tauri for a
            // path while it is dying. First in setup, so the daemon's boot
            // thread below is covered — a panic there is one the app
            // survives, and `report` makes it a fault, not a crash.
            report::keep_crashes(commands::settings::app_data_root(handle).join("crash-reports"));
            // The main window, built here from its own config (`create: false`
            // in tauri.conf.json) so a portable copy can give its webview a
            // folder in `Data/` too. ⛔ Found 2026-11-16 (Build 4, the app
            // leg): WebView2 kept its profile in the host's
            // %LOCALAPPDATA%\com.freallyproducts.sourcerer, on any machine a
            // stick was plugged into.
            let config = app
                .config()
                .app
                .windows
                .first()
                .cloned()
                .ok_or("tauri.conf.json has no window")?;
            // Hidden until the intro hands over (`splash.rs`), or shown at once below.
            let mut window =
                tauri::WebviewWindowBuilder::from_config(handle, &config)?.visible(false);
            if let Some(data) = freally_rpc::portable::data_dir() {
                window = window.data_directory(data.join("webview"));
            }
            window.build()?; // Free signed auto-updater (ed25519/minisign). Desktop-only —
            // the updater plugin has no mobile target, so guard the
            // registration. Endpoints + pubkey live in tauri.conf.json;
            // CI signs the artifacts via TAURI_SIGNING_PRIVATE_KEY.
            //
            // SRC-M17 — off in portable mode. The updater applies an
            // *installer* (NSIS/MSI on Windows, a bundle swap on macOS);
            // pointing that at a USB stick would install the app onto the
            // host machine, which is the one thing a portable user is
            // trying to avoid. Portable installs update by replacing the
            // folder.
            #[cfg(desktop)]
            if !freally_rpc::portable::is_active() {
                handle.plugin(tauri_plugin_updater::Builder::new().build())?;
            }
            // Boot the daemon + RPC client on a background thread so the
            // Tauri setup hook returns immediately and the window can
            // appear right away. Blocking the setup hook on a 10-15s
            // canonical-store replay would trip Windows' GUI watchdog and
            // kill the process before any HWND is created.
            // Commands that route through the daemon check
            // `daemon::require()` and surface `daemon::NOT_READY` until the
            // background boot finishes; the TS side retries.
            //
            // A boot that fails leaves every command saying that for good,
            // so the failure is kept as a reportable fault under those
            // words: the next error the person sees offers the report.
            // Before the boot thread: it reads the saved settings the moment
            // the indexer is up.
            app.manage(SettingsStore::new(handle));
            // The Freally intro (owner, 2026-11-17): its window plays first and hands over to
            // this one; when it does not play, the app shows at once.
            if !splash::open(handle) {
                splash::hand_over(handle);
            }
            let boot_handle = handle.clone();
            std::thread::Builder::new()
                .name("freally-daemon-boot".into())
                .spawn(move || {
                    // Not before the person has agreed (S-39).
                    eula::wait_until_accepted(&boot_handle);
                    match report::catching(|| daemon::Daemon::boot(&boot_handle)) {
                        Ok(Ok(d)) => {
                            let d = Arc::new(d);
                            daemon::install(d.clone());
                            tracing::info!("freally daemon ready");
                            // A plain thread, not the async runtime's: it may wait here.
                            tauri::async_runtime::block_on(tell_saved_settings(&boot_handle));
                            daemon::keep_alive(d, boot_handle.clone());
                        }
                        Ok(Err(e)) => {
                            tracing::error!(error = %e, "daemon boot failed");
                            report::indexer_not_started(&format!("{e:#}"));
                        }
                        Err(panicked) => {
                            tracing::error!(error = %panicked, "daemon boot panicked");
                            report::indexer_not_started(&panicked);
                        }
                    }
                })
                .expect("failed to spawn daemon-boot thread");

            app.manage(BookmarksStore::new(handle));
            app.manage(KnownPaths::new());
            app.manage(run_history::RunHistoryStore::new(handle));
            app.manage(remote::RemoteStore::new(handle));
            app.manage(tray::TrayState::default());

            #[cfg(target_os = "macos")]
            {
                let menu = native_menu::build_app_menu(handle)?;
                app.set_menu(menu)?;
            }
            native_menu::register_menu_event_relay(handle);

            // The setting's chord, never the built-in one: the Keyboard panel
            // is where a person chooses it, and reads whether it worked.
            let chord = app
                .state::<SettingsStore>()
                .state
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .hotkey
                .clone();
            if let Err(e) = hotkey::register(handle, &chord) {
                tracing::warn!("global hotkey `{chord}` registration failed: {e}");
            }
            if let Err(e) = url_protocol::register(handle) {
                tracing::warn!("freally:// registration failed: {e}");
            }

            Ok(())
        })
        .invoke_handler(handled(tauri::generate_handler![
            app_exit,
            // Version + portable-mode status, read from the process.
            commands::app_env::app_environment,
            // "Report this" (owner, 2026-10-01) — a fault the person was
            // shown, or a crash, opened as a signed report page in their
            // browser. Nothing here sends anything.
            report::report_offered,
            report::report_find,
            report::report_open,
            report::report_pending,
            report::report_kept_crash,
            report::report_simulate_crash,
            report::report_force_crash,
            // TASK-UP1 — check reports, install acts. Split so that
            // looking never commits you to installing.
            updates::updates_check,
            updates::updates_install,
            // Real-but-local: parse runs in-process at keystroke rate.
            commands::query::query_parse,
            // SRC-M20 regex builder — same engine as the executor.
            commands::regex_test::regex_test,
            // Options › Fonts & Colors: the installed families, from the
            // system, so the page never asks the webview (a browser prompt).
            commands::fonts::fonts_installed,
            // The first-run EULA gate (the fleet's one form, the eula-kit).
            eula::eula_status,
            eula::eula_accept,
            eula::eula_decline_quit,
            // The Freally intro's hand-over, and whether it has played through.
            splash::splash_finished,
            splash::splash_seen,
            // Daemon-routed query lifecycle.
            commands::query::query_run,
            commands::query::query_cancel,
            commands::query::query_lens_timings,
            commands::query::query_stats,
            // Daemon-routed index controls.
            commands::index_state::index_state,
            commands::index_state::index_health,
            commands::index_state::index_permissions,
            commands::index_state::index_verify,
            commands::index_state::index_compact,
            commands::index_state::index_rebuild,
            // Bookmarks (UI-side persistence).
            commands::bookmarks::bookmarks_list,
            commands::bookmarks::bookmarks_save,
            commands::bookmarks::bookmarks_delete,
            commands::bookmarks::bookmarks_rename,
            // Daemon-routed extractors panel.
            commands::extractors::extractors_list,
            commands::extractors::extractors_set_mode,
            // Settings (UI-side persistence + apply hooks for index-affecting fields).
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::settings::settings_reset,
            commands::settings::settings_apply_to_daemon,
            // Build 9 (TASK-050): Search › Organize Macros checks before it saves.
            commands::settings::macros_check,
            hotkey::hotkey_status,
            // File operations (mostly UI-side, preview/thumbnail dispatch to host).
            commands::files::files_open,
            commands::files::files_reveal,
            commands::files::logs_open_folder,
            commands::files::files_copy_path,
            commands::files::files_copy_name,
            commands::files::files_delete,
            commands::files::files_thumbnail,
            commands::files::files_preview,
            commands::files::files_copy_text,
            commands::files::files_go_to,
            // SRC-M19 — macOS-only escape hatch out of the modal.
            commands::files::quick_look_native,
            // SRC-M18 inline media playback.
            commands::media::media_waveform,
            commands::media::media_bytes,
            // Build 1 (SRC-M03) file-list interop.
            commands::file_lists::file_list_export,
            commands::file_lists::file_list_import,
            // Options › Backup and File Lists: a text file where the person picks.
            commands::text_files::text_file_save,
            commands::text_files::text_file_open,
            // Build 9 (TASK-051): snapshots of a search's results.
            commands::snapshots::snapshots_take,
            commands::snapshots::snapshots_list,
            commands::snapshots::snapshots_compare,
            commands::snapshots::snapshots_delete,
            // Build 9 (TASK-052): monitors, a search kept watching.
            commands::monitors::monitors_add,
            commands::monitors::monitors_list,
            commands::monitors::monitors_open,
            commands::monitors::monitors_delete,
            // Build 1 result verbs — SRC-M04 / M05 / M06.
            commands::shell_verbs::open_with_candidates,
            commands::shell_verbs::open_with,
            commands::shell_verbs::copy_file_contents,
            commands::shell_verbs::copy_files_as_objects,
            commands::shell_verbs::copy_path_list,
            commands::shell_verbs::open_terminal_here,
            commands::shell_verbs::run_custom_command,
            // Build 1 (SRC-M01) hit-in-context viewer.
            commands::content_view::content_document,
            // Phase 12 daemon-routed Settings → Indexes panels.
            commands::volumes::volumes_list,
            commands::volumes::volumes_update,
            commands::volumes::catalogs_list,
            // Build 13 (TASK-069): Options › Indexes › Catalogues.
            commands::volumes::catalogs_rename,
            commands::volumes::catalogs_stats,
            commands::volumes::catalogs_forget,
            commands::rename::files_rename_preview,
            commands::rename::files_rename_apply,
            commands::rename::ops_undo,
            commands::rename::ops_redo,
            commands::rename::ops_list,
            // Build 8: tags, notes and collections, kept by the indexer.
            commands::annotations::annotations_get,
            commands::annotations::annotations_tags,
            commands::annotations::annotations_note,
            commands::annotations::collections_add,
            commands::annotations::collections_remove,
            commands::annotations::collections_rename,
            commands::annotations::collections_delete,
            commands::volumes::volumes_recreate_journal,
            commands::volumes::volumes_reset_stream,
            commands::volumes::volumes_upgrade_fanotify,
            commands::volumes::volumes_remove,
            commands::folders::folders_list,
            commands::folders::folders_add,
            commands::folders::folders_remove,
            commands::folders::folders_update,
            commands::folders::folders_rescan,
            commands::folders::folders_rescan_all,
            commands::excludes::excludes_get,
            commands::excludes::excludes_set,
            // Build 13 (TASK-070): the server another PC searches, run by the indexer.
            commands::network::network_status,
            commands::network::network_start,
            commands::network::network_stop,
            commands::network::network_new_token,
            // Build 13 (TASK-071): another PC's Sourcerer, searched from this window.
            remote::remote_probe,
            remote::remote_connect,
            remote::remote_disconnect,
            remote::remote_active,
            remote::remote_known,
            remote::remote_forget,
            remote::remote_search,
            // Phase 12 daemon-routed Custom Extractors panel.
            commands::custom_extractors::custom_extractors_list,
            commands::custom_extractors::custom_extractors_set_trusted,
            commands::custom_extractors::custom_extractors_refresh_hashes,
            // Phase 12 daemon-routed History panel.
            commands::history::history_get,
            commands::history::history_set,
            commands::history::history_clear,
            // Real shell-extracted icons for result rows.
            commands::icons::icon_for_ext,
            // Build 10 (TASK-056): File › New Search Window.
            search_windows::window_new_search,
            // Build 11 (TASK-060): the run history behind Sort by › Run Count and Date Run.
            run_history::run_history_get,
            run_history::run_history_clear,
            // Build 11 (TASK-061A): the tray icon's menu in the person's language.
            tray::tray_labels,
        ]))
        .build(tauri::generate_context!())
        .expect("error while building Freally Sourcerer")
        .run(|app, event| match event {
            // The app's own indexer leaves with it (`daemon::stop_on_exit`).
            tauri::RunEvent::Exit => daemon::stop_on_exit(),
            // Record 101 (the owner, 2026-12-05): with *Run in background* ticked and the tray
            // icon there to come back by, closing the first window hides it, and the app and its
            // indexer go on in the tray until File › Exit or the menu's Exit.
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::CloseRequested { api, .. },
                ..
            } if label == splash::MAIN_WINDOW && tray::hides_on_close(app) => {
                api.prevent_close();
                if let Some(window) = app.get_webview_window(&label) {
                    let _ = window.hide();
                }
            }
            // Build 10 (TASK-056): the search windows go with the first window, so the app still
            // ends with it.
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::Destroyed,
                ..
            } if label == splash::MAIN_WINDOW => search_windows::close_with_the_first(app),
            _ => {}
        });
}

/// Whether the app leg keeps `what` from leaving the window: in the build the
/// leg drives (feature `e2e`), a file, folder or page the app would open
/// outside its window is noted and never opened on the owner's screen
/// (`e2e.rs`). Never, in a shipped build.
#[cfg(feature = "e2e")]
pub(crate) fn kept_by_the_leg(what: &str) -> bool {
    e2e::opened(what);
    true
}

#[cfg(not(feature = "e2e"))]
pub(crate) fn kept_by_the_leg(_what: &str) -> bool {
    false
}

/// In the build the leg drives, the answer to a native dialog the backend
/// would open (a file to pick or save, a question), from the leg's queue
/// (`e2e.rs`); `None` everywhere else, and the real dialog opens.
#[cfg(feature = "e2e")]
pub(crate) fn dialog_kept_by_the_leg() -> Option<Result<serde_json::Value, String>> {
    Some(e2e::dialog_answer())
}

#[cfg(not(feature = "e2e"))]
pub(crate) fn dialog_kept_by_the_leg() -> Option<Result<serde_json::Value, String>> {
    None
}
/// The app's commands, as Tauri calls them: in every shipped build, the
/// handler itself. In the app leg's build (feature `e2e`) every command
/// handled is noted for the leg, and the leg's own doors answer first.
#[cfg(not(feature = "e2e"))]
fn handled<R: tauri::Runtime>(
    commands: impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static,
) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    commands
}

#[cfg(feature = "e2e")]
fn handled<R: tauri::Runtime>(
    commands: impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static,
) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    fn typed<R: tauri::Runtime, F: Fn(tauri::ipc::Invoke<R>) -> bool>(f: F) -> F {
        f
    }
    let doors = typed::<R, _>(tauri::generate_handler![
        e2e::e2e_answer_dialog,
        e2e::e2e_commands,
        e2e::e2e_faults,
        e2e::e2e_main_shown,
        e2e::e2e_mark,
        e2e::e2e_opened,
        e2e::e2e_tray,
        e2e::e2e_tray_press
    ]);
    move |invoke| {
        let name = invoke.message.command().to_owned();
        if name.starts_with("e2e_") {
            return doors(invoke);
        }
        e2e::handled(&name);
        commands(invoke)
    }
}
