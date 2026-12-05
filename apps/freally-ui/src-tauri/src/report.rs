//! "Report this" (owner, 2026-10-01): a failure of the app the person was
//! shown, or a crash, offered to them as a report on Freally Sourcerer's
//! report page, `https://freallyproducts.com/freally-sourcerer/report/`.
//!
//! This replaces TASK-BR1's reporter, which opened a pre-filled GitHub
//! issue, Gmail draft or `mailto:` draft from Help → Report a Bug. All three
//! are gone, and so is the menu item: a report is offered only beside an
//! error the app made or after a crash, and it goes only through the report
//! page, where the person decides.
//!
//! `freally-report` (Freally MIDI Master `shared-v7`) makes the report — the
//! facts, signed, as the report page's address — and keeps a panic for the
//! next launch. This module decides **when** Sourcerer offers one. It is
//! Freally MIDI Master's `plugin/src/report.rs`, adapted the way that one
//! adapted Freally Flipcopy's: this app's errors are sentences, not keys.
//!
//! - ⛔ **Only for a failure of the app, never a refusal of the person's
//!   input.** Every `Err(String)` a command answers with is a refusal — a
//!   query that does not parse, a name too long, a path the daemon never
//!   returned, a file the OS will not let anyone read — *unless* a fault was
//!   kept for it here: by [`fault`], called only where the app itself failed,
//!   by `Daemon::call` for the indexer's own failures ([`indexer_failed`]),
//!   or for an indexer that never started ([`indexer_not_started`]).
//!   [`REPORTABLE`] is the one list of what those are, pinned by name.
//! - ⛔ **The page holds an id, never the facts.** Where an error was made
//!   (`file:line:col`, from `#[track_caller]`) is kept here, in a bounded
//!   ledger of recent faults ([`MAX_FAULTS`]). The page asks for the id of
//!   the words it is showing (`report_find`) and opens it by that id
//!   (`report_open`); this signs what the ledger holds. A page cannot say
//!   where the app failed.
//! - ⛔ **A development build without a key offers nothing; a release build needs none** (since 2026-12-03, `freally-report` `shared-v35`, now Freally Bugs' `report-v1`: nothing checks a signature, so there is no key to keep) ([`Key::from_build`]): every
//!   development and CI build has none, so no fault is kept, no Report
//!   button appears and no crash is kept. Only `cargo run -p xtask --
//!   release` builds with one.
//! - ⛔ **Nothing is sent, and there is no network code here.** Reporting
//!   asks the operating system to open the report page in the person's
//!   browser ([`open_page`], which refuses every other address); the page
//!   shows the facts read-only and only the person presses Send.
//! - ⚠ **No local path leaves the machine.** A location is cleaned by
//!   `freally_report::clean_location`; a message keeps only the file name of
//!   every path in it ([`file_names_only`], the owner, 2026-12-04), and the
//!   home folder and account name, in every spelling TASK-BR1's scrub caught,
//!   wherever else they appear ([`without_home`]).
//!
//! # Crashes, and the panics the app survives
//!
//! This crate builds `panic = "unwind"` — it sits outside the workspace and
//! has no release profile of its own — so a panic stops the app only on the
//! **main thread**, where it unwinds into the webview's callbacks and the
//! process aborts. A panic anywhere else (an `async` command, a
//! `spawn_blocking` job, the daemon's boot thread) is caught by tokio or ends
//! its thread, and the app goes on. `freally_report::crash::install` keeps
//! *every* panic for the next launch, so [`keep_crashes`] chains it with one
//! rule: ⛔ **a panic off the main thread is a fault, not a crash** — the app
//! failed, but it did not stop, and the next launch must not say it did.
//! Where such a panic's words reach the screen, [`catching`] gives the
//! command those words.

use std::collections::VecDeque;
use std::io;
use std::panic::{self, AssertUnwindSafe, Location};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock, PoisonError};
use std::thread::ThreadId;

use freally_report::{Facts, Key, Kind, crash};
use freally_rpc::RpcError;
use serde::Serialize;

/// The product's slug on the report page and in the backend.
pub const SLUG: &str = "sourcerer";

/// The most faults kept for `report_open`; the oldest goes first.
pub const MAX_FAULTS: usize = 16;

/// What a report says a fault was — the `type` on the report page.
pub mod faults {
    /// The indexer (`freally-indexd`) failed a call: the connection to it
    /// broke, it answered with an internal error of its own, or the two
    /// sides disagreed on a message's shape ([`super::is_indexer_failure`]).
    pub const INDEXER: &str = "indexer.failed";
    /// The indexer could not be started at all, so every command answers
    /// `daemon::NOT_READY` from then on.
    pub const INDEXER_NOT_STARTED: &str = "indexer.notStarted";
    // ⚠ No "bad arguments" fault, as MIDI Master has: the one command that
    // could make one, `settings_set`, also takes a settings backup the
    // person imports (Settings → Backup) straight from their file, so a key
    // it does not know is as likely theirs as the page's.
    /// An OS facility the app asked for would not start or answer: the
    /// opener, the clipboard, Open With, the terminal, Quick Look.
    pub const OS_FAILED: &str = "os.failed";
    /// A file list the app could not write where the person chose.
    pub const EXPORT_FAILED: &str = "export.writeFailed";
}

/// ⛔ **The faults that are the app's failures** — the only errors that
/// offer a Report button (a panic the app survived is the other kind of
/// fault, and keeps the type `freally_report::crash` gives it). Every other
/// error a command answers with is a refusal and never offers one.
/// `the_reportable_faults_are_the_apps_failures` pins this list by name, and
/// `every_reportable_fault_is_made_somewhere` holds each one to a real call
/// site.
pub const REPORTABLE: [&str; 4] = [
    faults::INDEXER,
    faults::INDEXER_NOT_STARTED,
    faults::OS_FAILED,
    faults::EXPORT_FAILED,
];

/// Whether `error_type` is one of the app's failures.
pub fn reportable(error_type: &str) -> bool {
    REPORTABLE.contains(&error_type)
}

/// The key this build was made with — `FREALLY_REPORT_KEY` at compile time,
/// which only `cargo run -p xtask -- release` sets — read once.
pub fn build_key() -> Option<Key> {
    static KEY: OnceLock<Option<Key>> = OnceLock::new();
    KEY.get_or_init(|| Key::from_build(option_env!("FREALLY_REPORT_KEY")))
        .clone()
}

/// `debug` or `release`: what a report says this build is.
pub const BUILD: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

/// What a report says Sourcerer was running as: installed, or portable off
/// a stick (SRC-M17), whose paths and daemon are its own.
fn host() -> &'static str {
    if freally_rpc::portable::is_active() {
        "portable"
    } else {
        "installed"
    }
}

