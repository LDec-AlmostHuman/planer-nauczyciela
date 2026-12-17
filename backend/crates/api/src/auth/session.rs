//! Session tokens and the session cookie.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};

/// Cookie name.
pub const COOKIE: &str = "js_session";

/// New random token (sent to the browser) and its hash (stored).
pub fn new_token() -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let hash = hash_token(&token);
    (token, hash)
}

/// SHA-256 of a token.
pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// `Set-Cookie` value for a session.
pub fn set_cookie(token: &str, max_age_secs: i64, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("{COOKIE}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age_secs}{secure}")
}

/// `Set-Cookie` value that clears the session.
pub fn clear_cookie() -> String {
    format!("{COOKIE}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0")
}

/// Extract the session token from a `Cookie` header value.
pub fn token_from_header(header: &str) -> Option<&str> {
    header
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v)
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_hash_is_stable_and_differs_from_token() {
        let (t, h) = new_token();
        assert_eq!(hash_token(&t), h);
        assert_ne!(t.as_bytes(), h.as_slice());
    }

    #[test]
    fn test_token_from_header_finds_session_cookie() {
        assert_eq!(token_from_header("a=1; js_session=abc; b=2"), Some("abc"));
        assert_eq!(token_from_header("a=1"), None);
        assert_eq!(token_from_header("js_session="), None);
    }

    #[test]
    fn test_secure_flag_only_when_requested() {
        assert!(set_cookie("t", 60, true).ends_with("; Secure"));
        assert!(!set_cookie("t", 60, false).contains("Secure"));
    }
}
