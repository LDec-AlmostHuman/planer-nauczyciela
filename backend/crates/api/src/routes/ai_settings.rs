//! Phase 21 (2026-12-10): "Asystent AI" - which assistant writes the lessons. The school admin
//! sets the school's default, a teacher may set their own (it wins). Claude and ChatGPT take an
//! API key of the school or teacher - paid separately by the provider, not a Claude Pro or
//! ChatGPT Plus subscription. The key is checked with the provider, stored encrypted and never
//! shown again (only its last four characters).

use crate::ai;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::client::{Caller, GatewayError, call};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use db::ai::{AiSetting, NewSetting};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// Providers the settings page offers. Gemini is listed but inactive ("wkrótce", the user
/// 2026-12-10); `local` is Bielik on this computer or the hosted model. Phase 22: `chat` is the
/// teacher's own ChatGPT or Claude chat in the browser - copy and paste, no key.
const PROVIDERS: [(&str, bool); 5] = [
    ("local", true),
    ("anthropic", true),
    ("openai", true),
    ("chat", true),
    ("gemini", false),
];

/// Providers that take an API key.
fn keyed(provider: &str) -> bool {
    provider != "local" && provider != "chat"
}

/// A stored setting as the page shows it (never the key).
#[derive(Serialize)]
struct Shown {
    provider: String,
    model: String,
    key_hint: String,
}

fn shown(s: Option<AiSetting>) -> Option<Shown> {
    s.map(|s| Shown {
        provider: s.provider,
        model: s.model,
        key_hint: s.key_hint,
    })
}

fn school(cu: &CurrentUser) -> Result<Uuid, ApiError> {
    cu.school_id().ok_or(ApiError::FORBIDDEN)
}