/// The facts every report from this build shares. The version is this
/// crate's, which `phase_13_packaging` holds equal to `tauri.conf.json`'s —
/// the one the installer and the updater go by.
fn facts() -> Facts {
    Facts::new(SLUG, env!("CARGO_PKG_VERSION"), BUILD, host())
}

/// A crash kept from an earlier run (`report_pending`), for the banner that
/// offers to report it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingCrash {
    pub message: String,
    /// Where it failed, `file:line:col`, with no local path in it.
    pub location: String,
    /// Unix seconds.
    pub time: u64,
}

/// A fault the page was shown, kept so `report_open` can sign it.
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    pub id: u32,
    /// The words the page was given — what `report_find` matches.
    pub shown: String,
    pub facts: Facts,
}

/// How a report page is opened: the OS's browser, or a test's recorder.
pub type Opener = Arc<dyn Fn(&str) -> io::Result<()> + Send + Sync>;

/// The faults this process made, and the key that signs them.
///
/// ⚠ **One ledger for the process ([`global`]).** A fault is made deep inside
/// a daemon call or a shell verb, none of which can see a window, and the
/// app has one.
pub struct Reports {
    key: Option<Key>,
    /// Where a crash is kept (`crash-pending.json`) — the app's data folder,
    /// known from setup on ([`keep_crashes`]).
    crash_dir: OnceLock<PathBuf>,
    faults: Mutex<VecDeque<Fault>>,
    next: AtomicU32,
    open: Opener,
}

/// ⛔ Never the key: a `Debug` must not print the secret.
impl std::fmt::Debug for Reports {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reports")
            .field("offered", &self.offered())
            .finish_non_exhaustive()
    }
}

/// The process's ledger, with this build's key.
///
/// ⚠ **Under `cfg(test)` it holds a test key and opens nothing**, so a unit
/// test can see a real call site keep its fault, and no test ever starts a
/// browser.
pub fn global() -> &'static Reports {
    static GLOBAL: OnceLock<Reports> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        #[cfg(not(test))]
        {
            Reports::new(build_key())
        }
        #[cfg(test)]
        {
            Reports::opening_with(Some(tests::key()), Arc::new(|_: &str| Ok(())))
        }
    })
}

/// ⛔ **Make `message` a reportable fault of type `error_type`, here** — the
/// door an error becomes the app's failure through. `#[track_caller]`: the
/// report names the line that called this. The message comes back
/// unchanged, for the `Err` it goes on to be.
///
/// ⚠ **Call it where the final words are made.** The page finds a fault by
/// the exact text it was shown, so a fault whose message a caller then
/// rewords is a fault no page can find.
#[track_caller]
pub fn fault(error_type: &'static str, message: impl Into<String>) -> String {
    fault_at(error_type, message, Location::caller())
}

/// [`fault`], made at `at` — for a `#[track_caller]` helper that only
/// shapes errors for its callers (`shell_verbs::os_result`), so the report
/// names the caller's line rather than the helper's. ⚠ A closure inside such
/// a helper is not `#[track_caller]` itself: the helper takes
/// `Location::caller()` on entry and hands it here.
pub fn fault_at(
    error_type: &'static str,
    message: impl Into<String>,
    at: &'static Location<'static>,
) -> String {
    let message = message.into();
    global().record(Kind::Error, error_type, &message, at);
    message
}

/// Whether the indexer's `error` is the app failing rather than a refusal.
///
/// The connection breaking, a reply that is not a reply, and the daemon's
/// own internal errors are failures; a query that does not parse
/// (`INVALID_PARAMS`), a volume or folder that is not registered, an index
/// the integrity policy has closed, a daemon shutting down and a cancelled
/// request are answers. ⚠ No wildcard: a new variant has to be decided.
pub fn is_indexer_failure(error: &RpcError) -> bool {
    use freally_rpc::error::codes;
    match error {
        RpcError::Io(_)
        | RpcError::Frame(_)
        | RpcError::Json(_)
        | RpcError::PeerRejected(_)
        | RpcError::TransportClosed
        | RpcError::MethodNotFound { .. }
        | RpcError::InvalidResponse
        | RpcError::Other(_) => true,
        RpcError::Remote { code, .. } => matches!(
            *code,
            codes::INTERNAL_ERROR
                | codes::PARSE_ERROR
                | codes::INVALID_REQUEST
                | codes::METHOD_NOT_FOUND
        ),
        RpcError::Canceled => false,
    }
}

/// A daemon call's `error`, kept as a fault made at `at` when it is the
/// indexer's own failure. Called by `Daemon::call`, which is
/// `#[track_caller]`, so `at` is the command that asked. The words are the
/// error's own: what a command shows with `e.to_string()`.
pub fn indexer_failed(error: &RpcError, at: &'static Location<'static>) {
    if is_indexer_failure(error) {
        global().record(Kind::Error, faults::INDEXER, &error.to_string(), at);
    }
}

/// The daemon could not be started (`lib.rs`, the boot thread), for `why`.
///
/// Every command answers [`crate::daemon::NOT_READY`] from now on, so that
/// is what the fault is kept under — the words the page will be showing —
/// while the facts say why. Before a boot has failed those words are only
/// "still starting", and no fault answers for them.
#[track_caller]
pub fn indexer_not_started(why: &str) -> Option<u32> {
    global().record_shown(
        Kind::Error,
        faults::INDEXER_NOT_STARTED,
        crate::daemon::NOT_READY,
        why,
        Location::caller(),
    )
}

/// The words a command shows for a panic it survived — the words the panic
/// hook keeps that panic's fault under, so the page can find it.
pub fn panic_words(message: &str) -> String {
    format!("internal error: {message}")
}

/// Run `work`, catching a panic in it: `Err` with [`panic_words`].
///
/// The panic hook has already made the panic a fault, at the panic's own
/// place, under those same words ([`keep_crashes`]) — this only hands them to
/// the command, for an error the page can offer to report.
///
/// ⚠ **Only off the main thread** (a `spawn_blocking` job, a spawned thread).
/// On the main thread a panic is a crash whoever catches it, and the hook
/// keeps it as one. ⚠ The work is asserted unwind safe: a caught panic ends
/// the job that panicked, and nothing it held is used again.
pub fn catching<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    panic::catch_unwind(AssertUnwindSafe(work))
        .map_err(|payload| panic_words(&payload_message(&*payload)))
}

/// A panic's message, as `freally_report::crash` reads it.
fn payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".to_owned())
}

/// The thread the event loop runs on, where a panic stops the app —
/// recorded by [`keep_crashes`], from setup.
static MAIN_THREAD: Mutex<Option<ThreadId>> = Mutex::new(None);

