//! The client: another PC's Sourcerer, at an address typed by hand, recognised by the
//! certificate fingerprint the person accepted the first time.
//!
//! No certificate authority vouches for a PC on a home network, so the certificate is
//! checked the way SSH checks a host: its SHA-256 against the one remembered. The
//! handshake's signatures are still verified, so only the PC holding that certificate's
//! key gets past it.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{WebPkiSupportedAlgorithms, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde::de::DeserializeOwned;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

use crate::DEFAULT_PORT;
use crate::http::{self, MAX_ANSWER};
use crate::identity::{NAME, fingerprint};
use crate::wire::{Hello, SearchRequest, SearchResponse};

const CONNECT: Duration = Duration::from_secs(10);
const WHOLE_CALL: Duration = Duration::from_secs(30);

/// Another PC's Sourcerer, as the person set it up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    /// As typed: `192.168.1.20`, `desk-pc:7437`, `[fe80::1]:7437`.
    pub address: String,
    pub token: String,
    /// The certificate fingerprint accepted the first time.
    pub fingerprint: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("that is not an address: {0}")]
    Address(String),
    #[error("could not reach it: {0}")]
    Connect(String),
    #[error("its certificate has changed (expected {expected}, found {found})")]
    CertificateChanged { expected: String, found: String },
    #[error("the token was refused")]
    Unauthorized,
    #[error("too many wrong tokens; try again in a minute")]
    TooManyTries,
    #[error("it refused ({status}): {message}")]
    Refused { status: u16, message: String },
    #[error("it answered in a way Sourcerer does not read: {0}")]
    Protocol(String),
    #[error("it took too long to answer")]
    Timeout,
}

/// The certificate fingerprint of whatever answers at `address`, for the person to compare
/// with the one the other PC shows before trusting it. Nothing is sent: not the token, not
/// a request.
pub async fn fingerprint_of(address: &str) -> Result<String, ClientError> {
    timeout(WHOLE_CALL, async {
        let pin = Arc::new(Pin::new(None));
        let mut tls = connect(address, pin.clone()).await?;
        let _ = tls.shutdown().await;
        pin.seen()
            .ok_or_else(|| ClientError::Protocol("no certificate".into()))
    })
    .await
    .map_err(|_| ClientError::Timeout)?
}

pub async fn hello(remote: &Remote) -> Result<Hello, ClientError> {
    call(remote, "GET", "/v1/hello", b"").await
}

pub async fn search(
    remote: &Remote,
    request: &SearchRequest,
) -> Result<SearchResponse, ClientError> {
    let body = serde_json::to_vec(request).map_err(|e| ClientError::Protocol(e.to_string()))?;
    call(remote, "POST", "/v1/search", &body).await
}

async fn call<T: DeserializeOwned>(
    remote: &Remote,
    method: &str,
    path: &str,
    body: &[u8],
) -> Result<T, ClientError> {
    timeout(WHOLE_CALL, async {
        let pin = Arc::new(Pin::new(Some(remote.fingerprint.clone())));
        let mut tls = connect(&remote.address, pin).await?;
        tls.write_all(&http::request(method, path, &remote.token, body))
            .await
            .map_err(|e| ClientError::Connect(e.to_string()))?;
        let mut answer = Vec::new();
        let mut chunk = [0u8; 16 * 1024];
        loop {
            match tls.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => {
                    answer.extend_from_slice(&chunk[..n]);
                    if answer.len() > MAX_ANSWER {
                        return Err(ClientError::Protocol("the answer is too large".into()));
                    }
                }
                // Closed without TLS's goodbye: what arrived is read for what it is.
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(ClientError::Connect(e.to_string())),
            }
        }
        let (status, body) = http::parse_response(&answer)
            .ok_or_else(|| ClientError::Protocol("not an HTTP answer".into()))?;
        match status {
            200 => serde_json::from_slice(body).map_err(|e| ClientError::Protocol(e.to_string())),
            401 => Err(ClientError::Unauthorized),
            429 => Err(ClientError::TooManyTries),
            _ => Err(ClientError::Refused {
                status,
                message: serde_json::from_slice::<serde_json::Value>(body)
                    .ok()
                    .and_then(|v| v.get("error")?.as_str().map(str::to_string))
                    .unwrap_or_default(),
            }),
        }
    })
    .await
    .map_err(|_| ClientError::Timeout)?
}

