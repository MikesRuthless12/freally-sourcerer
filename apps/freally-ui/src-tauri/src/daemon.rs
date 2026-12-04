//! Spawns the `freally-indexd` binary as a sidecar process and opens a
//! `freally-rpc` client to it.
//!
//! Phase 12 architecture (sidecar mode — the Tauri shell never compiles
//! the heavy daemon dependencies):
//!
//! - Boot: spawn `freally-indexd run` as a child process. The Tauri
//!   shell does NOT depend on `freally-indexd` as a Rust crate — only
//!   on `freally-rpc` (transport types + client) and `freally-query`
//!   (in-process parser). This keeps the src-tauri compile fast on
//!   every CI matrix entry; otherwise pulling in tantivy + wasmtime +
//!   tree-sitter through the daemon dep tree would push Linux Tauri
//!   builds past the runner's reasonable budget.
//! - Locate the `freally-indexd` binary via the env override
//!   `FREALLY_INDEXD_BIN`, or by searching `cargo`'s
//!   `target/{debug,release}` next to the running executable, or by
//!   relying on `PATH`. Binding socket / pipe at the per-OS default.
//! - Connect: open one `freally-rpc` client connection that all
//!   `#[tauri::command]` handlers share.
//! - Notifications: a long-lived task subscribes to the client's
//!   notification stream and re-emits each one as a Tauri event so the
//!   Svelte side can listen via `listen("query:batch", ...)`.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use freally_rpc::{Client, ClientHandle, SocketPath, default_socket_path};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::OnceCell;

/// Register every path in a `query:batch` notification as a daemon-attested
/// [`Provenance::QueryHit`](crate::commands::known_paths::Provenance).
///
/// This is the **only** writer of that level, and it runs here — in Rust,
/// on the notification stream — precisely so nothing reachable from the
/// webview can mint it. Without it the level is vacuous: the registry
/// then only ever holds what the frontend asserted about itself, and the
/// gate on the destructive commands means nothing.
///
/// It is also what makes those commands work at all. Every gated command
/// verifies against this registry, so with no writer they reject every
/// row the user can actually see.
fn register_hit_paths(app: &AppHandle, method: &str, payload: &serde_json::Value) {
    if method != "query:batch" {
        return;
    }
    let Some(known) = app.try_state::<crate::commands::known_paths::KnownPaths>() else {
        return;
    };
    // `QueryBatch { handle, lens, hits: [QueryHit { path, .. }] }` — take
    // the paths and nothing else; a malformed payload registers nothing
    // rather than failing the emit that follows.
    let Some(hits) = payload.get("hits").and_then(|h| h.as_array()) else {
        return;
    };
    known.add_many(
        hits.iter()
            .filter_map(|h| h.get("path").and_then(|p| p.as_str()))
            .map(str::to_string),
    );
}

pub struct Daemon {
    /// The connection to the indexer, replaced when [`keep_alive`] starts the
    /// indexer again: never keep one across a call, take [`Daemon::client`].
    client: parking_lot::RwLock<ClientHandle>,
    /// Held so the sidecar process is killed when the Tauri app exits.
    /// Wrapped in `Mutex` so `Drop` can take ownership of the child.
    _child: parking_lot::Mutex<Option<Child>>,
    /// Multi-thread runtime owned by the Daemon. Tauri commands enter
    /// this runtime via `Daemon::block_on`.
    pub runtime: Arc<tokio::runtime::Runtime>,
    pub socket: SocketPath,
    /// How this app started its indexer, to start it again; none for an
    /// installed one, which its own service manager restarts.
    launch: Option<Launch>,
    /// Set before the app stops the indexer itself (an update's install), so
    /// [`keep_alive`] does not start it again.
    stopping: AtomicBool,
}

/// The indexer's command line, kept to start it again as it was started.
struct Launch {
    bin: PathBuf,
    args: Vec<OsString>,
}

