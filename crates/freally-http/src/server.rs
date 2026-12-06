//! The server: off until it is started, gone once it is stopped.
//!
//! What keeps it to the home network and to the person's own PCs, in the order a
//! connection meets it:
//! - a peer whose address is not private is dropped before a byte is read;
//! - at most [`MAX_CONNECTIONS`] at once; past that, a connection is dropped;
//! - TLS 1.3 alone, with this PC's own certificate; the handshake within 10 s;
//! - one request a connection, its head and body bounded (`http.rs`), read within 10 s;
//! - an address with [`MAX_FAILURES`] wrong tokens in a minute is answered 429 for the
//!   rest of that minute, its token unread;
//! - the token, before any route is looked at;
//! - a search within 20 s, its rows capped, through the caller's [`Searcher`], which
//!   reads only what the index shows.

use std::collections::HashMap;
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, oneshot};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tracing::{debug, info, warn};

use crate::http::{self, ReadError, Request};
use crate::identity::Identity;
use crate::peer::is_private;
use crate::token::token_matches;
use crate::wire::{Hello, SearchRequest, SearchResponse};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

const MAX_CONNECTIONS: usize = 16;
const HANDSHAKE: Duration = Duration::from_secs(10);
const READ: Duration = Duration::from_secs(10);
const SEARCH: Duration = Duration::from_secs(20);
const WRITE: Duration = Duration::from_secs(20);
pub(crate) const MAX_FAILURES: u32 = 10;
const FAILURE_WINDOW: Duration = Duration::from_secs(60);
const MAX_TRACKED: usize = 1024;

/// Why a search was not answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The query did not parse, or asks for what the server does not give (400).
    BadQuery(String),
    /// Privacy Mode is on: this PC answers no one (403).
    Privacy,
    /// The index could not answer now (503).
    Unavailable(String),
}

/// What answers: the index behind the server.
pub trait Searcher: Send + Sync + 'static {
    fn hello(&self) -> Hello;
    /// The kept token's hash, read at every request so a new token works at once and the
    /// old one stops. `None`: no token yet, so no one gets in.
    fn token_hash(&self) -> BoxFuture<'_, Option<String>>;
    fn search(&self, request: SearchRequest) -> BoxFuture<'_, Result<SearchResponse, Refusal>>;
}

pub struct ServerOptions {
    pub bind: SocketAddr,
    pub identity: Identity,
}

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("could not listen on {addr}: {source}")]
    Bind {
        addr: SocketAddr,
        source: std::io::Error,
    },
    #[error("the certificate could not be used: {0}")]
    Tls(#[from] rustls::Error),
}

/// A server that is listening. Stopped by [`Running::stop`], or when dropped.
pub struct Running {
    local_addr: SocketAddr,
    stop: Option<oneshot::Sender<()>>,
    task: Option<tokio::task::JoinHandle<()>>,
}

impl Running {
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Stops listening; the port is free once this returns.
    pub async fn stop(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

/// Starts listening on `options.bind`.
pub async fn start(
    options: ServerOptions,
    searcher: Arc<dyn Searcher>,
) -> Result<Running, ServerError> {
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(crate::tls_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_no_client_auth()
        .with_single_cert(vec![options.identity.cert.clone()], options.identity.key())?;
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind(options.bind)
        .await
        .map_err(|source| ServerError::Bind {
            addr: options.bind,
            source,
        })?;
    let local_addr = listener.local_addr().map_err(|source| ServerError::Bind {
        addr: options.bind,
        source,
    })?;
    info!(%local_addr, fingerprint = %options.identity.fingerprint(), "server: listening");

    let (stop_tx, mut stop_rx) = oneshot::channel::<()>();
    let limiter = Arc::new(Limiter::default());
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    let task = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut stop_rx => break,
                accepted = listener.accept() => {
                    let (stream, peer) = match accepted {
                        Ok(pair) => pair,
                        Err(e) => {
                            // A refused or reset connection; a lasting failure (out of
                            // handles) must not spin.
                            debug!(error = %e, "server: accept failed");
                            tokio::time::sleep(Duration::from_millis(100)).await;
                            continue;
                        }
                    };
                    if !is_private(peer.ip()) {
                        // Debug, not warn: with the port forwarded by mistake, every scan
                        // from the internet would write a line.
                        debug!(%peer, "server: dropped a peer that is not on a private address");
                        continue;
                    }
                    let Ok(slot) = slots.clone().try_acquire_owned() else {
                        debug!(%peer, "server: busy; dropped");
                        continue;
                    };
                    let (acceptor, searcher, limiter) = (acceptor.clone(), searcher.clone(), limiter.clone());
                    tokio::spawn(async move {
                        serve(acceptor, stream, peer.ip(), searcher.as_ref(), &limiter).await;
                        drop(slot);
                    });
                }
            }
        }
        info!(%local_addr, "server: stopped");
    });
    Ok(Running {
        local_addr,
        stop: Some(stop_tx),
        task: Some(task),
    })
}