async fn connect(
    address: &str,
    pin: Arc<Pin>,
) -> Result<tokio_rustls::client::TlsStream<TcpStream>, ClientError> {
    let (host, port) = host_and_port(address)?;
    let tcp = timeout(CONNECT, TcpStream::connect((host.as_str(), port)))
        .await
        .map_err(|_| ClientError::Timeout)?
        .map_err(|e| ClientError::Connect(e.to_string()))?;
    let _ = tcp.set_nodelay(true);
    let provider = Arc::new(crate::tls_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| ClientError::Protocol(e.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(pin.clone())
        .with_no_client_auth();
    let name = ServerName::try_from(NAME).map_err(|e| ClientError::Protocol(e.to_string()))?;
    match timeout(
        CONNECT,
        TlsConnector::from(Arc::new(config)).connect(name, tcp),
    )
    .await
    {
        Err(_) => Err(ClientError::Timeout),
        Ok(Ok(tls)) => Ok(tls),
        Ok(Err(e)) => match (&pin.expected, pin.seen()) {
            (Some(expected), Some(found)) if *expected != found => {
                Err(ClientError::CertificateChanged {
                    expected: expected.clone(),
                    found,
                })
            }
            _ => Err(ClientError::Connect(e.to_string())),
        },
    }
}

/// An address as typed: an IP alone (the default port), an IP and a port, an IPv6 address
/// in brackets with or without one, a name with or without one.
pub(crate) fn host_and_port(address: &str) -> Result<(String, u16), ClientError> {
    let bad = || ClientError::Address(address.to_string());
    let a = address.trim();
    if a.is_empty() || a.len() > 255 || a.chars().any(|c| c.is_whitespace() || c == '/' || c == '@')
    {
        return Err(bad());
    }
    if let Ok(sock) = a.parse::<std::net::SocketAddr>() {
        return Ok((sock.ip().to_string(), sock.port()));
    }
    if let Ok(ip) = a.parse::<std::net::IpAddr>() {
        return Ok((ip.to_string(), DEFAULT_PORT));
    }
    if let Some(inner) = a.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        let ip: std::net::Ipv6Addr = inner.parse().map_err(|_| bad())?;
        return Ok((ip.to_string(), DEFAULT_PORT));
    }
    let (host, port) = match a.rsplit_once(':') {
        Some((host, port)) => (host, port.parse::<u16>().map_err(|_| bad())?),
        None => (a, DEFAULT_PORT),
    };
    let name_ok = !host.is_empty()
        && host.split('.').all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });
    if !name_ok || port == 0 {
        return Err(bad());
    }
    Ok((host.to_string(), port))
}

/// The certificate check: the fingerprint against the one remembered (none, when only
/// asking which it is), the handshake's signatures by the usual means.
#[derive(Debug)]
struct Pin {
    expected: Option<String>,
    seen: Mutex<Option<String>>,
    schemes: WebPkiSupportedAlgorithms,
}

impl Pin {
    fn new(expected: Option<String>) -> Self {
        Self {
            expected,
            seen: Mutex::new(None),
            schemes: crate::tls_provider().signature_verification_algorithms,
        }
    }

    fn seen(&self) -> Option<String> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl ServerCertVerifier for Pin {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let found = fingerprint(end_entity);
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = Some(found.clone());
        match &self.expected {
            Some(expected) if !expected.eq_ignore_ascii_case(&found) => {
                Err(rustls::Error::General("the certificate has changed".into()))
            }
            _ => Ok(ServerCertVerified::assertion()),
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.schemes)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.schemes)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.schemes.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_as_typed() {
        let ok = |a: &str, host: &str, port: u16| {
            assert_eq!(host_and_port(a).unwrap(), (host.to_string(), port), "{a}");
        };
        ok("192.168.1.20", "192.168.1.20", DEFAULT_PORT);
        ok(" 192.168.1.20:8000 ", "192.168.1.20", 8000);
        ok("fe80::1", "fe80::1", DEFAULT_PORT);
        ok("[fe80::1]", "fe80::1", DEFAULT_PORT);
        ok("[fd00::5]:9000", "fd00::5", 9000);
        ok("desk-pc", "desk-pc", DEFAULT_PORT);
        ok("desk-pc.local:7500", "desk-pc.local", 7500);
        for bad in [
            "",
            "   ",
            "a b",
            "http://x",
            "x:99999",
            "x:",
            "x:0",
            "user@host",
            "-.-..",
            "x..y",
        ] {
            assert!(host_and_port(bad).is_err(), "{bad:?} is not an address");
        }
    }
}