impl Launch {
    fn spawn(&self) -> std::io::Result<Child> {
        let mut command = Command::new(&self.bin);
        command.args(&self.args);
        command.stdin(Stdio::null());
        // Inherit stdout/stderr so the daemon's logs flow into the
        // Tauri app's console. A portable install has no console to
        // inherit — the daemon writes its own `Data/logs/indexd.log`
        // instead, so the inherited handles would only be noise.
        command.stdout(Stdio::inherit());
        command.stderr(Stdio::inherit());
        without_console_window(&mut command);
        command.spawn()
    }

    /// The indexer started again in `slot`, the old one ended first; `false`, and nothing started,
    /// once the app is stopping. Checked under the slot's lock, which [`stop_on_exit`] takes after
    /// it has said so (found 2026-11-18 reviewing TASK-031C: an indexer that went just as the app
    /// closed was started again after the exit had taken the old one, and outlived the app).
    fn respawn(
        &self,
        slot: &parking_lot::Mutex<Option<Child>>,
        stopping: &AtomicBool,
    ) -> std::io::Result<bool> {
        let mut slot = slot.lock();
        if stopping.load(Ordering::SeqCst) {
            return Ok(false);
        }
        if let Some(mut old) = slot.take() {
            // Gone already; reaped, so no handle to a dead process is kept.
            let _ = old.kill();
            let _ = old.wait();
        }
        *slot = Some(self.spawn()?);
        Ok(true)
    }
}

/// Every notification the indexer sends, re-emitted as a Tauri event for the
/// page, its hits registered first ([`register_hit_paths`]). It ends with the
/// connection; a new connection starts a new one.
fn forward_notifications(
    runtime: &tokio::runtime::Runtime,
    app: &AppHandle,
    client: &ClientHandle,
) {
    let mut stream = client.notifications();
    let app = app.clone();
    runtime.spawn(async move {
        while let Some(n) = stream.next().await {
            let payload = n.params.unwrap_or(serde_json::Value::Null);
            register_hit_paths(&app, &n.method, &payload);
            if let Err(e) = app.emit(&n.method, payload) {
                tracing::warn!(method = %n.method, error = %e, "tauri emit failed");
            }
        }
    });
}

