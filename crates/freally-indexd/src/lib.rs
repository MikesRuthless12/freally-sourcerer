//! Freally indexer daemon — library entrypoint.
//!
//! `freally-indexd` runs as a long-lived daemon. The process is
//! invoked four ways:
//!
//! 1. `freally-indexd run` — foreground; for dev / smoke tests.
//! 2. `freally-indexd install` / `uninstall` — register / deregister
//!    with the per-OS service manager (SCM / launchd / systemd).
//! 3. `freally-indexd service` — the entry point that the OS service
//!    manager invokes; runs the daemon under the platform's
//!    service-control conventions.
//! 4. Linked into `freally-ui` as a child process started at app boot;
//!    the UI is the primary RPC client.
//!
//! The library half (this file + `service`, `state`, `volumes`,
//! `bookmarks`) holds the cross-platform daemon body. The binary
//! (`main.rs`) is a thin shim that parses CLI flags and dispatches.

pub mod bookmarks;
pub mod catalogs;
pub mod health;
pub mod history;
pub mod installed;
pub mod lan;
pub mod network_paths;
pub mod permissions;
pub mod scanner;
pub mod schedule;
pub mod service;
pub mod settings;
pub mod state;
pub mod volumes;
pub mod watcher;

pub use service::IndexdService;
pub use state::{DaemonOptions, DaemonState};

use std::sync::Arc;

use anyhow::Result;
use freally_rpc::{Server, ServerConfig, SocketPath, default_socket_path};
use tokio::task::JoinHandle;

/// Spawn the RPC server with the standard per-OS socket path.
///
/// Returns a `JoinHandle` that resolves when the server's accept loop
/// terminates (e.g. on shutdown). The caller can drop the returned
/// `Arc<DaemonState>` to release the indexer; the running tokio tasks
/// hold their own clones.
pub async fn spawn_default(state: Arc<DaemonState>) -> Result<JoinHandle<()>> {
    spawn_at(state, default_socket_path()).await
}

/// Spawn the RPC server at a caller-chosen socket / pipe. Used by smoke
/// tests to bind to a temp path.
pub async fn spawn_at(state: Arc<DaemonState>, socket: SocketPath) -> Result<JoinHandle<()>> {
    spawn_with(state, ServerConfig::new(socket)).await
}

/// [`spawn_at`] with the whole server config, for callers that need more
/// than a socket path — the Windows service's pipe carries an SDDL so
/// unelevated user processes can reach a SYSTEM-owned endpoint.
///
/// This is the one place the reconcile order is written. The Windows
/// service used to have its own copy and had already drifted: without the
/// two calls below it bootstrapped a full-volume scan against an empty
/// volume map, stamping every row with no volume, permanently, and never
/// started live journaling at all.
pub async fn spawn_with(state: Arc<DaemonState>, cfg: ServerConfig) -> Result<JoinHandle<()>> {
    // SRC-M14: catalogs first, so the index has a mount-point table
    // before any scan the watchers kick off starts stamping rows.
    state.reconcile_catalogs().await;
    // Live change journaling for whatever was already being watched when
    // the daemon last shut down. Without this the index would only move
    // when something explicitly triggered a scan.
    state.reconcile_watchers().await;
    // Build 13 (TASK-070): the server another PC searches, if the person left it on.
    lan::restore(&state).await;
    // Build 13 (TASK-072): each folder rescanned on its schedule, a network folder's included.
    schedule::spawn(Arc::downgrade(&state));
    let service = Arc::new(IndexdService::new(state));
    Ok(Server::new(cfg).spawn(service))
}