/// `GET /api/ai`: the school's and the teacher's own setting, and what this portal allows.
pub async fn get(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Value>> {
    let school_id = school(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let school_row = db::ai::get(&mut tx, school_id, None).await?;
    let own = db::ai::get(&mut tx, school_id, Some(cu.user.id)).await?;
    tx.commit().await?;
    let effective = own
        .as_ref()
        .or(school_row.as_ref())
        .map(|s| s.provider.clone())
        // E3 (kit rehearsal): a "Bielik" saved before the kit was switched to the chat is not
        // what writes the lessons there (`ai::route_for` sends them to the chat).
        .filter(|p| !(p == "local" && state.config.kit_ai == "chat"))
        // Phase 22: a kit started for the chat has neither a model nor a key.
        .unwrap_or_else(|| {
            if state.config.kit_ai == "chat" {
                "chat"
            } else {
                "local"
            }
            .into()
        });
    let providers: Vec<Value> = PROVIDERS
        .iter()
        .map(|(id, active)| json!({ "id": id, "active": active }))
        .collect();
    Ok(Json(json!({
        "kit": state.config.kit,
        "kit_ai": state.config.kit_ai,
        "keys_storable": !state.config.ai_key_secret.is_empty(),
        "school": shown(school_row),
        "own": shown(own),
        "effective": effective,
        // Phase 27: a kit started for Claude or ChatGPT before a key is saved has nobody to
        // write the lessons - the page used to say "Bielik na tym komputerze".
        "key_missing": state.config.kit_ai == "cloud" && effective == "local",
        "can_edit_school": cu.require_school_admin().is_ok(),
        "providers": providers,
    })))
}

/// Save request.
#[derive(Deserialize)]
pub struct PutReq {
    /// `local` | `anthropic` | `openai` | `chat` (Phase 22).
    provider: String,
    /// Model id; empty = provider default.
    #[serde(default)]
    model: String,
    /// New API key; absent keeps the stored one.
    #[serde(default)]
    key: Option<String>,
}

/// `PUT /api/ai/own`: the teacher's own assistant.
pub async fn put_own(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<PutReq>,
) -> ApiResult<Json<Value>> {
    let school_id = school(&cu)?;
    save(&state, &cu, school_id, Some(cu.user.id), req).await
}

/// `PUT /api/ai/school`: the school's default (school admin).
pub async fn put_school(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<PutReq>,
) -> ApiResult<Json<Value>> {
    let school_id = cu.require_school_admin()?;
    save(&state, &cu, school_id, None, req).await
}

/// `DELETE /api/ai/own`: back to the school's default.
pub async fn clear_own(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Value>> {
    let school_id = school(&cu)?;
    clear(&state, &cu, school_id, Some(cu.user.id)).await
}

/// `DELETE /api/ai/school`: back to the model of this portal.
pub async fn clear_school(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> ApiResult<Json<Value>> {
    let school_id = cu.require_school_admin()?;
    clear(&state, &cu, school_id, None).await
}

fn valid_model(m: &str) -> bool {
    m.len() <= 100
        && m.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '/'))
}

fn valid_key(k: &str) -> bool {
    (10..=400).contains(&k.len()) && k.chars().all(|c| c.is_ascii_graphic())
}

async fn save(
    state: &AppState,
    cu: &CurrentUser,
    school_id: Uuid,
    user_id: Option<Uuid>,
    req: PutReq,
) -> ApiResult<Json<Value>> {
    let provider = req.provider.trim();
    // A kit started for Claude / ChatGPT (an API key, or Phase 22: the teacher's chat) has no
    // local model to fall back to.
    let no_local = provider == "local"
        && state.config.kit
        && (state.config.kit_ai == "cloud" || state.config.kit_ai == "chat");
    if !PROVIDERS.contains(&(provider, true)) || no_local {
        return Err(ApiError::bad("ai_provider_unavailable"));
    }
    let model = req.model.trim();
    if !valid_model(model) {
        return Err(ApiError::bad("ai_model_invalid"));
    }
    let key = req.key.as_deref().map(str::trim).filter(|k| !k.is_empty());
    if key.is_some_and(|k| !valid_key(k)) {
        return Err(ApiError::bad("ai_key_invalid"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let stored = db::ai::get(&mut tx, school_id, user_id).await?;
    let code = db::licences::covering_code(&mut tx, school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    tx.commit().await?;
    let mut warning: Option<&str> = None;
    let mut new_key: Option<(Vec<u8>, String)> = None;
    if keyed(provider) {
        let plain = match key {
            Some(k) => k.to_string(),
            None => stored
                .as_ref()
                .filter(|s| s.provider == provider)
                .and_then(|s| s.api_key_enc.as_deref())
                .and_then(|b| ai::decrypt(&state.config.ai_key_secret, b))
                .ok_or(ApiError::bad("ai_key_required"))?,
        };
        // The key is tried with the provider before it is kept.
        warning = check(state, &code, provider, &plain).await?;
        if key.is_some() {
            let enc = ai::encrypt(&state.config.ai_key_secret, &plain)
                .ok_or(ApiError::new(StatusCode::CONFLICT, "ai_key_storage_off"))?;
            new_key = Some((enc, ai::hint(&plain)));
        }
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::ai::set(
        &mut tx,
        school_id,
        user_id,
        &NewSetting {
            provider,
            model,
            key: new_key.as_ref().map(|(e, h)| (e.as_slice(), h.as_str())),
        },
    )
    .await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "ai_settings_changed",
        json!({ "scope": if user_id.is_some() { "own" } else { "school" }, "provider": provider,
                "model": model, "new_key": new_key.is_some() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "warning": warning })))
}

/// Try a key with the provider: `Ok(None)` works, `Ok(Some(code))` works but cannot write now
/// (no credit, a limit, or the provider not reachable - kept anyway), `Err` is refused.
async fn check(
    state: &AppState,
    code: &str,
    provider: &str,
    key: &str,
) -> Result<Option<&'static str>, ApiError> {
    let caller = Caller {
        code: code.to_string(),
        ai: Some(ai::AiRoute {
            provider: provider.into(),
            model: String::new(),
            key: key.into(),
        }),
    };
    match call::<_, Value>(state, "/v1/ai/check", &caller, &json!({})).await {
        Ok(_) => Ok(None),
        Err(e @ (GatewayError::KeyRejected | GatewayError::OwnKeysDisabled)) => {
            Err(ApiError::bad(e.code()))
        }
        Err(GatewayError::LicenceRejected) => Err(ApiError::LOCKED),
        Err(e) => Ok(Some(e.code())),
    }
}

async fn clear(
    state: &AppState,
    cu: &CurrentUser,
    school_id: Uuid,
    user_id: Option<Uuid>,
) -> ApiResult<Json<Value>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::ai::clear(&mut tx, school_id, user_id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "ai_settings_cleared",
        json!({ "scope": if user_id.is_some() { "own" } else { "school" } }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

/// Check request: a new key, or the stored one of the teacher (`own`) or the school.
#[derive(Deserialize)]
pub struct CheckReq {
    provider: String,
    #[serde(default)]
    key: Option<String>,
}

/// `POST /api/ai/check`: does the key work, and which models it can use (the model list).
pub async fn check_key(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<CheckReq>,
) -> ApiResult<Json<Value>> {
    let school_id = school(&cu)?;
    let provider = req.provider.trim();
    if !keyed(provider) || !PROVIDERS.contains(&(provider, true)) {
        return Err(ApiError::bad("ai_provider_unavailable"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let stored = db::ai::effective(&mut tx, school_id, Some(cu.user.id)).await?;
    let code = db::licences::covering_code(&mut tx, school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    tx.commit().await?;
    let key = match req.key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        Some(k) if valid_key(k) => k.to_string(),
        Some(_) => return Err(ApiError::bad("ai_key_invalid")),
        None => stored
            .filter(|s| s.provider == provider)
            .and_then(|s| s.api_key_enc)
            .and_then(|b| ai::decrypt(&state.config.ai_key_secret, &b))
            .ok_or(ApiError::bad("ai_key_required"))?,
    };
    let caller = Caller {
        code,
        ai: Some(ai::AiRoute {
            provider: provider.into(),
            model: String::new(),
            key,
        }),
    };
    match call::<_, Value>(&state, "/v1/ai/check", &caller, &json!({})).await {
        Ok(v) => Ok(Json(json!({ "ok": true, "models": v["models"] }))),
        Err(GatewayError::LicenceRejected) => Err(ApiError::LOCKED),
        Err(e) => Ok(Json(json!({ "ok": false, "error": e.code() }))),
    }
}

/// `GET /api/ai/paused`: the teacher's jobs waiting for the provider (the pause popup).
pub async fn paused(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Value>> {
    let school_id = school(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let waiting = db::ai::paused_for(&mut tx, school_id, cu.user.id).await?;
    tx.commit().await?;
    Ok(Json(json!({ "paused": waiting })))
}

/// `POST /api/ai/resume`: "Odśwież" - the waiting jobs are tried now (e.g. after a top-up).
pub async fn resume(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Value>> {
    let school_id = school(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let n = db::ai::resume_now(&mut tx, school_id, cu.user.id).await?;
    tx.commit().await?;
    Ok(Json(json!({ "resumed": n })))
}
