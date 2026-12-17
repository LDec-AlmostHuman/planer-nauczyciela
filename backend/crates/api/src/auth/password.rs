//! Argon2 password hashing and temporary password generation.

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use rand::Rng;
use rand::rngs::OsRng;

/// Minimum accepted password length.
pub const MIN_LEN: usize = 10;

/// Hash a password.
pub fn hash(password: &str) -> Option<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .ok()
        .map(|h| h.to_string())
}

/// Verify a password against a stored hash.
pub fn verify(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored)
        .map(|h| {
            Argon2::default()
                .verify_password(password.as_bytes(), &h)
                .is_ok()
        })
        .unwrap_or(false)
}

/// A fixed hash used to spend the same verification time for unknown accounts.
pub fn dummy_hash() -> &'static str {
    static H: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    H.get_or_init(|| hash("dummy-password-for-timing").unwrap_or_default())
}

/// Generate a readable temporary password (no ambiguous characters).
pub fn temporary() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut rng = OsRng;
    (0..12)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_then_verify_accepts_correct_password() {
        let h = hash("correct horse").unwrap();
        assert!(verify("correct horse", &h));
    }

    #[test]
    fn test_verify_rejects_wrong_password_and_garbage_hash() {
        let h = hash("correct horse").unwrap();
        assert!(!verify("wrong", &h));
        assert!(!verify("x", "not-a-hash"));
    }

    #[test]
    fn test_temporary_password_has_expected_length() {
        let p = temporary();
        assert_eq!(p.len(), 12);
        assert!(p.len() >= MIN_LEN);
    }
}
