//! This PC's certificate: made here the first time the server starts, kept beside the
//! index, and recognised by the other PC from its fingerprint.

use std::path::Path;

use ring::digest::{SHA256, digest};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use crate::token::hex;

const CERT_FILE: &str = "server-cert.der";
const KEY_FILE: &str = "server-key.der";
/// The one name in the certificate. The other PC never checks names (it checks the
/// fingerprint it was shown), so the certificate names no PC and no address.
pub(crate) const NAME: &str = "freally-sourcerer";

pub struct Identity {
    pub cert: CertificateDer<'static>,
    key: PrivatePkcs8KeyDer<'static>,
}

impl Identity {
    /// The certificate kept in `dir`, or a new one made and kept there.
    pub fn load_or_create(dir: &Path) -> std::io::Result<Self> {
        if let Some(kept) = Self::load_existing(dir) {
            return Ok(kept);
        }
        let (cert_path, key_path) = (dir.join(CERT_FILE), dir.join(KEY_FILE));
        let made = rcgen::generate_simple_self_signed(vec![NAME.to_string()])
            .map_err(std::io::Error::other)?;
        let cert = made.cert.der().to_vec();
        let key = made.signing_key.serialize_der();
        std::fs::create_dir_all(dir)?;
        write_private(&key_path, &key)?;
        std::fs::write(&cert_path, &cert)?;
        Ok(Self {
            cert: CertificateDer::from(cert),
            key: PrivatePkcs8KeyDer::from(key),
        })
    }

    /// The certificate kept in `dir`, if one was ever made there; never makes one.
    pub fn load_existing(dir: &Path) -> Option<Self> {
        let cert = std::fs::read(dir.join(CERT_FILE)).ok()?;
        let key = std::fs::read(dir.join(KEY_FILE)).ok()?;
        Some(Self {
            cert: CertificateDer::from(cert),
            key: PrivatePkcs8KeyDer::from(key),
        })
    }

    /// The fingerprint of the certificate kept in `dir`, if one was ever made there; reads the
    /// certificate alone, never the key.
    pub fn fingerprint_in(dir: &Path) -> Option<String> {
        std::fs::read(dir.join(CERT_FILE))
            .ok()
            .map(|cert| fingerprint(&cert))
    }

    pub fn key(&self) -> PrivateKeyDer<'static> {
        PrivateKeyDer::Pkcs8(self.key.clone_key())
    }

    pub fn fingerprint(&self) -> String {
        fingerprint(&self.cert)
    }
}

/// A certificate's SHA-256, as the person compares it on both PCs: upper-case hex in
/// pairs, `AB:CD:…`.
pub fn fingerprint(cert: &[u8]) -> String {
    let hex = hex(digest(&SHA256, cert).as_ref()).to_uppercase();
    hex.as_bytes()
        .chunks(2)
        .map(|pair| std::str::from_utf8(pair).unwrap_or_default())
        .collect::<Vec<_>>()
        .join(":")
}

/// The private key, readable by its owner alone where the system says so (Unix). On
/// Windows it sits in the indexer's own folder beside the index, which holds the same
/// names it would serve.
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        f.write_all(bytes)
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_certificate_is_made_once_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let first = Identity::load_or_create(dir.path()).unwrap();
        let again = Identity::load_or_create(dir.path()).unwrap();
        assert_eq!(
            first.fingerprint(),
            again.fingerprint(),
            "kept, not made again"
        );
        assert_eq!(
            Identity::fingerprint_in(dir.path()),
            Some(first.fingerprint())
        );
        let none_yet = tempfile::tempdir().unwrap();
        assert_eq!(
            Identity::fingerprint_in(none_yet.path()),
            None,
            "never made by asking"
        );
        let other = tempfile::tempdir().unwrap();
        assert_ne!(
            first.fingerprint(),
            Identity::load_or_create(other.path())
                .unwrap()
                .fingerprint(),
            "each PC its own"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path().join(KEY_FILE))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600, "the key is its owner's alone");
        }
    }

    #[test]
    fn a_fingerprint_reads_in_pairs() {
        let fp = fingerprint(b"x");
        assert_eq!(fp.len(), 32 * 3 - 1);
        assert!(
            fp.split(':')
                .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
        );
        assert_eq!(fp, fp.to_uppercase());
    }
}
