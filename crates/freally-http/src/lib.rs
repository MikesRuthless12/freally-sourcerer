//! Search another PC's Sourcerer over the home network (Build 13, TASK-070 and 071).
//!
//! The owner's design, 2026-12-05: **off by default**; when a person turns it on, this PC
//! answers searches only from **private home-network addresses**, over **HTTPS** with a
//! certificate it makes itself and a **token** the person copies to the other PC by hand.
//! The other PC connects to an address typed by hand and remembers the certificate's
//! fingerprint the first time (refusing it if it ever changes). **No discovery**: nothing
//! is announced on the network.
//!
//! What crosses the wire is what the index already shows: names, folders, sizes and dates.
//! Never a file's contents (the caller's [`Searcher`] runs only the lenses that read the
//! index itself).
//!
//! The protocol, small enough to read with `curl -k`:
//!
//! ```text
//! GET  /v1/hello                       -> {"product","version","name"}
//! POST /v1/search  {"query","limit"}   -> {"rows":[{"name","path","size","modified_ms","folder"}],"truncated"}
//! ```
//!
//! Every request carries `Authorization: Bearer <token>`. Every answer is JSON and closes
//! the connection.

mod client;
mod http;
mod identity;
mod peer;
mod server;
mod token;
mod wire;

pub use client::{ClientError, Remote, fingerprint_of, hello, search};
pub use identity::{Identity, fingerprint};
pub use peer::is_private;
pub use server::{BoxFuture, Refusal, Running, Searcher, ServerError, ServerOptions, start};
pub use token::{hash_token, new_token, token_matches};
pub use wire::{Hello, Row, SearchRequest, SearchResponse};

/// The port a server listens on unless the person picks another.
pub const DEFAULT_PORT: u16 = 7437;

/// TLS through *ring* (Apache-2.0 AND ISC), the library the app's update check already uses:
/// one TLS library in the app, not two, and no C or CMake toolchain to build it. rustls 0.23.48
/// marks it deprecated for having no post-quantum key exchange, steering toward aws-lc-rs. For a
/// home network whose certificates are pinned by hand that trade is the right one, for now; the
/// one place it is said is here (Build 13, 2026-12-05).
#[allow(deprecated)]
pub(crate) fn tls_provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::ring::default_provider()
}
