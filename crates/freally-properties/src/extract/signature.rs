//! SRC-N09's second half — is this binary signed, and by whom.
//!
//! ## What each platform can honestly answer
//!
//! **Windows.** `WinVerifyTrust` against the machine's own trust store,
//! then `CryptQueryObject` for the signer's certificate and
//! `CertGetNameStringW` for its display name. That is a real answer:
//! `signature:valid publisher:Microsoft` means the chain verified here,
//! now, on this machine.
//!
//! **Everywhere else, about a PE.** The optional header's certificate
//! directory either points at an embedded PKCS#7 blob or it does not.
//! That is reported as `embedded` rather than `valid`, because a Linux
//! box has no Authenticode trust store to check it against and saying
//! `valid` would be a claim nobody verified.
//!
//! **Mach-O.** The presence of `LC_CODE_SIGNATURE` is reported the same
//! way, as `embedded`. Full `Security.framework` validation — the
//! notarization check SRC-N09 asks for — is **deliberately not
//! implemented**: it is unsafe FFI against a framework that cannot be
//! exercised on any machine this project has, and an unverifiable
//! `valid` is worse than an honest `embedded`. The Mach-O parser
//! records everything a header can support; the verdict is what waits.
//!
//! **ELF.** Nothing. There is no universal signing scheme for ELF
//! binaries — distributions sign *packages*, which is SRC-N10's job and
//! is where a Linux user's answer actually comes from. No `signature`
//! property is set at all, rather than one that says "unsigned" about a
//! file nobody expected to be signed.

/// What [`verify`] concluded. Stored as the `signature` property.
///
/// Only the Windows path can reach a verdict, so on every other
/// platform the two verdict constants are dead in the `lib` target
/// (the tests below still assert their spellings). Allowed rather than
/// `#[cfg(windows)]`-gated: a macOS reader looking up what `signature:`
/// can return should see the whole vocabulary in one place, including
/// the values their platform does not produce and why.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) const STATUS_VALID: &str = "valid";
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) const STATUS_INVALID: &str = "invalid";
pub(crate) const STATUS_UNSIGNED: &str = "unsigned";
pub(crate) const STATUS_EMBEDDED: &str = "embedded";

/// What `WinVerifyTrust` may do while indexing: show nothing, check no
/// revocation, and fetch no URL. In one place, pinned by a test (Build 5,
/// TASK-014), because each flag is what keeps indexing from becoming a
/// network request; see the comments in [`verify_pe`].
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TrustPolicy {
    pub ui: u32,
    pub revocation: u32,
    pub provider: u32,
}

#[cfg(windows)]
pub(crate) fn trust_policy() -> TrustPolicy {
    use windows_sys::Win32::Security::WinTrust::{
        WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_UI_NONE,
    };
    TrustPolicy {
        ui: WTD_UI_NONE,
        revocation: WTD_REVOKE_NONE,
        provider: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
    }
}

