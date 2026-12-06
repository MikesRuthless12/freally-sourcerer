//! Build 13 (TASK-070): the server another PC on the home network searches, run by the
//! indexer, which holds the index. Off until the person turns it on; the protocol, the
//! certificate, the token and every limit are `freally-http`'s.
//!
//! What another PC may find is what the index shows, and nothing more: names, folders,
//! sizes and dates. Only the lenses that read the index itself answer it; the audio,
//! property and content lenses, which open the files, are never given to a remote search,
//! so `length:`, `width:`, a checksum or `dupe:content` from another PC is refused. In
//! Privacy Mode this PC answers no one.

use std::net::SocketAddr;
use std::sync::{Arc, Weak};

use freally_http::{
    BoxFuture, Hello, Identity, Refusal, Row, SearchRequest, SearchResponse, Searcher,
};
use serde::Serialize;

use crate::catalogs::CatalogRegistry;
use crate::state::DaemonState;

/// Listening on every network this PC is on, private peers only, unless the person gave
/// one address.
pub const DEFAULT_BIND: &str = "0.0.0.0";

/// What the Options panel shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// As the person left it.
    pub server_on: bool,
    /// Where it listens now; `None` while it does not.
    pub listening: Option<String>,
    pub bind: String,
    pub port: u16,
    /// This PC's certificate, for the person to compare on the other PC. `None` until the
    /// server has first started (the certificate is made then).
    pub fingerprint: Option<String>,
    pub token_set: bool,
    /// Why it is not listening though it is on (the port taken, an address not this PC's).
    pub error: Option<String>,
}

/// The server's own folder, beside the indexer's settings.
fn identity_dir(state: &DaemonState) -> std::path::PathBuf {
    state.config_dir.join("server")
}

pub async fn status(state: &DaemonState) -> Status {
    let network = state.network.read().await.clone();
    let slot = state.server.lock().await;
    let fingerprint = Identity::load_existing(&identity_dir(state)).map(|id| id.fingerprint());
    Status {
        server_on: network.server_on,
        listening: slot.running.as_ref().map(|r| r.local_addr().to_string()),
        bind: network.bind.unwrap_or_else(|| DEFAULT_BIND.to_string()),
        port: network.port.unwrap_or(freally_http::DEFAULT_PORT),
        fingerprint,
        token_set: network.token_hash.is_some(),
        error: slot.error.clone(),
    }
}

/// Starts the server as the settings say, stopping one already running. Its error is kept
/// for the panel, and returned.
pub async fn start(state: &Arc<DaemonState>) -> Result<(), String> {
    let network = state.network.read().await.clone();
    let mut slot = state.server.lock().await;
    if let Some(running) = slot.running.take() {
        running.stop().await;
    }
    let started = async {
        let bind = bind_address(network.bind.as_deref(), network.port)?;
        let identity = Identity::load_or_create(&identity_dir(state)).map_err(|e| e.to_string())?;
        freally_http::start(
            freally_http::ServerOptions { bind, identity },
            Arc::new(IndexSearcher {
                state: Arc::downgrade(state),
            }),
        )
        .await
        .map_err(|e| e.to_string())
    }
    .await;
    match started {
        Ok(running) => {
            slot.running = Some(running);
            slot.error = None;
            Ok(())
        }
        Err(e) => {
            tracing::warn!(error = %e, "server: did not start");
            slot.error = Some(e.clone());
            Err(e)
        }
    }
}

pub async fn stop(state: &DaemonState) {
    let mut slot = state.server.lock().await;
    slot.error = None;
    if let Some(running) = slot.running.take() {
        running.stop().await;
    }
}

/// At the indexer's start: the server again, if the person left it on.
pub async fn restore(state: &Arc<DaemonState>) {
    if state.network.read().await.server_on {
        let _ = start(state).await;
    }
}

/// The address to listen on: one this PC can take, never a name.
pub(crate) fn bind_address(bind: Option<&str>, port: Option<u16>) -> Result<SocketAddr, String> {
    let ip = bind.unwrap_or(DEFAULT_BIND).trim();
    let ip: std::net::IpAddr = ip
        .parse()
        .map_err(|_| format!("{ip} is not an address this PC can listen on"))?;
    let port = port.unwrap_or(freally_http::DEFAULT_PORT);
    if port == 0 {
        return Err("the port must be between 1 and 65535".into());
    }
    Ok(SocketAddr::new(ip, port))
}

