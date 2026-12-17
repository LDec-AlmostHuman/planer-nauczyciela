//! School admin: API keys for school systems (gated).

use crate::auth::CurrentUser;
use crate::auth::api_key::new_key;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::api_keys::ApiKey;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

/// Keys of the admin's school.
pub async fn list(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Vec<ApiKey>>> {
    let school_id = cu.require_school_admin()?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let keys = db::api_keys::list(&mut tx, school_id).await?;
    tx.commit().await?;
    Ok(Json(keys))
}

/// Create request.
#[derive(Deserialize)]
pub struct CreateReq {
    name: String,
}

/// Create a key; the secret is returned only in this response.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<CreateReq>,
) -> ApiResult<Json<Value>> {
    let school_id = cu.require_school_admin()?;
    let name = req.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(ApiError::bad("invalid_key_name"));
    }
    let (secret, prefix, hash) = new_key();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let key = db::api_keys::create(&mut tx, school_id, name, &prefix, &hash, cu.user.id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "api_key_created",
        json!({ "key_id": key.id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "key": key, "secret": secret })))
}

/// Revoke a key.
pub async fn revoke(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let school_id = cu.require_school_admin()?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::api_keys::revoke(&mut tx, id).await? {
        return Err(ApiError::NOT_FOUND);
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "api_key_revoked",
        json!({ "key_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
