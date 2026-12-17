//! Public API authentication: `Authorization: Bearer sk_...`. Calendar apps cannot send headers,
//! so `?key=sk_...` is accepted on `.ics` paths only. The school's licence must be active (423).

use crate::auth::session::hash_token;
use crate::error::{ApiError, ApiResult};
use crate::gate::school_status;
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use rand::rngs::OsRng;
use uuid::Uuid;

/// Key prefix.
pub const PREFIX: &str = "sk_";

/// An authenticated API client.
#[derive(Debug, Clone, Copy)]
pub struct ApiClient {
    /// Key id.
    pub key_id: Uuid,
    /// School.
    pub school_id: Uuid,
}

/// New secret, its display prefix and its hash.
pub fn new_key() -> (String, String, Vec<u8>) {
    let mut bytes = [0u8; 24];
    OsRng.fill_bytes(&mut bytes);
    let secret = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes));
    let prefix = secret.chars().take(PREFIX.len() + 6).collect();
    let hash = hash_token(&secret);
    (secret, prefix, hash)
}

fn secret_from(parts: &Parts) -> Option<String> {
    if let Some(v) = parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        return v.strip_prefix("Bearer ").map(|s| s.trim().to_string());
    }
    if parts.uri.path().ends_with(".ics") {
        return parts
            .uri
            .query()?
            .split('&')
            .find_map(|kv| kv.strip_prefix("key="))
            .map(str::to_string);
    }
    None
}

async fn authenticate(parts: &Parts, state: &AppState) -> ApiResult<ApiClient> {
    let secret = secret_from(parts)
        .filter(|s| s.starts_with(PREFIX))
        .ok_or(ApiError::UNAUTHORIZED)?;
    let mut tx = db::system_tx(&state.db).await?;
    let found = db::api_keys::authenticate(&mut tx, &hash_token(&secret)).await?;
    tx.commit().await?;
    let (key_id, school_id) = found.ok_or(ApiError::UNAUTHORIZED)?;
    if !state.limits.api_key.allow(&key_id.to_string()) {
        return Err(ApiError::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited"));
    }
    if !school_status(state, school_id).await?.0.has_access() {
        return Err(ApiError::LOCKED);
    }
    Ok(ApiClient { key_id, school_id })
}

impl FromRequestParts<AppState> for ApiClient {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        authenticate(parts, state).await
    }
}