struct IndexSearcher {
    /// Weak: the server lives inside the state, and must not keep it alive.
    state: Weak<DaemonState>,
}

impl Searcher for IndexSearcher {
    fn hello(&self) -> Hello {
        Hello {
            product: "Freally Sourcerer".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            name: machine_name(),
        }
    }

    fn token_hash(&self) -> BoxFuture<'_, Option<String>> {
        Box::pin(async move {
            self.state
                .upgrade()?
                .network
                .read()
                .await
                .token_hash
                .clone()
        })
    }

    fn search(&self, request: SearchRequest) -> BoxFuture<'_, Result<SearchResponse, Refusal>> {
        Box::pin(async move {
            let state = self
                .state
                .upgrade()
                .ok_or_else(|| Refusal::Unavailable("the indexer is stopping".into()))?;
            if state.history.read().await.privacy_mode {
                return Err(Refusal::Privacy);
            }
            let catalogs = state.catalogs.read().await.clone();
            let macros = state
                .macros
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            tokio::task::spawn_blocking(move || search_index(&state, &catalogs, &macros, &request))
                .await
                .map_err(|e| Refusal::Unavailable(e.to_string()))?
        })
    }
}

/// A search another PC asked for, over the index alone.
pub(crate) fn search_index(
    state: &DaemonState,
    catalogs: &CatalogRegistry,
    macros: &freally_query::Macros,
    request: &SearchRequest,
) -> Result<SearchResponse, Refusal> {
    let bad =
        |e: &dyn std::fmt::Display| Refusal::BadQuery(format!("the search could not be read: {e}"));
    let source = macros.expand(&request.query).map_err(|e| bad(&e))?;
    let query = freally_query::parse_with_filter(&source, "", freally_query::ParseOpts::default())
        .map_err(|e| bad(&e))?;
    let limit = request.limit as usize;
    let similar = freally_query::NameSimilarity(state.index.as_ref());
    let found = freally_query::execute_with_lenses(
        state.index.as_ref(),
        freally_query::Lenses {
            similarity: Some(&similar),
            catalogs: Some(catalogs),
            // ⛔ Never a lens that opens files: what another PC finds is what the index shows.
            audio: None,
            properties: None,
            content: None,
            annotations: None,
            snapshots: None,
        },
        &query,
        freally_query::ExecOpts {
            limit: limit + 1,
            ..Default::default()
        },
    )
    .map_err(|e| Refusal::BadQuery(e.to_string()))?;
    let rows = found.rows();
    Ok(SearchResponse {
        truncated: rows.len() > limit,
        rows: rows
            .iter()
            .take(limit)
            .map(|r| Row {
                name: r.name.clone(),
                path: r.path.to_string_lossy().into_owned(),
                size: r.size,
                modified_ms: (r.mtime_ns.max(0) / 1_000_000) as u64,
                folder: r.attrs & 0x10 != 0,
            })
            .collect(),
    })
}

/// This PC's name, as the other PC shows it.
fn machine_name() -> String {
    let name = if cfg!(windows) {
        std::env::var("COMPUTERNAME").ok()
    } else {
        std::fs::read_to_string("/etc/hostname")
            .ok()
            .or_else(|| std::env::var("HOSTNAME").ok())
            .or_else(|| {
                std::process::Command::new("hostname")
                    .output()
                    .ok()
                    .and_then(|o| String::from_utf8(o.stdout).ok())
            })
    };
    name.map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "Sourcerer".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_listens_only_where_an_address_says() {
        assert_eq!(
            bind_address(None, None).unwrap().to_string(),
            "0.0.0.0:7437"
        );
        assert_eq!(
            bind_address(Some(" 192.168.1.20 "), Some(8000))
                .unwrap()
                .to_string(),
            "192.168.1.20:8000"
        );
        assert_eq!(
            bind_address(Some("::"), Some(9000)).unwrap().to_string(),
            "[::]:9000"
        );
        assert!(
            bind_address(Some("desk-pc"), None).is_err(),
            "a name is not an address to listen on"
        );
        assert!(bind_address(Some("127.0.0.1"), Some(0)).is_err());
    }
}
