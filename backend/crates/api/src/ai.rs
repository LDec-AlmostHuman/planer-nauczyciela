//! Phase 21 (2026-12-10, the user: "Each teacher or school provides the API key"): the teacher's
//! or school's own Claude / OpenAI key - stored encrypted (AES-256-GCM, key derived from
//! `AI_KEY_SECRET`), decrypted only to send it with a task to the gateway.

use aes_gcm::aead::{Aead, AeadCore, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use db::PgConnection;
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Where a task's AI runs when it is not the gateway's own model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiRoute {
    /// `anthropic` | `openai`.
    pub provider: String,
    /// Model id (empty = provider default).
    pub model: String,
    /// The API key in plain text (only in memory, only for the call).
    pub key: String,
}

impl AiRoute {
    /// Phase 22: the teacher's own ChatGPT or Claude chat (copy and paste, no key).
    pub fn chat() -> Self {
        AiRoute {
            provider: "chat".into(),
            model: String::new(),
            key: String::new(),
        }
    }

    /// True for the teacher's own chat.
    pub fn is_chat(&self) -> bool {
        self.provider == "chat"
    }
}

/// Why a task cannot get its AI route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// A cloud assistant is chosen but no working key is stored (or it cannot be decrypted).
    KeyMissing,
    /// Database error.
    Db,
}

fn cipher(secret: &str) -> Aes256Gcm {
    let k: [u8; 32] = Sha256::digest(secret.as_bytes()).into();
    Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&k))
}

/// Encrypt a key: 12-byte nonce followed by the ciphertext. `None` without a secret.
pub fn encrypt(secret: &str, key: &str) -> Option<Vec<u8>> {
    if secret.is_empty() {
        return None;
    }
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ct = cipher(secret).encrypt(&nonce, key.as_bytes()).ok()?;
    let mut out = nonce.to_vec();
    out.extend_from_slice(&ct);
    Some(out)
}

/// Decrypt a stored key; `None` when the secret changed or the data is damaged.
pub fn decrypt(secret: &str, blob: &[u8]) -> Option<String> {
    if secret.is_empty() || blob.len() < 13 {
        return None;
    }
    let (nonce, ct) = blob.split_at(12);
    let pt = cipher(secret).decrypt(Nonce::from_slice(nonce), ct).ok()?;
    String::from_utf8(pt).ok()
}

/// What the teacher sees of a stored key: its last four characters.
pub fn hint(key: &str) -> String {
    let chars: Vec<char> = key.trim().chars().collect();
    let tail: String = chars[chars.len().saturating_sub(4)..].iter().collect();
    format!("…{tail}")
}

/// The AI route of a teacher's tasks: their own setting, else the school's; `None` = the
/// gateway's own model (Bielik). In a kit started for a cloud assistant there is no local model,
/// so a missing key is an error at once instead of a job waiting for a model that never comes.
pub async fn route_for(
    conn: &mut PgConnection,
    secret: &str,
    kit_ai: &str,
    school_id: Uuid,
    user_id: Option<Uuid>,
) -> Result<Option<AiRoute>, RouteError> {
    let s = db::ai::effective(conn, school_id, user_id)
        .await
        .map_err(|_| RouteError::Db)?;
    match s {
        // Phase 22: the teacher's own chat needs no key.
        Some(s) if s.provider == "chat" => Ok(Some(AiRoute::chat())),
        Some(s) if s.provider != "local" => {
            let key = s
                .api_key_enc
                .as_deref()
                .and_then(|b| decrypt(secret, b))
                .ok_or(RouteError::KeyMissing)?;
            Ok(Some(AiRoute {
                provider: s.provider,
                model: s.model,
                key,
            }))
        }
        _ if kit_ai == "cloud" => Err(RouteError::KeyMissing),
        // Phase 22: a kit started for the teacher's own chat (no local model, no key).
        _ if kit_ai == "chat" => Ok(Some(AiRoute::chat())),
        _ => Ok(None),
    }
}

/// Phase 22: the teacher's assistant is their own ChatGPT or Claude chat (their setting, else
/// the school's, else a kit started for the chat).
/// E3 (kit rehearsal, 2026-12-10): a saved "Bielik" counts as no setting, as in `route_for` - a
/// kit first started with Bielik and switched to the chat ("Zmień asystenta AI") sent the jobs to
/// the chat while the lesson itself was not in chat mode.
pub async fn is_chat(
    conn: &mut PgConnection,
    kit_ai: &str,
    school_id: Uuid,
    user_id: Uuid,
) -> Result<bool, db::DbError> {
    Ok(
        match db::ai::effective(conn, school_id, Some(user_id)).await? {
            Some(s) if s.provider != "local" => s.provider == "chat",
            _ => kit_ai == "chat",
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_round_trips_and_differs_each_time() {
        let a = encrypt("s3cret", "sk-ant-api03-abcd").expect("encrypt");
        let b = encrypt("s3cret", "sk-ant-api03-abcd").expect("encrypt");
        assert_ne!(a, b, "a fresh nonce every time");
        assert_eq!(decrypt("s3cret", &a).as_deref(), Some("sk-ant-api03-abcd"));
        assert!(!a.windows(4).any(|w| w == b"abcd"), "no plain text stored");
    }

    #[test]
    fn test_wrong_secret_or_damaged_data_gives_nothing() {
        let a = encrypt("s3cret", "sk-test").expect("encrypt");
        assert_eq!(decrypt("other", &a), None);
        assert_eq!(decrypt("s3cret", &a[..10]), None);
        assert_eq!(encrypt("", "sk-test"), None);
    }

    #[test]
    fn test_hint_shows_only_the_last_four_characters() {
        assert_eq!(hint("sk-ant-api03-xyz9"), "…xyz9");
        assert_eq!(hint("ab"), "…ab");
    }
}
