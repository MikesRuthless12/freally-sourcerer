//! The token another PC must show: made here, shown to the person once, kept only as a hash.

use ring::digest::{SHA256, digest};
use ring::rand::{SecureRandom, SystemRandom};

/// A new token: 24 random bytes from the system's generator, as 48 lowercase hex digits
/// (easy to copy, no character a shell or a form would mangle).
pub fn new_token() -> String {
    let mut bytes = [0u8; 24];
    SystemRandom::new()
        .fill(&mut bytes)
        .expect("the system's random number generator failed");
    hex(&bytes)
}

/// What is kept of a token: its SHA-256, in hex. The token itself is shown once and never
/// written down, so reading the settings file never gives anyone the way in.
pub fn hash_token(token: &str) -> String {
    hex(digest(&SHA256, token.trim().as_bytes()).as_ref())
}

/// Whether `token` is the one whose hash is `kept`, compared in constant time.
pub fn token_matches(token: &str, kept: &str) -> bool {
    let given = hash_token(token);
    let (a, b) = (given.as_bytes(), kept.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0xf) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_new_each_time_and_easy_to_copy() {
        let (a, b) = (new_token(), new_token());
        assert_ne!(a, b);
        assert_eq!(a.len(), 48);
        assert!(
            a.bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "{a}"
        );
    }

    #[test]
    fn only_the_token_itself_matches_its_hash() {
        let token = new_token();
        let kept = hash_token(&token);
        assert_ne!(kept, token, "the token is never kept as itself");
        assert!(token_matches(&token, &kept));
        assert!(
            token_matches(&format!(" {token}\n"), &kept),
            "a pasted newline is forgiven"
        );
        assert!(!token_matches(&new_token(), &kept));
        assert!(!token_matches("", &kept));
        assert!(!token_matches(&token, ""));
        assert!(!token_matches(&token, &kept[..10]));
    }
}