/// Verify a PE with the platform's own trust machinery.
///
/// `None` on every platform but Windows, and on Windows when the call
/// itself fails — the caller falls back to the header-only answer.
#[cfg(windows)]
pub(crate) fn verify_pe(path: &std::path::Path) -> Option<(&'static str, Option<String>)> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Security::Cryptography::{
        CERT_FIND_SUBJECT_CERT, CERT_INFO, CERT_NAME_SIMPLE_DISPLAY_TYPE,
        CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY,
        CERT_QUERY_OBJECT_FILE, CMSG_SIGNER_INFO, CMSG_SIGNER_INFO_PARAM, CertCloseStore,
        CertFindCertificateInStore, CertFreeCertificateContext, CertGetNameStringW, CryptMsgClose,
        CryptMsgGetParam, CryptQueryObject, HCERTSTORE,
    };
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
        WTD_CHOICE_FILE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WinVerifyTrust,
    };
    let policy = trust_policy();

    /// `TRUST_E_NOSIGNATURE` — the file carries no signature at all,
    /// which is a different answer from one that failed to verify.
    const TRUST_E_NOSIGNATURE: i32 = -2146762496; // 0x800B0100
    /// `TRUST_E_SUBJECT_FORM_UNKNOWN` — not a signable file format.
    const TRUST_E_SUBJECT_FORM_UNKNOWN: i32 = -2146762477; // 0x800B0113

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: wide.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        pPolicyCallbackData: std::ptr::null_mut(),
        pSIPClientData: std::ptr::null_mut(),
        dwUIChoice: policy.ui,
        // Revocation checking reaches the network. A search index must
        // not make an outbound request because a row scrolled into
        // view, and the Privacy panel promises it does not.
        fdwRevocationChecks: policy.revocation,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        hWVTStateData: std::ptr::null_mut(),
        pwszURLReference: std::ptr::null_mut(),
        // `WTD_REVOKE_NONE` above only suppresses CRL and OCSP. The chain
        // engine will still fetch the AIA URL named in a certificate when
        // it cannot find the issuer locally — and that URL is written in
        // the file being indexed. A self-signed binary pointing its AIA at
        // `http://attacker/<unique>.cer` would otherwise turn indexing
        // into a read receipt: it landed, on this IP, at this time.
        // `WTD_CACHE_ONLY_URL_RETRIEVAL` confines chain building to what
        // is already on the machine, which is the only thing this module
        // claims to answer from.
        dwProvFlags: policy.provider,
        dwUIContext: 0,
        pSignatureSettings: std::ptr::null_mut(),
    };

    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: `action` and `data` are live for the call, `file_info`
    // outlives the `data` that points at it, and `wide` outlives
    // `file_info`. The matching CLOSE below is unconditional.
    let result = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        )
    };
    // Every VERIFY must be paired with a CLOSE or the provider leaks
    // its state handle for the life of the process.
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: same invariants as the call above.
    unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        );
    }

    let status = match result {
        0 => STATUS_VALID,
        TRUST_E_NOSIGNATURE => return Some((STATUS_UNSIGNED, None)),
        TRUST_E_SUBJECT_FORM_UNKNOWN => return None,
        _ => STATUS_INVALID,
    };

    // The publisher, from the signature itself rather than from the
    // verdict: an expired or untrusted signature still names who
    // claimed to sign it, and that is worth showing beside `invalid`.
    let mut store: HCERTSTORE = std::ptr::null_mut();
    let mut msg: *mut core::ffi::c_void = std::ptr::null_mut();
    // SAFETY: out-params are all owned locals; the file path is a
    // NUL-terminated wide string that outlives the call.
    let ok = unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            wide.as_ptr().cast(),
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut store,
            &mut msg,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Some((status, None));
    }
    let publisher = signer_name(msg, store);
    // SAFETY: both handles came from the successful CryptQueryObject
    // above and are closed exactly once.
    unsafe {
        if !msg.is_null() {
            CryptMsgClose(msg);
        }
        if !store.is_null() {
            CertCloseStore(store, 0);
        }
    }
    return Some((status, publisher));

    /// Pull the signer certificate out of the PKCS#7 message and ask
    /// for its display name.
    fn signer_name(msg: *mut core::ffi::c_void, store: HCERTSTORE) -> Option<String> {
        let mut needed: u32 = 0;
        // SAFETY: a null data pointer with a live size out-param is the
        // documented "how big is it" form of this call.
        let ok = unsafe {
            CryptMsgGetParam(
                msg,
                CMSG_SIGNER_INFO_PARAM,
                0,
                std::ptr::null_mut(),
                &mut needed,
            )
        };
        let header = std::mem::size_of::<CMSG_SIGNER_INFO>();
        if ok == 0 || (needed as usize) < header {
            return None;
        }
        // In u64 words: 8-byte aligned, as CMSG_SIGNER_INFO (its pointers)
        // needs; a Vec<u8> promises only 1, and the cast below would be
        // unaligned (Gemini's review, S-24).
        let mut buf = vec![0u64; (needed as usize).div_ceil(8)];
        // SAFETY: `buf` holds at least `needed` bytes, which is what the
        // sizing call above asked for.
        let ok = unsafe {
            CryptMsgGetParam(
                msg,
                CMSG_SIGNER_INFO_PARAM,
                0,
                buf.as_mut_ptr().cast(),
                &mut needed,
            )
        };
        if ok == 0 || (needed as usize) < header {
            return None;
        }
        // SAFETY: crypt32 filled `buf` with a CMSG_SIGNER_INFO (at least
        // `header` bytes, checked) whose trailing blobs point into the same
        // allocation, which is 8-byte aligned, so the borrow is valid for as
        // long as `buf` is.
        let signer = unsafe { &*(buf.as_ptr().cast::<CMSG_SIGNER_INFO>()) };
        let mut find = unsafe { std::mem::zeroed::<CERT_INFO>() };
        find.Issuer = signer.Issuer;
        find.SerialNumber = signer.SerialNumber;

        // SAFETY: `find` borrows from `buf`, which outlives this call.
        let cert = unsafe {
            CertFindCertificateInStore(
                store,
                // X509_ASN_ENCODING | PKCS_7_ASN_ENCODING
                0x0001 | 0x10000,
                0,
                CERT_FIND_SUBJECT_CERT,
                (&find as *const CERT_INFO).cast(),
                std::ptr::null(),
            )
        };
        if cert.is_null() {
            return None;
        }
        // SAFETY: `cert` is non-null and owned until the free below.
        let len = unsafe {
            CertGetNameStringW(
                cert,
                CERT_NAME_SIMPLE_DISPLAY_TYPE,
                0,
                std::ptr::null(),
                std::ptr::null_mut(),
                0,
            )
        };
        let name = if len > 1 {
            let mut wide = vec![0u16; len as usize];
            // SAFETY: the buffer is exactly the length the sizing call
            // reported, terminator included.
            let written = unsafe {
                CertGetNameStringW(
                    cert,
                    CERT_NAME_SIMPLE_DISPLAY_TYPE,
                    0,
                    std::ptr::null(),
                    wide.as_mut_ptr(),
                    len,
                )
            };
            if written > 1 {
                Some(String::from_utf16_lossy(&wide[..written as usize - 1]))
            } else {
                None
            }
        } else {
            None
        };
        // SAFETY: `cert` came from CertFindCertificateInStore and is
        // released exactly once.
        unsafe { CertFreeCertificateContext(cert) };
        name.filter(|s| !s.trim().is_empty())
    }
}

