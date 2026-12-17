//! Phase 21 (2026-12-10): the teacher's or school's own Claude / OpenAI key, sent by the portal
//! with each task (`x-ai-provider`, `x-ai-model`, `x-ai-key`). Without these headers the gateway's
//! own provider runs (Bielik in the kit). Keys are never logged; providers are kept in a small
//! cache keyed by a hash of provider, model and key.

use crate::{Gateway, err, verify_licence};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use llm::{LlmError, Provider};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Providers built from own keys (at most `CAP`; cleared when full).
#[derive(Default)]
pub struct Cache(Mutex<HashMap<[u8; 32], Arc<Provider>>>);

const CAP: usize = 256;

fn header<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
}

/// The provider for this request: the own key from the headers, or the gateway's own. The
/// refusal is boxed (a whole response is large).
pub fn resolve(g: &Gateway, headers: &HeaderMap) -> Result<Arc<Provider>, Box<Response>> {
    let kind = header(headers, "x-ai-provider");
    if kind.is_empty() || kind == "local" {
        return Ok(g.provider.clone());
    }
    if !g.own_keys {
        return Err(Box::new(err(StatusCode::FORBIDDEN, "own_keys_disabled")));
    }
    let (model, key) = (header(headers, "x-ai-model"), header(headers, "x-ai-key"));
    let id: [u8; 32] = Sha256::digest(format!("{kind}\n{model}\n{key}")).into();
    let mut cache = g.own.0.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = cache.get(&id) {
        return Ok(p.clone());
    }
    let p = llm::cloud::config(kind, model, key, g.own_base.as_deref())
        .and_then(|c| Provider::from_config(&c))
        .map_err(|e| {
            Box::new(
                provider_err(&e).unwrap_or_else(|| err(StatusCode::BAD_REQUEST, "own_key_invalid")),
            )
        })?;
    if cache.len() >= CAP {
        cache.clear();
    }
    let p = Arc::new(p);
    cache.insert(id, p.clone());
    Ok(p)
}

/// A provider's limit, credit or key problem as the portal's answer (`None` for other errors).
pub fn provider_err(e: &LlmError) -> Option<Response> {
    Some(match e {
        LlmError::RateLimited(secs) => (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "error": "provider_rate_limited", "retry_after": secs })),
        )
            .into_response(),
        LlmError::Quota(kind) => (
            StatusCode::PAYMENT_REQUIRED,
            Json(json!({ "error": "provider_quota", "kind": kind })),
        )
            .into_response(),
        LlmError::KeyRejected => err(StatusCode::UNAUTHORIZED, "provider_key_rejected"),
        _ => return None,
    })
}

/// `POST /v1/ai/check`: does the own key work, and which models can it use.
pub async fn check(State(g): State<Gateway>, headers: HeaderMap) -> Response {
    if let Err((st, code)) = verify_licence(&g, &headers) {
        return err(st, code);
    }
    if !g.own_keys {
        return err(StatusCode::FORBIDDEN, "own_keys_disabled");
    }
    let kind = header(&headers, "x-ai-provider");
    match llm::cloud::models(kind, header(&headers, "x-ai-key"), g.own_base.as_deref()).await {
        Ok(models) => Json(json!({ "ok": true, "models": models })).into_response(),
        Err(e) => provider_err(&e).unwrap_or_else(|| {
            tracing::warn!(provider = kind, error = %e, "own key check failed");
            err(StatusCode::BAD_GATEWAY, "provider_unreachable")
        }),
    }
}