/// Whether a panic on this thread stops the app.
///
/// ⚠ Called inside the panic hook, so it never waits: a lock held elsewhere
/// (only ever for an instant) reads as "it stops", which keeps the crash —
/// what the shared hook does on its own.
fn stops_the_app() -> bool {
    match MAIN_THREAD.try_lock() {
        Ok(guard) => {
            let main: Option<ThreadId> = *guard;
            main.is_none_or(|main| main == std::thread::current().id())
        }
        Err(_) => true,
    }
}

/// ⛔ **Keep crashes for the next launch** in `dir`, in a build that can
/// report one — and make every panic the app survives a fault instead.
/// Called once, from setup, on the main thread; before the daemon's boot
/// thread starts, so a panic there is covered too.
///
/// `crash::install` chains the panic hook already set (`lib.rs`, the one
/// that logs a panic), and the rule here chains that: a panic runs the
/// survivor check last, after the crash is kept and logged.
pub fn keep_crashes(dir: PathBuf) {
    forget_legacy_crashes(&dir);
    let reports = global();
    let _ = reports.crash_dir.set(dir.clone());
    if !reports.offered() {
        return;
    }
    *MAIN_THREAD.lock().unwrap_or_else(PoisonError::into_inner) = Some(std::thread::current().id());
    install_hook(reports, &dir);
}

/// The hook, once per process.
fn install_hook(reports: &'static Reports, dir: &Path) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        crash::install(dir, facts());
        let previous = panic::take_hook();
        let dir = dir.to_path_buf();
        panic::set_hook(Box::new(move |info| {
            let earlier = crash::pending(&dir);
            previous(info);
            if !stops_the_app() {
                reports.survived(&dir, earlier);
            }
        }));
    });
}

/// TASK-BR1 kept each crash as `crash-<millis>.txt` in this folder, for a
/// dialog that no longer exists. Nothing reads them now, so they are
/// forgotten rather than left there for good. `crash-pending.json` is not
/// one of them.
fn forget_legacy_crashes(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("crash-") && name.ends_with(".txt") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

impl Reports {
    pub fn new(key: Option<Key>) -> Self {
        Self::opening_with(key, Arc::new(open_page))
    }

    /// No key: nothing is ever offered.
    pub fn off() -> Self {
        Self::new(None)
    }

    /// As [`Reports::new`], opening report pages with `open` (a test's recorder).
    pub fn opening_with(key: Option<Key>, open: Opener) -> Self {
        Self {
            key,
            crash_dir: OnceLock::new(),
            faults: Mutex::default(),
            next: AtomicU32::new(1),
            open,
        }
    }

    /// These reports, keeping crashes in `dir`.
    pub fn keeping_crashes_in(self, dir: PathBuf) -> Self {
        let _ = self.crash_dir.set(dir);
        self
    }

    /// Whether this build can make a report at all.
    pub fn offered(&self) -> bool {
        self.key.is_some()
    }

    fn faults(&self) -> MutexGuard<'_, VecDeque<Fault>> {
        self.faults.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keep a fault the page was shown as `shown`, made at `at`; its id. None
    /// in a build that cannot report, and for a type that is not one of the
    /// app's failures. The oldest goes past [`MAX_FAULTS`].
    pub fn record(
        &self,
        kind: Kind,
        error_type: &str,
        shown: &str,
        at: &Location<'_>,
    ) -> Option<u32> {
        self.record_shown(kind, error_type, shown, shown, at)
    }

    /// [`Reports::record`], where the facts' message is not the words shown.
    fn record_shown(
        &self,
        kind: Kind,
        error_type: &str,
        shown: &str,
        message: &str,
        at: &Location<'_>,
    ) -> Option<u32> {
        debug_assert!(reportable(error_type), "{error_type} is not in REPORTABLE");
        // The app leg's guard sees every fault, signed or not (`e2e.rs`).
        #[cfg(feature = "e2e")]
        crate::e2e::saw(
            error_type,
            shown,
            &format!("{}:{}:{}", at.file(), at.line(), at.column()),
        );
        if !self.offered() || !reportable(error_type) {
            return None;
        }
        let location = freally_report::clean_location(at.file(), at.line(), at.column());
        let facts = facts().failure(kind, error_type, &without_home(message), &location);
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        push_bounded(
            &mut self.faults(),
            Fault {
                id,
                shown: shown.to_owned(),
                facts,
            },
        );
        Some(id)
    }

    /// ⛔ A panic this thread just had, which the app survives: the crash
    /// hook kept it for the next launch, but the app did not stop — so the
    /// crash kept before it (`earlier`), if any, is put back, or none is
    /// left, and the panic becomes a fault at its own place, under
    /// [`panic_words`].
    ///
    /// ⚠ Inside the panic hook: it never panics and never waits on a lock.
    fn survived(&self, dir: &Path, earlier: Option<Facts>) {
        let thread = format!(
            "panic in thread '{}'",
            std::thread::current().name().unwrap_or("unnamed")
        );
        // ⚠ this thread's, or another's crash is not this panic to clear
        let Some(panicked) = crash::pending(dir)
            .filter(|kept| kept.kind == Kind::Panic && kept.error_type == thread)
        else {
            return;
        };
        match &earlier {
            Some(earlier) => {
                let _ = crash::write(dir, earlier);
            }
            None => crash::clear(dir),
        }
        #[cfg(feature = "e2e")]
        crate::e2e::saw(
            &panicked.error_type,
            &panic_words(&panicked.message),
            &panicked.location.to_string(),
        );
        let Ok(mut faults) = self.faults.try_lock() else {
            return;
        };
        let facts = facts().failure(
            Kind::Panic,
            &panicked.error_type,
            &without_home(&panicked.message),
            &panicked.location,
        );
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        push_bounded(
            &mut faults,
            Fault {
                id,
                shown: panic_words(&panicked.message),
                facts,
            },
        );
    }

    /// `report_find`: the newest fault the page was shown as `shown` — none
    /// for a refusal, or in a build that cannot report.
    pub fn find(&self, shown: &str) -> Option<u32> {
        if !self.offered() || shown.is_empty() {
            return None;
        }
        self.faults()
            .iter()
            .rev()
            .find(|fault| fault.shown == shown)
            .map(|fault| fault.id)
    }

    /// The fault kept under `id`.
    pub fn fault(&self, id: u32) -> Option<Fault> {
        self.faults().iter().find(|fault| fault.id == id).cloned()
    }

    /// `report_open`: the fault kept under `id`, signed, opened on the report
    /// page in `lang` (the app's language).
    pub fn open(&self, id: u32, lang: &str) -> Result<(), String> {
        let key = self.key.as_ref().ok_or_else(unavailable)?;
        let fault = self.fault(id).ok_or_else(unavailable)?;
        (self.open)(&freally_report::url(&fault.facts, key, lang)).map_err(|_| unavailable())
    }

    /// The crash kept from an earlier run, if this build keeps crashes.
    fn kept(&self) -> Option<Facts> {
        if !self.offered() {
            return None;
        }
        crash::pending(self.crash_dir.get()?)
    }

    /// `report_pending`: the crash kept from an earlier run — none in a
    /// build that cannot report it.
    pub fn pending(&self) -> Option<PendingCrash> {
        let kept = self.kept()?;
        Some(PendingCrash {
            message: without_home(&kept.message),
            location: kept.location,
            time: kept.time,
        })
    }

    /// `report_kept_crash`: report the kept crash (`send`) — then, or
    /// instead, forget it. A report the OS would not open is kept, to try
    /// again.
    pub fn kept_crash(&self, send: bool, lang: &str) -> Result<(), String> {
        if send {
            let key = self.key.as_ref().ok_or_else(unavailable)?;
            let mut kept = self.kept().ok_or_else(unavailable)?;
            kept.message = without_home(&kept.message);
            (self.open)(&freally_report::url(&kept, key, lang)).map_err(|_| unavailable())?;
        }
        if let Some(dir) = self.crash_dir.get() {
            crash::clear(dir);
        }
        Ok(())
    }

    /// The Logs & Debug drills (TASK-BR1's, kept): a crash kept on purpose,
    /// so the crash → relaunch → report loop can be walked without a real
    /// fault. The report itself says TEST CRASH. Whether one was kept —
    /// never in a build that cannot report it.
    #[track_caller]
    fn drill(&self) -> bool {
        let Some(dir) = self.crash_dir.get().filter(|_| self.offered()) else {
            return false;
        };
        let here = Location::caller();
        let kept = facts().failure(
            Kind::Crash,
            "test.crash",
            "TEST CRASH — kept on purpose from Settings → Logs & Debug. No real fault occurred.",
            &freally_report::clean_location(here.file(), here.line(), here.column()),
        );
        crash::write(dir, &kept).is_ok()
    }
}

/// `faults` with `fault` at its end, and never more than [`MAX_FAULTS`].
fn push_bounded(faults: &mut VecDeque<Fault>, fault: Fault) {
    while faults.len() >= MAX_FAULTS {
        faults.pop_front();
    }
    faults.push_back(fault);
}

/// The report's own refusal. ⚠ Never a fault: a Report button that could not
/// open is not itself a thing to report.
fn unavailable() -> String {
    "the report page could not be opened".to_owned()
}

/// Opens a report page in the person's browser.
///
/// Off Windows this is `freally_report::open`. On Windows it is that check
/// and that call, made through System32's own `rundll32.exe`: a bare
/// `Command::new("rundll32.exe")` searches the folder this executable sits
/// in first, and a portable install puts that in user-writable places
/// (`shell_actions::system32` says why that matters).
fn open_page(url: &str) -> io::Result<()> {
    if crate::kept_by_the_leg(&format!("report page {url}")) {
        return Ok(());
    }
    #[cfg(windows)]
    {
        if !is_report_page(url) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a Freally report page",
            ));
        }
        // ⚠ Not `cmd /c start`: the `&` in the fragment would split the line.
        std::process::Command::new(crate::shell_actions::system32("rundll32.exe"))
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn()
            .map(drop)
    }
    #[cfg(not(windows))]
    {
        freally_report::open(url)
    }
}