async fn serve(
    acceptor: TlsAcceptor,
    stream: TcpStream,
    ip: IpAddr,
    searcher: &dyn Searcher,
    limiter: &Limiter,
) {
    let _ = stream.set_nodelay(true);
    let Ok(Ok(mut tls)) = timeout(HANDSHAKE, acceptor.accept(stream)).await else {
        return;
    };
    let (status, body) = match timeout(READ, http::read_request(&mut tls)).await {
        Err(_) | Ok(Err(ReadError::Gone)) => return,
        Ok(Err(ReadError::TooLarge)) => (413, json!({ "error": "the request is too large" })),
        Ok(Err(ReadError::Malformed)) => (400, json!({ "error": "the request could not be read" })),
        Ok(Ok(request)) => answer(request, ip, searcher, limiter).await,
    };
    let _ = timeout(WRITE, async {
        tls.write_all(&http::response(status, &body)).await?;
        tls.shutdown().await
    })
    .await;
}

async fn answer(
    request: Request,
    ip: IpAddr,
    searcher: &dyn Searcher,
    limiter: &Limiter,
) -> (u16, Value) {
    if limiter.blocked(ip) {
        return (
            429,
            json!({ "error": "too many wrong tokens; try again in a minute" }),
        );
    }
    let Some(kept) = searcher.token_hash().await else {
        return (503, json!({ "error": "this PC has no token yet" }));
    };
    if !request
        .token
        .as_deref()
        .is_some_and(|t| token_matches(t, &kept))
    {
        limiter.failed(ip);
        return (401, json!({ "error": "the token is missing or wrong" }));
    }
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/v1/hello") => (200, json!(searcher.hello())),
        ("POST", "/v1/search") => {
            let Ok(mut search) = serde_json::from_slice::<SearchRequest>(&request.body) else {
                return (400, json!({ "error": "the search could not be read" }));
            };
            if search.query.len() > SearchRequest::MAX_QUERY {
                return (400, json!({ "error": "the search is too long" }));
            }
            search.limit = search.limit.clamp(1, SearchRequest::MAX_LIMIT);
            match timeout(SEARCH, searcher.search(search)).await {
                Ok(Ok(found)) => (200, json!(found)),
                Ok(Err(Refusal::BadQuery(why))) => (400, json!({ "error": why })),
                Ok(Err(Refusal::Privacy)) => (403, json!({ "error": "Privacy Mode is on" })),
                Ok(Err(Refusal::Unavailable(why))) => (503, json!({ "error": why })),
                Err(_) => (503, json!({ "error": "the search took too long" })),
            }
        }
        (_, "/v1/hello" | "/v1/search") => (405, json!({ "error": "not with that method" })),
        _ => (404, json!({ "error": "no such thing here" })),
    }
}

/// Wrong tokens, counted per address over a minute.
#[derive(Default)]
struct Limiter {
    tries: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

impl Limiter {
    fn blocked(&self, ip: IpAddr) -> bool {
        let tries = self.tries.lock().unwrap_or_else(|e| e.into_inner());
        tries
            .get(&ip)
            .is_some_and(|(since, n)| since.elapsed() < FAILURE_WINDOW && *n >= MAX_FAILURES)
    }

    fn failed(&self, ip: IpAddr) {
        let mut tries = self.tries.lock().unwrap_or_else(|e| e.into_inner());
        if tries.len() >= MAX_TRACKED && !tries.contains_key(&ip) {
            tries.retain(|_, (since, _)| since.elapsed() < FAILURE_WINDOW);
            if tries.len() >= MAX_TRACKED {
                // Full of addresses still counting: the oldest makes room.
                if let Some(oldest) = tries
                    .iter()
                    .min_by_key(|(_, (since, _))| *since)
                    .map(|(ip, _)| *ip)
                {
                    tries.remove(&oldest);
                }
            }
        }
        let entry = tries.entry(ip).or_insert((Instant::now(), 0));
        if entry.0.elapsed() >= FAILURE_WINDOW {
            *entry = (Instant::now(), 0);
        }
        entry.1 += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_held_back_after_its_wrong_tokens_and_no_other() {
        let limiter = Limiter::default();
        let (one, two): (IpAddr, IpAddr) = (
            "192.168.1.5".parse().unwrap(),
            "192.168.1.6".parse().unwrap(),
        );
        for _ in 0..MAX_FAILURES - 1 {
            limiter.failed(one);
        }
        assert!(!limiter.blocked(one), "not before its tenth");
        limiter.failed(one);
        assert!(limiter.blocked(one));
        assert!(!limiter.blocked(two), "only the address that tried");
    }

    #[test]
    fn the_count_never_grows_past_its_bound() {
        let limiter = Limiter::default();
        for i in 0..(MAX_TRACKED as u32 + 50) {
            limiter.failed(IpAddr::from([10, (i >> 16) as u8, (i >> 8) as u8, i as u8]));
        }
        assert!(limiter.tries.lock().unwrap().len() <= MAX_TRACKED);
    }
}