#[cfg(not(windows))]
pub(crate) fn verify_pe(_path: &std::path::Path) -> Option<(&'static str, Option<String>)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_are_the_documented_words() {
        // The UI and the DSL both match on these strings
        // (`signature:valid`), so they are contract, not labels.
        assert_eq!(STATUS_VALID, "valid");
        assert_eq!(STATUS_INVALID, "invalid");
        assert_eq!(STATUS_UNSIGNED, "unsigned");
        assert_eq!(STATUS_EMBEDDED, "embedded");
    }

    /// The signer is read from crypt32's CMSG_SIGNER_INFO, now through an
    /// 8-byte-aligned buffer (S-24). Edge's binary carries an embedded
    /// Authenticode signature; skipped where it is not installed.
    #[cfg(windows)]
    #[test]
    fn the_signer_of_an_embedded_signature_is_read() {
        let edge =
            std::path::Path::new(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe");
        if !edge.is_file() {
            eprintln!("skip: no Edge binary here");
            return;
        }
        let (_, publisher) = verify_pe(edge).expect("a signed binary");
        assert!(publisher.is_some_and(|p| p.contains("Microsoft")));
    }

    #[test]
    fn a_file_that_is_not_a_binary_is_declined_rather_than_called_unsigned() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("notes.txt");
        std::fs::write(&p, b"not a binary").unwrap();
        // Windows says "unknown subject form"; everywhere else the whole
        // function declines. Both are `None`-or-unsigned, never `valid`.
        assert!(!matches!(verify_pe(&p), Some((STATUS_VALID, _))));
    }

    /// The changelog's Security entry, pinned (Build 5, TASK-014): checking
    /// a signature never reaches the network. Without the cache-only flag
    /// the chain engine fetches the issuer URL a file names, so indexing a
    /// planted binary would tell its author when and from where it was seen.
    #[cfg(windows)]
    #[test]
    fn authenticode_never_fetches_a_url_and_never_checks_revocation() {
        use windows_sys::Win32::Security::WinTrust::{
            WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_UI_NONE,
        };
        let policy = trust_policy();
        assert_eq!(policy.ui, WTD_UI_NONE, "no window may open while indexing");
        assert_eq!(
            policy.revocation, WTD_REVOKE_NONE,
            "revocation is a network check"
        );
        assert_ne!(
            policy.provider & WTD_CACHE_ONLY_URL_RETRIEVAL,
            0,
            "chain building may fetch a certificate URL the file names"
        );
        assert_ne!(
            policy.provider & WTD_REVOCATION_CHECK_NONE,
            0,
            "the chain may check revocation"
        );
    }
}