/// `freally_report::open`'s rule: a page on the docs site, with nothing a
/// command line could split.
#[cfg(any(windows, test))]
fn is_report_page(url: &str) -> bool {
    url.starts_with(&format!("{}/", freally_report::SITE))
        && !url.chars().any(|c| c.is_whitespace() || c == '"')
}

/// `text` with every path cut to its file name ([`file_names_only`]), then the
/// home folder written `~`, and the account name, wherever
/// it is a whole path component, written `<user>`: a path in an error, or a
/// panic's message, can name the person, and a report carries no local
/// path (`freally_report::clean_location` does the same for a location).
///
/// Every spelling TASK-BR1's scrub caught: as the OS gives it, with forward
/// slashes, with the doubled backslashes `{:?}` writes — and in any ASCII
/// case, since Windows paths are case-insensitive and this app lowercases
/// them all over (the query executor, the volume map, the index).
pub fn without_home(text: &str) -> String {
    without_homes(&file_names_only(text), &homes())
}

/// Every path in `text` cut down to its file name: `D:\Clients\Acme\a.docx`
/// becomes `<path>\a.docx`, `\\nas\share\b.txt` `<path>\b.txt`,
/// `/srv/data/c.txt` `<path>/c.txt`. A report goes out as a public GitHub
/// issue, and the folders around a file (a drive, a share, a client's name)
/// are the person's own (the owner, 2026-12-04: "File names only"; Gemini's
/// review, S-38). A web address is left as it is.
///
/// A path starts at a drive (`X:\`), a share (`\\`), the home (`~\`) or a
/// `/` that follows a space, a quote or a bracket. Its folders run to each
/// separator (a folder's name may hold spaces); its file name runs to a
/// space, a quote, a bracket or the end.
pub(crate) fn file_names_only(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let is_sep = |c: char| c == '\\' || c == '/';
    let ends_part = |c: char| {
        matches!(
            c,
            '"' | '\'' | '`' | '<' | '>' | '|' | ')' | ']' | '}' | '\n' | '\r' | '\t'
        )
    };
    let ends_name = |c: char| c.is_whitespace() || ends_part(c) || matches!(c, ',' | ';');
    let starts_after = |i: usize| {
        i == 0
            || chars[i - 1].is_whitespace()
            || matches!(chars[i - 1], '"' | '\'' | '`' | '(' | '[' | '{' | '=')
    };
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = |k: usize| chars.get(i + k).copied().unwrap_or('\0');
        // Where the folders begin, past the path's own start.
        let body =
            if c.is_ascii_alphabetic() && next(1) == ':' && is_sep(next(2)) && starts_after(i) {
                Some(i + 3)
            } else if starts_after(i)
                && ((c == '\\' && next(1) == '\\' && next(2).is_alphanumeric())
                    || (c == '~' && is_sep(next(1))))
            {
                // A share (`\\host`) or the home (`~\`).
                Some(i + 2)
            } else if c == '/'
                && next(1) != '/'
                && (next(1).is_alphanumeric() || matches!(next(1), '.' | '_'))
                && starts_after(i)
            {
                Some(i + 1)
            } else {
                None
            };
        let Some(mut at) = body else {
            out.push(c);
            i += 1;
            continue;
        };
        let mut sep = if c == '/' { '/' } else { chars[at - 1] };
        loop {
            let part = at;
            while at < chars.len() && !is_sep(chars[at]) && !ends_part(chars[at]) {
                at += 1;
            }
            // A folder's name never ends in a space before its separator:
            // there the path ended and the text went on (`x and /tmp/…`).
            let folder = at < chars.len()
                && is_sep(chars[at])
                && !(at > part && chars[at - 1].is_whitespace());
            if folder {
                sep = chars[at];
                at += 1;
                continue;
            }
            // The last part: the file name, to a space or the end.
            let mut name_end = part;
            while name_end < at && !ends_name(chars[name_end]) {
                name_end += 1;
            }
            out.push_str("<path>");
            out.push(sep);
            out.extend(&chars[part..name_end]);
            i = name_end;
            break;
        }
    }
    out
}