/// A connection to the indexer at `socket` once it listens there.
async fn connect_when_up(socket: &SocketPath) -> anyhow::Result<ClientHandle> {
    wait_for_socket(socket).await;
    // Elevated startups can take several seconds — the daemon may
    // replay its canonical store before opening the pipe. Retry
    // the connect for up to ~20s so we don't lose to that race.
    let mut attempt = 0u32;
    loop {
        match Client::connect(socket.clone()).await {
            Ok(c) => return Ok(c),
            Err(_) if attempt < 500 => {
                attempt += 1;
                tokio::time::sleep(std::time::Duration::from_millis(40)).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
}

impl Daemon {
    /// Boot the daemon connection. Prefers the installed daemon at
    /// [`freally_rpc::service_socket_path`] — the Windows service, the
    /// launchd agent, or the systemd user unit — and falls back to
    /// spawning a child process when nothing answers there. This is the
    /// lever that gives users Everything-grade speed once they have
    /// installed the daemon.
    pub fn boot(app: &AppHandle) -> anyhow::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("freally-rpc-client")
            .build()?;
        let runtime = Arc::new(runtime);

        // 1) Installed-daemon fast path. If the service / agent / unit is
        //    running, connect to it and skip spawning a child entirely.
        //
        //    Not in portable mode: the installed daemon owns the
        //    *installed* index, so adopting it would silently give a
        //    USB-stick launch the host machine's index and write the
        //    stick's searches into it.
        //
        //    Not when `FREALLY_RPC_SOCKET` names an endpoint either. A
        //    smoke test or dev session that sets it is saying which
        //    daemon it means, and adopting a machine's installed one
        //    instead would run the test against the wrong index — and
        //    pass, which is the worst version of that.
        if !freally_rpc::portable::is_active() && freally_rpc::socket_override().is_none() {
            let service_socket = freally_rpc::service_socket_path();
            let probe = runtime.block_on(async {
                tokio::time::timeout(
                    std::time::Duration::from_millis(500),
                    Client::connect(service_socket.clone()),
                )
                .await
            });
            if let Ok(Ok(client)) = probe {
                tracing::info!(socket = ?service_socket, "connected to the installed freally-indexd");
                forward_notifications(&runtime, app, &client);
                return Ok(Self {
                    client: parking_lot::RwLock::new(client),
                    _child: parking_lot::Mutex::new(None),
                    runtime,
                    socket: service_socket,
                    launch: None,
                    stopping: AtomicBool::new(false),
                });
            }
            tracing::info!("no installed freally-indexd detected; falling back to child process");
        }

        // 2) Per-user child-spawn fallback (unelevated; uses walkdir).
        let socket = pick_socket(app)?;
        let bin = locate_indexd_binary().ok_or_else(|| {
            anyhow::anyhow!(
                "could not find `freally-indexd` binary; set `FREALLY_INDEXD_BIN` or place \
                 it next to the running app"
            )
        })?;
        // Pass the socket path explicitly via `--socket` so a smoke test
        // or dev session that overrides `FREALLY_RPC_SOCKET` is honored
        // by the spawned daemon.
        let socket_arg = match &socket {
            SocketPath::Path(p) => p.display().to_string(),
            SocketPath::Pipe(p) => p.clone(),
        };
        let mut args: Vec<OsString> = vec!["run".into(), "--socket".into(), socket_arg.into()];
        // SRC-M17 — tell the child explicitly rather than letting it
        // re-detect. The child is a different executable, and on macOS
        // it is not even in the same directory as the shell that
        // spawned it, so `portable.flag` detection would not agree.
        let portable_index = freally_rpc::portable::index_root();
        if portable_index.is_some() {
            args.push("--portable".into());
        }
        let index_root =
            portable_index.or_else(|| app.path().app_data_dir().ok().map(|d| d.join("index")));
        if let Some(d) = index_root {
            args.push("--index-root".into());
            args.push(d.into());
        }
        let launch = Launch { bin, args };
        let child = launch
            .spawn()
            .map_err(|e| anyhow::anyhow!("failed to spawn `{}`: {e}", launch.bin.display()))?;

        let client = runtime.block_on(connect_when_up(&socket))?;
        forward_notifications(&runtime, app, &client);
        Ok(Self {
            client: parking_lot::RwLock::new(client),
            _child: parking_lot::Mutex::new(Some(child)),
            runtime,
            socket,
            launch: Some(launch),
            stopping: AtomicBool::new(false),
        })
    }

    /// The connection to the indexer now.
    pub fn client(&self) -> ClientHandle {
        self.client.read().clone()
    }

    /// The app is about to stop its indexer itself (an update's install):
    /// [`keep_alive`] lets it go.
    pub fn stop_restarting(&self) {
        self.stopping.store(true, Ordering::SeqCst);
    }

    /// The indexer gone, a new connection: this app's own indexer started
    /// again as it was started, or an installed one connected to again.
    async fn start_again(&self, app: &AppHandle) -> anyhow::Result<()> {
        if let Some(launch) = &self.launch {
            let started = launch
                .respawn(&self._child, &self.stopping)
                .map_err(|e| anyhow::anyhow!("failed to spawn `{}`: {e}", launch.bin.display()))?;
            if !started {
                return Ok(());
            }
        }
        let client = connect_when_up(&self.socket).await?;
        forward_notifications(&self.runtime, app, &client);
        *self.client.write() = client;
        Ok(())
    }

    pub fn block_on<F, T>(&self, fut: F) -> T
    where
        F: std::future::Future<Output = T>,
    {
        self.runtime.block_on(fut)
    }

    /// Convenience: clone the client and run a closure that uses it on
    /// the daemon's runtime.
    ///
    /// `#[track_caller]`: an error that is the indexer's own failure — not
    /// a refusal of what was asked — is kept as a reportable fault at the
    /// line that made this call ([`crate::report::indexer_failed`]). The
    /// error comes back unchanged, so the words a command shows are the
    /// words the fault was kept under.
    #[track_caller]
    pub fn call<P, R>(&self, method: &'static str, params: P) -> Result<R, freally_rpc::RpcError>
    where
        P: serde::Serialize + Send + 'static,
        R: for<'de> serde::Deserialize<'de> + Send + 'static,
    {
        // Taken here, not inside the closure below: a closure is not
        // `#[track_caller]`, so its own location would be this file's.
        let at = std::panic::Location::caller();
        let client = self.client();
        self.runtime
            .block_on(async move { client.call(method, params).await })
            .inspect_err(|error| crate::report::indexer_failed(error, at))
    }

    #[track_caller]
    pub fn call_void<P>(&self, method: &'static str, params: P) -> Result<(), freally_rpc::RpcError>
    where
        P: serde::Serialize + Send + 'static,
    {
        let _: serde_json::Value = self.call(method, params)?;
        Ok(())
    }

    /// [`call`](Self::call) for a command: awaited, so it never holds the
    /// window's thread while the indexer works (found 2026-11-17: every
    /// command that asked the indexer was synchronous, which Tauri runs on
    /// the window's own thread, and the window stopped responding whenever
    /// the indexer was busy). A plain function returning the future, so it
    /// can be `#[track_caller]` and keep the fault's line.
    #[track_caller]
    pub fn ask<P, R>(
        &self,
        method: &'static str,
        params: P,
    ) -> impl std::future::Future<Output = Result<R, freally_rpc::RpcError>> + Send + 'static + use<P, R>
    where
        P: serde::Serialize + Send + 'static,
        R: for<'de> serde::Deserialize<'de> + Send + 'static,
    {
        let at = std::panic::Location::caller();
        let client = self.client();
        async move {
            client
                .call(method, params)
                .await
                .inspect_err(|error| crate::report::indexer_failed(error, at))
        }
    }

    /// [`ask`](Self::ask), for an answer that carries nothing.
    #[track_caller]
    pub fn ask_void<P>(
        &self,
        method: &'static str,
        params: P,
    ) -> impl std::future::Future<Output = Result<(), freally_rpc::RpcError>> + Send + 'static + use<P>
    where
        P: serde::Serialize + Send + 'static,
    {
        let asked = self.ask::<P, serde_json::Value>(method, params);
        async move { asked.await.map(|_| ()) }
    }
}

/// ⛔ **The indexer started again when it goes** (TASK-031C, found 2026-11-17
/// by the app leg: once it ended under the app — a crash, Task Manager's End
/// task — every search failed until the app itself was closed and opened). On
/// the end of the connection, this app's indexer is started again with the
/// command it was started with (an installed one is connected to again), and
/// told the saved settings, which it keeps none of across its own start.
/// A start that fails is kept as a reportable fault, once, and tried again
/// after 1 s, then 2, 4, up to 30 s between tries. Proved by the app leg
/// (`indexer-restart.spec.ts`), which ends the app's own indexer by its pid.
pub fn keep_alive(daemon: Arc<Daemon>, app: AppHandle) {
    let runtime = daemon.runtime.clone();
    runtime.spawn(async move {
        const FIRST: std::time::Duration = std::time::Duration::from_secs(1);
        const LONGEST: std::time::Duration = std::time::Duration::from_secs(30);
        let mut wait = FIRST;
        loop {
            daemon.client().closed().await;
            if daemon.stopping.load(Ordering::SeqCst) {
                return;
            }
            tracing::warn!("the indexer went; starting it again");
            match daemon.start_again(&app).await {
                Ok(()) => {
                    tracing::info!("the indexer is back");
                    wait = FIRST;
                    crate::tell_saved_settings(&app).await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "the indexer did not start again");
                    if wait == FIRST {
                        crate::report::indexer_not_started(&format!("{e:#}"));
                    }
                    tokio::time::sleep(wait).await;
                    wait = (wait * 2).min(LONGEST);
                }
            }
        }
    });
}

/// ⛔ **The app is closing: its own indexer goes with it** (found 2026-11-17: the owner closed
/// the app and its indexer ran on, orphaned. The [`Daemon`] lives in a static, so its `Drop`
/// never runs; the app leg had only ever ended the whole tree by force, which hid it). Asked to
/// stop first, so it commits what is pending, then ended if it has not within two seconds.
/// [`keep_alive`] is told first, so it never starts it again. An installed indexer stays: it
/// serves the machine. Proved by the app leg's gate *the indexer ends with the app*.
pub fn stop_on_exit() {
    let Some(daemon) = get() else {
        return;
    };
    daemon.stop_restarting();
    let Some(mut child) = daemon._child.lock().take() else {
        return;
    };
    ask_to_stop(
        &daemon.runtime,
        daemon.client(),
        std::time::Duration::from_secs(1),
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Asks the indexer to stop, waiting at most `wait` for its answer, from a thread outside the
/// runtime (the app's exit).
fn ask_to_stop(runtime: &tokio::runtime::Runtime, client: ClientHandle, wait: std::time::Duration) {
    // ⚠ The timeout made inside the runtime: made outside, it panics for want of a reactor.
    let _ = runtime.block_on(async move {
        tokio::time::timeout(
            wait,
            client.call::<serde_json::Value, serde_json::Value>(
                "daemon.shutdown",
                serde_json::json!({}),
            ),
        )
        .await
    });
}

#[cfg(test)]
mod exit_tests {
    use std::time::{Duration, Instant};

    use freally_rpc::ClientHandle;

    /// ⛔ Asked from the app's exit, a thread outside the runtime (found 2026-11-17 by the app leg's
    /// gate *the indexer ends with the app*: the timeout was made before the runtime was entered,
    /// it panicked for want of a reactor, and the indexer was never stopped). An indexer that
    /// never answers is waited for no longer than asked.
    #[test]
    fn asked_to_stop_from_outside_the_runtime_it_waits_no_longer_than_asked() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let (ours, _theirs) = tokio::io::duplex(64 * 1024);
        let client = runtime.block_on(async { ClientHandle::from_stream(ours) });
        let began = Instant::now();
        super::ask_to_stop(&runtime, client, Duration::from_millis(300));
        assert!(
            began.elapsed() < Duration::from_secs(2),
            "waited {:?}",
            began.elapsed()
        );
    }

    /// ⛔ Once the app is stopping, its indexer is never started again: started after the exit
    /// had taken the old one, it would outlive the app (found 2026-11-18 reviewing TASK-031C).
    /// A program that does not exist: had it been started, the start would have failed.
    #[test]
    fn an_app_that_is_stopping_never_starts_its_indexer_again() {
        let launch = super::Launch {
            bin: "srcfx-no-such-indexer".into(),
            args: Vec::new(),
        };
        let slot = parking_lot::Mutex::new(None);
        let stopping = std::sync::atomic::AtomicBool::new(true);
        assert!(!launch.respawn(&slot, &stopping).expect("nothing started"));
        assert!(slot.lock().is_none());
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        // Kill the spawned daemon so it doesn't outlive the Tauri app.
        // If the daemon is responsive it would exit cleanly via
        // `daemon.shutdown` RPC; killing the child handles the
        // unresponsive case.
        if let Some(mut child) = self._child.lock().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Determine where to listen — per-OS default unless `FREALLY_RPC_SOCKET`
/// is set (smoke tests / dev sessions use the env override).
fn pick_socket(app: &AppHandle) -> anyhow::Result<SocketPath> {
    if let Some(pinned) = freally_rpc::socket_override() {
        return Ok(pinned);
    }
    let _ = app;
    // SRC-M17 — a portable instance binds its own endpoint so it never
    // collides with an installed one, or with a second stick; and never
    // falls back to the installed one's (S-12).
    freally_rpc::portable::socket_path_or(default_socket_path).map_err(anyhow::Error::msg)
}

/// The indexer asked from a command, awaited (never on the window's thread),
/// its error as the words the page shows. The fault keeps the command's line.
#[track_caller]
pub fn ask<T>(
    method: &'static str,
    params: serde_json::Value,
) -> impl std::future::Future<Output = Result<T, String>> + Send + 'static
where
    T: for<'de> serde::Deserialize<'de> + Send + 'static,
{
    let asked = match require() {
        Ok(daemon) => Ok(daemon.ask::<_, T>(method, params)),
        Err(e) => Err(e),
    };
    async move { asked?.await.map_err(|e| e.to_string()) }
}

/// [`ask`], for an answer that carries nothing.
#[track_caller]
pub fn ask_void(
    method: &'static str,
    params: serde_json::Value,
) -> impl std::future::Future<Output = Result<(), String>> + Send + 'static {
    let asked = ask::<serde_json::Value>(method, params);
    async move { asked.await.map(|_| ()) }
}

/// The indexer is a console program, and the app has no console of its own
/// to lend it: Windows opened it a console window beside the app, and
/// closing that window ended the indexer (found 2026-11-17 on the app leg's
/// release app). Started with none; its handles still reach the app's
/// console in a dev build, and a portable copy's indexer writes its own log.
/// Proved by the app leg, which fails on any window named for the indexer.
fn without_console_window(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Locate the `freally-indexd` executable. Order:
///
///  1. `FREALLY_INDEXD_BIN` env var (smoke tests / dev sessions).
///  2. Sibling of the current Tauri executable (production bundles).
///  3. `target/{debug,release}/freally-indexd[.exe]` walking up from
///     `cargo manifest dir` (cargo run / cargo tauri dev workflow).
///  4. `PATH` lookup (last resort; matches the deployed-binary case).
fn locate_indexd_binary() -> Option<PathBuf> {
    if let Ok(v) = std::env::var("FREALLY_INDEXD_BIN") {
        let p = PathBuf::from(v);
        if p.exists() {
            return Some(p);
        }
    }
    let exe_name = if cfg!(windows) {
        "freally-indexd.exe"
    } else {
        "freally-indexd"
    };
    if let Ok(cur) = std::env::current_exe()
        && let Some(dir) = cur.parent()
    {
        let sibling = dir.join(exe_name);
        if sibling.exists() {
            return Some(sibling);
        }
        for profile in ["debug", "release"] {
            let candidate = dir.join("..").join(profile).join(exe_name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    // PATH fallback.
    if let Ok(path_var) = std::env::var("PATH") {
        let sep = if cfg!(windows) { ';' } else { ':' };
        for dir in path_var.split(sep) {
            let candidate = PathBuf::from(dir).join(exe_name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

async fn wait_for_socket(socket: &SocketPath) {
    use std::time::Duration;
    let mut tries = 0;
    loop {
        let ready = match socket {
            SocketPath::Path(p) => p.exists(),
            // On Windows the named-pipe is created at listen time; the
            // client side retries on PIPE_BUSY / NOT_FOUND anyway.
            SocketPath::Pipe(_) => true,
        };
        if ready {
            return;
        }
        if tries > 250 {
            tracing::warn!(?socket, "socket did not appear; client.connect will fail");
            return;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
        tries += 1;
    }
}

/// Lazily-initialized handle used by `[#tauri::command]` bodies. We
/// can't store `Daemon` directly in `tauri::State` and pass it across
/// `tokio::spawn` boundaries simultaneously; the OnceCell pattern lets
/// every command body resolve to the same daemon.
static DAEMON: OnceCell<Arc<Daemon>> = OnceCell::const_new();

pub fn install(daemon: Arc<Daemon>) {
    let _ = DAEMON.set(daemon);
}

pub fn get() -> Option<Arc<Daemon>> {
    DAEMON.get().cloned()
}

/// What every command answers before the daemon is up — while it boots,
/// and for good if the boot failed. The TS side retries on it.
///
/// One spelling, here: after a failed boot these are the words a
/// reportable fault is kept under ([`crate::report::indexer_not_started`]),
/// so a command that wrote them its own way would show an error no page
/// could find a report for.
pub const NOT_READY: &str = "daemon not initialized";

/// The daemon, or [`NOT_READY`] as the command's error.
pub fn require() -> Result<Arc<Daemon>, String> {
    get().ok_or_else(|| NOT_READY.to_string())
}

/// ⛔ **The installer carries the indexer and the command** (found
/// 2026-11-16: no release up to 0.23.2 carried `freally-indexd`, and an
/// installed copy started with no index, while the docs site said "The
/// installer sets up both").
///
/// The release build (`cargo run -p xtask -- release`) merges
/// `tauri.release.conf.json`, which declares both binaries as sidecars:
/// Tauri installs a sidecar beside the app's executable, which is where
/// [`locate_indexd_binary`] looks first. `tauri.conf.json` itself declares
/// none, on purpose: Tauri's build script refuses to compile while a
/// declared sidecar is missing, and every gate builds this crate without
/// one.
#[cfg(test)]
mod release_bundle_tests {
    fn config(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// The sidecars the release config declares, by the name each is installed under.
    fn sidecars() -> Vec<String> {
        config("tauri.release.conf.json")["bundle"]["externalBin"]
            .as_array()
            .expect("tauri.release.conf.json declares no bundle.externalBin")
            .iter()
            .map(|p| {
                let p = p.as_str().expect("a sidecar's path is a string");
                p.rsplit('/').next().unwrap_or(p).to_owned()
            })
            .collect()
    }

    #[test]
    fn the_release_carries_the_indexer_under_the_name_the_app_looks_for() {
        let installed = if cfg!(windows) {
            "freally-indexd.exe"
        } else {
            "freally-indexd"
        };
        let sidecars = sidecars();
        assert!(
            sidecars
                .iter()
                .any(|s| format!("{s}{}", std::env::consts::EXE_SUFFIX) == installed),
            "the release installs {sidecars:?}, and the app looks for {installed} beside itself"
        );
    }

    #[test]
    fn the_release_carries_the_freally_command() {
        assert!(
            sidecars().iter().any(|s| s == "freally"),
            "{:?}",
            sidecars()
        );
    }

    #[test]
    fn the_release_builds_its_sidecars_before_the_app() {
        let before = config("tauri.release.conf.json")["build"]["beforeBuildCommand"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_default();
        assert!(
            before.contains("pnpm run sidecars"),
            "beforeBuildCommand: {before:?}"
        );
        // …the interface's script that builds them (`scripts/sidecars.mjs`).
        let package: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../package.json"),
            )
            .expect("apps/freally-ui/package.json"),
        )
        .expect("package.json");
        let script = package["scripts"]["sidecars"].as_str().unwrap_or_default();
        assert!(
            script.contains("scripts/sidecars.mjs"),
            "the sidecars script: {script:?}"
        );
        // …and still builds the interface first, as the app's own config does.
        let own = config("tauri.conf.json")["build"]["beforeBuildCommand"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_default();
        assert!(
            before.starts_with(&own),
            "{before:?} does not start with {own:?}"
        );
    }

    #[test]
    fn the_apps_own_config_declares_no_sidecar() {
        assert!(
            config("tauri.conf.json")["bundle"]["externalBin"].is_null(),
            "tauri.conf.json declares a sidecar: every gate that builds this crate would need it first"
        );
    }
}