/// `without_home` for the home folders given (the tests hand in a Linux or a Windows home on
/// either machine).
fn without_homes(text: &str, homes: &[String]) -> String {
    let mut out = text.to_owned();
    for home in homes {
        for spelling in spellings(home) {
            out = replace_whole_path_ignoring_case(&out, &spelling, "~");
        }
        // The last part after either separator, on every OS: `Path` splits on
        // the running OS's own, so on Linux a Windows home (`C:\Users\mike`)
        // was one name and the account stayed in the report (found by the
        // hosted Linux run, 2026-12-05).
        if let Some(user) = home
            .rsplit(['\\', '/'])
            .next()
            .filter(|name| !name.is_empty())
        {
            // A whole path component: after a separator, with nothing glued
            // on after it. It had to sit between two separators, so it stayed
            // where it ended a path (`D:\Users\mike`, `\\nas\mike`; Gemini's
            // review, S-38).
            for sep in ['\\', '/'] {
                out = replace_bounded_ignoring_case(
                    &out,
                    &format!("{sep}{user}"),
                    &format!("{sep}<user>"),
                    false,
                );
            }
        }
    }
    out
}

/// The home folders this process knows, without a trailing separator.
fn homes() -> Vec<String> {
    ["USERPROFILE", "HOME"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|home| {
            home.to_string_lossy()
                .trim_end_matches(['\\', '/'])
                .to_owned()
        })
        .filter(|home| !home.is_empty())
        .collect()
}

/// `home` as a message may spell it, longest first — so the doubled form
/// goes before the single one can take half of it.
fn spellings(home: &str) -> Vec<String> {
    let mut forms = vec![
        home.replace('\\', "\\\\"),
        home.replace('\\', "/"),
        home.to_owned(),
    ];
    forms.sort_by_key(|form| std::cmp::Reverse(form.len()));
    forms.dedup();
    forms
}

/// `text` with every `from` (ASCII case ignored) made `to` where it is a whole path: never glued to
/// a name before or after it, so the home `/root` is not the end of `/tmp/root` nor the start of
/// `/rootkit` (found by ci:linux, 2026-11-17). ⚠ A full stop is not glue: a home that ends a
/// sentence is still written `~` (a report carries no home, even at the cost of `~.old`).
fn replace_whole_path_ignoring_case(text: &str, from: &str, to: &str) -> String {
    replace_bounded_ignoring_case(text, from, to, true)
}

/// [`replace_whole_path_ignoring_case`], with nothing glued on after the match, and before it
/// only when `before` says so: a `from` that starts with a separator is bounded there already.
fn replace_bounded_ignoring_case(text: &str, from: &str, to: &str, before: bool) -> String {
    if from.is_empty() {
        return text.to_owned();
    }
    let glued = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '-'));
    // ⚠ ASCII lowering keeps every byte where it was: an index into one is an index into the other.
    let (lower, from_lower) = (text.to_ascii_lowercase(), from.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(&from_lower) {
        let (start, end) = (at + found, at + found + from.len());
        out.push_str(&text[at..start]);
        let whole = !(before && glued(text[..start].chars().next_back()))
            && !glued(text[end..].chars().next());
        out.push_str(if whole { to } else { &text[start..end] });
        at = end;
    }
    out.push_str(&text[at..]);
    out
}

// --- Tauri commands --------------------------------------------------------

/// Whether this build can report at all — the page hides the crash drills
/// in one that cannot.
#[tauri::command]
pub fn report_offered() -> bool {
    global().offered()
}

/// The report id of the fault the page is showing as `message`, if it is
/// one: `null` for a refusal, and in a build that cannot report.
#[tauri::command]
pub fn report_find(message: String) -> Option<u32> {
    global().find(&message)
}

/// Open the report page for fault `report`, in `lang`. Sends nothing.
#[tauri::command]
pub fn report_open(report: u32, lang: String) -> Result<(), String> {
    global().open(report, &lang)
}

/// The crash kept from the last run, if this build can report it.
#[tauri::command]
pub fn report_pending() -> Option<PendingCrash> {
    global().pending()
}

/// Report the kept crash (`send`), or forget it.
#[tauri::command]
pub fn report_kept_crash(send: bool, lang: String) -> Result<(), String> {
    global().kept_crash(send, &lang)
}

/// **Simulate a crash** — keep a test crash and go on. Drills the report
/// half: the banner can be brought up with `report_pending`.
#[tauri::command]
pub fn report_simulate_crash() {
    global().drill();
}

/// **Force a test crash** — keep a test crash, then exit. Drills the whole
/// loop: crash, relaunch, and the offer that should be waiting.
///
/// Exits through Tauri rather than `std::process::exit`, which would skip
/// `Daemon::drop` and abandon the indexer child — real data loss for a test
/// button that the webview, under this project's threat model the attacker,
/// can press. In a build that cannot report it keeps nothing and does not
/// exit.
#[tauri::command]
pub fn report_force_crash(app: tauri::AppHandle) {
    if global().drill() {
        app.exit(101);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A key for tests (never a product's).
    pub(crate) fn key() -> Key {
        Key::from_hex("k1", &"11".repeat(32)).unwrap()
    }

    /// Every report page asked for, in order.
    pub(crate) type Opened = Arc<Mutex<Vec<String>>>;

    /// Reports with a key, opening into a list.
    pub(crate) fn recording() -> (Reports, Opened) {
        let opened = Opened::default();
        let into = opened.clone();
        let reports = Reports::opening_with(
            Some(key()),
            Arc::new(move |url: &str| {
                into.lock().unwrap().push(url.to_owned());
                Ok(())
            }),
        );
        (reports, opened)
    }

    /// A folder of a test's own.
    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sourcerer-report-{name}-{}",
            freally_report::crash_id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The facts a report page was opened with: its `p`, decoded.
    pub(crate) fn facts_in(url: &str) -> serde_json::Value {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let p = url
            .split_once("#p=")
            .and_then(|(_, rest)| rest.split_once("&s="))
            .map(|(p, _)| p)
            .unwrap_or_else(|| panic!("no payload in {url}"));
        let (mut bits, mut count, mut bytes) = (0u32, 0, Vec::new());
        for c in p.bytes() {
            bits = (bits << 6) | ALPHABET.iter().position(|&a| a == c).unwrap() as u32;
            count += 6;
            if count >= 8 {
                count -= 8;
                bytes.push(((bits >> count) & 0xff) as u8);
            }
        }
        serde_json::from_slice(&bytes).unwrap()
    }

    /// The fault [`global`] holds for exactly `shown`, made by a real call site.
    pub(crate) fn made(shown: &str) -> Fault {
        let id = global()
            .find(shown)
            .unwrap_or_else(|| panic!("no fault was made for {shown:?}"));
        global().fault(id).unwrap()
    }

    #[track_caller]
    fn record(reports: &Reports, error_type: &str, shown: &str) -> Option<u32> {
        reports.record(Kind::Error, error_type, shown, Location::caller())
    }

    /// ⚠ **The panic hook is the process's.** Every test that panics on
    /// purpose, to have the hook see it, holds this lock, shares the one
    /// folder the hook keeps crashes in, and says which thread is "main".
    fn hooked() -> (MutexGuard<'static, ()>, PathBuf) {
        static LOCK: Mutex<()> = Mutex::new(());
        let held = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("sourcerer-report-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        install_hook(global(), &dir);
        *MAIN_THREAD.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(std::thread::current().id());
        crash::clear(&dir);
        (held, dir)
    }

    /// ⛔ Owner, 2026-10-01: a report is offered for the app's own failures,
    /// never for a refusal of the person's input — pinned by name, so a type
    /// cannot join (or leave) the list without this test changing with it.
    #[test]
    fn the_reportable_faults_are_the_apps_failures() {
        assert_eq!(
            REPORTABLE,
            [
                "indexer.failed",
                "indexer.notStarted",
                "os.failed",
                "export.writeFailed",
            ]
        );
        assert!(!reportable("refusal"));
        assert!(!reportable(""));
    }

    /// ⛔ **No dead entries.** Each type in [`REPORTABLE`] is made by at
    /// least one real call site, so the list says what the app actually
    /// reports, and a type whose last call site was deleted cannot linger.
    #[test]
    fn every_reportable_fault_is_made_somewhere() {
        let mut source = String::new();
        let mut stack = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && path.file_name().is_some_and(|name| name != "report.rs")
                {
                    source.push_str(&std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        // what a call site that makes each type looks like
        let made_by = [
            (faults::INDEXER, "crate::report::indexer_failed("),
            (faults::INDEXER_NOT_STARTED, "report::indexer_not_started("),
            (faults::OS_FAILED, "faults::OS_FAILED"),
            (faults::EXPORT_FAILED, "faults::EXPORT_FAILED"),
        ];
        assert_eq!(
            made_by.map(|(error_type, _)| error_type),
            REPORTABLE,
            "every reportable type, in order"
        );
        for (error_type, call) in made_by {
            assert!(source.contains(call), "nothing makes a {error_type} fault");
        }
        // ⛔ and every daemon call goes through the one door that keeps them
        let daemon =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/daemon.rs"))
                .unwrap()
                .replace("\r\n", "\n");
        assert!(
            daemon.contains("#[track_caller]\n    pub fn call<"),
            "Daemon::call names the command that asked"
        );
    }

    /// The indexer's own failures are faults; its answers are not.
    #[test]
    fn the_indexers_own_failures_are_faults_and_its_answers_are_not() {
        use freally_rpc::error::codes;
        let remote = |code: i32| RpcError::Remote {
            code,
            message: "x".into(),
            data: None,
        };
        for error in [
            RpcError::TransportClosed,
            RpcError::InvalidResponse,
            RpcError::Io(io::Error::other("the pipe broke")),
            RpcError::Frame(freally_rpc::FrameError::UnexpectedEof),
            RpcError::PeerRejected("x".into()),
            RpcError::MethodNotFound { method: "x".into() },
            RpcError::Other("x".into()),
            remote(codes::INTERNAL_ERROR),
            remote(codes::PARSE_ERROR),
            remote(codes::INVALID_REQUEST),
            remote(codes::METHOD_NOT_FOUND),
        ] {
            assert!(is_indexer_failure(&error), "{error}");
        }
        for error in [
            RpcError::Canceled,
            remote(codes::INVALID_PARAMS),
            remote(codes::NOT_FOUND),
            remote(codes::INDEX_INTEGRITY),
            remote(codes::SHUTTING_DOWN),
        ] {
            assert!(!is_indexer_failure(&error), "{error} is an answer");
        }
    }

    /// ⛔ An indexer failure is a fault at the line that made the call, under
    /// the error's own words; a refusal keeps nothing.
    #[test]
    fn an_indexer_failure_is_a_fault_at_the_line_that_called() {
        let failed = RpcError::Other("a report test's own indexer failure".into());
        let line = line!() + 1;
        indexer_failed(&failed, Location::caller());
        let fault = made(&failed.to_string());
        assert_eq!(fault.facts.error_type, faults::INDEXER);
        assert_eq!(fault.facts.product, "sourcerer");
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("src/report.rs:{line}:")),
            "{}",
            fault.facts.location
        );

        let refused = RpcError::Remote {
            code: freally_rpc::error::codes::INVALID_PARAMS,
            message: "a report test's own unparseable query".into(),
            data: None,
        };
        indexer_failed(&refused, Location::caller());
        assert_eq!(global().find(&refused.to_string()), None, "an answer");
    }

    /// ⛔ An indexer that never started is found by the words every command
    /// shows from then on, and says why.
    #[test]
    fn an_indexer_that_never_started_is_found_by_the_words_every_command_shows() {
        let line = line!() + 1;
        let id = indexer_not_started("could not find `freally-indexd`").expect("keyed");
        assert_eq!(global().find(crate::daemon::NOT_READY), Some(id));
        let fault = global().fault(id).unwrap();
        assert_eq!(fault.facts.error_type, faults::INDEXER_NOT_STARTED);
        assert_eq!(fault.facts.message, "could not find `freally-indexd`");
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("src/report.rs:{line}:")),
            "{}",
            fault.facts.location
        );
    }

    #[test]
    fn a_fault_gets_an_id_only_where_a_key_exists() {
        let (keyed, _) = recording();
        let id = record(&keyed, faults::OS_FAILED, "the clipboard said no").expect("an id");
        let fault = keyed.fault(id).unwrap();
        assert_eq!(fault.facts.kind, Kind::Error);
        assert_eq!(fault.facts.error_type, "os.failed");
        assert_eq!(fault.facts.product, "sourcerer");
        assert!(
            fault.facts.location.starts_with("src/report.rs:"),
            "where it was made: {}",
            fault.facts.location
        );
        assert_eq!(keyed.find("the clipboard said no"), Some(id));
        assert_eq!(keyed.find("a refusal nobody recorded"), None);
        assert_eq!(keyed.find(""), None);

        let off = Reports::off();
        assert_eq!(
            record(&off, faults::OS_FAILED, "the clipboard said no"),
            None
        );
        assert_eq!(
            off.find("the clipboard said no"),
            None,
            "a build without a key offers nothing"
        );
    }

    #[test]
    fn the_newest_fault_with_the_words_is_the_one_found() {
        let (reports, _) = recording();
        let first = record(&reports, faults::OS_FAILED, "same words").unwrap();
        let second = record(&reports, faults::EXPORT_FAILED, "same words").unwrap();
        assert_ne!(first, second);
        assert_eq!(reports.find("same words"), Some(second));
    }

    #[test]
    fn the_ledger_keeps_the_newest_sixteen() {
        let (reports, _) = recording();
        let ids: Vec<u32> = (0..MAX_FAULTS + 4)
            .map(|n| record(&reports, faults::INDEXER, &format!("fault {n}")).unwrap())
            .collect();
        assert_eq!(reports.faults().len(), MAX_FAULTS);
        assert!(ids[..4].iter().all(|id| reports.fault(*id).is_none()));
        assert!(ids[4..].iter().all(|id| reports.fault(*id).is_some()));
        assert_eq!(reports.find("fault 0"), None, "dropped with its fault");
    }

    /// ⛔ The home is a whole path, never a piece of another name (found by ci:linux, 2026-11-17:
    /// with the container's home `/root`, `/tmp/root/y` came out `/tmp~/y`; a home `/home/mike`
    /// ate the start of `/home/mikey`). The account name in such a path is still written `<user>`.
    #[test]
    fn the_home_is_written_tilde_only_where_it_is_a_whole_path() {
        let homes = ["/root".to_owned(), r"C:\Users\mike".to_owned()];
        assert_eq!(
            without_homes("at /root/a, /tmp/root/b and /rootkit/c", &homes),
            "at ~/a, /tmp/<user>/b and /rootkit/c"
        );
        assert_eq!(
            without_homes(
                r"in C:\Users\mike\x, C:\Users\mikey\y and \\?\C:\Users\mike\z",
                &homes
            ),
            r"in ~\x, C:\Users\mikey\y and \\?\~\z"
        );
        assert_eq!(
            without_homes("\"C:\\Users\\MIKE\" ends it", &homes),
            "\"~\" ends it"
        );
    }

    /// Gemini's review, S-38 (2026-12-01): the account name was written
    /// `<user>` only between two separators, so it stayed where it ended a
    /// path: another drive's `D:\Users\mike`, a share's `\nas\mike`, a path
    /// at the end of a sentence.
    #[test]
    fn the_account_name_is_written_user_where_it_ends_a_path() {
        let homes = [r"C:\Users\mike".to_owned()];
        assert_eq!(
            without_homes(r"in D:\Users\mike and \nas\mike", &homes),
            r"in D:\Users\<user> and \nas\<user>"
        );
        assert_eq!(without_homes("at /home/mike.", &homes), "at /home/<user>.");
        assert_eq!(
            without_homes("\"D:\\Users\\mike\" said", &homes),
            "\"D:\\Users\\<user>\" said"
        );
        // A longer name that only starts with it stays as it is.
        assert_eq!(
            without_homes(r"D:\Users\mikey and /home/mike_2", &homes),
            r"D:\Users\mikey and /home/mike_2"
        );
    }

    /// The report says what the error said, with no home folder and no
    /// account name in it — in every spelling — while the page goes on
    /// matching the words it was actually shown.
    #[test]
    fn a_fault_carries_its_words_with_no_home_folder() {
        let home = homes().into_iter().next().expect("a home folder");
        let sep = std::path::MAIN_SEPARATOR;
        let shouted = home.to_ascii_uppercase();
        let shown = format!("failed to trash {shouted}{sep}Documents{sep}taxes.pdf");
        let (reports, _) = recording();
        let id = record(&reports, faults::OS_FAILED, &shown).unwrap();
        let fault = reports.fault(id).unwrap();
        assert_eq!(fault.shown, shown);
        // Only the file's name is left of its path (S-38).
        assert_eq!(
            fault.facts.message.to_lowercase(),
            format!("failed to trash <path>{sep}taxes.pdf")
        );

        // `{:?}` doubles every backslash; a backtrace mixes in forward slashes
        let user = Path::new(&home)
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a home folder's name")
            .to_ascii_lowercase();
        for spelling in [home.replace('\\', "\\\\"), home.replace('\\', "/")] {
            let scrubbed = without_home(&format!("at \"{spelling}\"")).to_ascii_lowercase();
            assert!(scrubbed.starts_with("at \"<path>"), "{scrubbed}");
            assert!(!scrubbed.contains(&format!("{user}\"")), "{scrubbed}");
        }
        assert_eq!(
            without_home(&format!("D:\\Users\\{user}\\x and /tmp/{user}/y")),
            "<path>\\x and <path>/y"
        );
    }

    /// S-38 (Gemini, 2026-12-01; the owner, 2026-12-04: "File names only"):
    /// a report keeps a file's name and none of the folders around it,
    /// whatever kind of path it was in, and leaves web addresses alone.
    #[test]
    fn a_report_keeps_file_names_only() {
        for (given, kept) in [
            (
                "failed to open D:\\Clients\\Acme Corp\\contract 2026.docx: denied",
                "failed to open <path>\\contract 2026.docx: denied",
            ),
            (
                "at \"\\\\nas\\share\\budget.xlsx\" (locked)",
                "at \"<path>\\budget.xlsx\" (locked)",
            ),
            (
                "read /srv/data/client/a.txt, then b",
                "read <path>/a.txt, then b",
            ),
            ("in ~\\Documents\\notes.md", "in <path>\\notes.md"),
            (
                "see https://freallyproducts.com/freally-sourcerer/report/ please",
                "see https://freallyproducts.com/freally-sourcerer/report/ please",
            ),
            ("1/2 done, ratio a/b", "1/2 done, ratio a/b"),
        ] {
            assert_eq!(file_names_only(given), kept, "{given}");
        }
    }

    #[test]
    fn a_fault_opens_signed_in_the_persons_language() {
        let (reports, opened) = recording();
        let id = record(&reports, faults::OS_FAILED, "the opener would not start").unwrap();
        reports.open(id, "pt-BR").unwrap();
        let url = opened.lock().unwrap().pop().unwrap();
        assert!(url.starts_with("https://freallyproducts.com/freally-sourcerer/report/#p="));
        assert!(url.ends_with("&l=pt-BR"), "{url}");
        let facts = facts_in(&url);
        assert_eq!(
            (facts["type"].as_str(), facts["kid"].as_str()),
            (Some("os.failed"), Some("k1"))
        );
        assert_eq!(facts["message"], "the opener would not start");
        assert!(is_report_page(&url), "the page the opener accepts");

        assert_eq!(reports.open(999, "en"), Err(unavailable()), "no such fault");
        assert_eq!(Reports::off().open(id, "en"), Err(unavailable()), "no key");
        let refusing = Reports::opening_with(
            Some(key()),
            Arc::new(|_: &str| Err(io::Error::other("no browser"))),
        );
        let id = record(&refusing, faults::OS_FAILED, "x").unwrap();
        assert_eq!(
            refusing.open(id, "en"),
            Err(unavailable()),
            "the OS would not open it"
        );
    }

    /// ⛔ Only the product's report page is ever opened.
    #[test]
    fn nothing_but_a_report_page_is_opened() {
        for url in [
            "https://example.com/",
            "https://freallyproducts.com.evil.example/x",
            "file:///C:/Windows/System32/calc.exe",
            "mailto:someone@example.com",
            "https://freallyproducts.com/x y",
            "https://freallyproducts.com/x\"",
        ] {
            assert!(!is_report_page(url), "{url}");
            assert!(open_page(url).is_err(), "{url}");
        }
    }

    /// The crash kept from an earlier run: offered, then reported or
    /// dismissed — and forgotten either way; in a build without a key, never
    /// offered.
    #[test]
    fn a_kept_crash_is_offered_then_reported_or_dismissed() {
        let dir = test_dir("kept");
        let kept = facts().failure(
            Kind::Panic,
            "panic in thread 'main'",
            "the len is 3 but the index is 7",
            "src/commands/query.rs:212:17",
        );
        let (reports, opened) = recording();
        let reports = reports.keeping_crashes_in(dir.clone());
        assert_eq!(reports.pending(), None, "nothing kept");
        assert_eq!(reports.kept_crash(true, "en"), Err(unavailable()));

        crash::write(&dir, &kept).unwrap();
        let off = Reports::off().keeping_crashes_in(dir.clone());
        assert_eq!(off.pending(), None, "a build without a key offers nothing");
        assert_eq!(
            reports.pending(),
            Some(PendingCrash {
                message: kept.message.clone(),
                location: kept.location.clone(),
                time: kept.time,
            })
        );
        reports.kept_crash(false, "en").unwrap();
        assert_eq!(reports.pending(), None, "dismissed");
        assert!(opened.lock().unwrap().is_empty(), "and not opened");

        crash::write(&dir, &kept).unwrap();
        reports.kept_crash(true, "de").unwrap();
        let url = opened.lock().unwrap().pop().unwrap();
        let facts = facts_in(&url);
        assert_eq!(
            facts["crash_id"],
            kept.crash_id.as_str(),
            "the crash as it was kept"
        );
        assert_eq!(facts["kind"], "panic");
        assert!(url.ends_with("&l=de"));
        assert_eq!(reports.pending(), None, "reported, then forgotten");

        // a report the OS would not open is kept, to try again
        crash::write(&dir, &kept).unwrap();
        let refusing = Reports::opening_with(
            Some(key()),
            Arc::new(|_: &str| Err(io::Error::other("no browser"))),
        )
        .keeping_crashes_in(dir.clone());
        assert_eq!(refusing.kept_crash(true, "en"), Err(unavailable()));
        assert!(refusing.pending().is_some(), "still kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ⛔ A panic off the main thread is a fault at the panic's own place,
    /// under the words [`catching`] shows — and no crash is left for the next
    /// launch, while one kept from before it is put back.
    /// Where [`boom`] panics: a plain function, so rustfmt cannot move the
    /// line out from under the assertion.
    const BOOM_LINE: u32 = line!() + 2;
    fn boom() -> u8 {
        panic!("the len is 3 but the index is 7")
    }

    #[test]
    fn a_panic_the_app_survives_is_a_fault_not_a_kept_crash() {
        let (_hook, dir) = hooked();
        let worker = std::thread::spawn(|| catching(boom));
        let words = worker.join().unwrap().unwrap_err();
        assert_eq!(words, "internal error: the len is 3 but the index is 7");
        let fault = made(&words);
        assert_eq!(fault.facts.kind, Kind::Panic);
        assert_eq!(fault.facts.message, "the len is 3 but the index is 7");
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("src/report.rs:{BOOM_LINE}:")),
            "{}",
            fault.facts.location
        );
        assert!(crash::pending(&dir).is_none(), "the app did not stop");

        let earlier = facts().failure(Kind::Panic, "t", "earlier", "a.rs:1:1");
        crash::write(&dir, &earlier).unwrap();
        let _ = std::thread::spawn(boom).join();
        assert_eq!(
            crash::pending(&dir),
            Some(earlier),
            "the earlier crash is kept"
        );
        crash::clear(&dir);

        assert_eq!(catching(|| 7), Ok(7));
    }

    /// ⛔ A panic on the main thread stops the app, and is kept for the next
    /// launch whoever catches it.
    #[test]
    fn a_panic_on_the_main_thread_is_kept_for_the_next_launch() {
        let (_hook, dir) = hooked();
        assert!(catching(boom).is_err());
        let kept = crash::pending(&dir).expect("kept for the next launch");
        assert_eq!(kept.kind, Kind::Panic);
        assert_eq!(kept.message, "the len is 3 but the index is 7");
        crash::clear(&dir);
    }

    /// TASK-BR1's crash files are forgotten; anything else in the folder,
    /// the pending crash above all, is left alone.
    #[test]
    fn the_old_reporters_crash_files_are_forgotten() {
        let dir = test_dir("legacy");
        std::fs::write(dir.join("crash-1755822000000.txt"), "Panic at …").unwrap();
        crash::write(&dir, &facts()).unwrap();
        std::fs::write(dir.join("notes.txt"), "mine").unwrap();
        forget_legacy_crashes(&dir);
        assert!(!dir.join("crash-1755822000000.txt").exists());
        assert!(dir.join("crash-pending.json").exists());
        assert!(dir.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The drills keep a test crash — saying so — only where it can be
    /// reported.
    #[test]
    fn a_drill_is_kept_only_where_a_crash_can_be_reported() {
        let dir = test_dir("drill");
        assert!(!Reports::off().keeping_crashes_in(dir.clone()).drill());
        assert!(crash::pending(&dir).is_none(), "nothing without a key");

        let (reports, _) = recording();
        assert!(!reports.drill(), "nowhere to keep it");
        let reports = reports.keeping_crashes_in(dir.clone());
        assert!(reports.drill());
        let kept = reports.pending().expect("the drill's crash");
        assert!(kept.message.starts_with("TEST CRASH"), "{}", kept.message);
        assert!(
            kept.location.starts_with("src/report.rs:"),
            "{}",
            kept.location
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ⛔ **Never the key**, however the ledger is printed.
    #[test]
    fn a_debug_print_never_shows_the_key() {
        let (reports, _) = recording();
        let printed = format!("{reports:?}");
        assert!(!printed.contains(&"11".repeat(32)), "{printed}");
        assert!(printed.contains("offered: true"), "{printed}");
    }
}
