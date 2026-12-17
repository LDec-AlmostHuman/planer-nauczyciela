//! Protection of accepted parts (Phase 09): lock a whole material or single items, and
//! regenerate one item without touching the rest of the material.

use super::access::{DesignView, load, view};
use super::materials::known;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::studio::materials::Material;
use domain::studio::items::is_item;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

async fn material(state: &AppState, school_id: Uuid, id: Uuid, kind: &str) -> ApiResult<Material> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let m = db::studio::materials::get(&mut tx, id, kind)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(m)
}

/// Lock request.
#[derive(Deserialize)]
pub struct LockReq {
    locked: bool,
}

/// Lock or unlock a whole material.
pub async fn lock(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
    Json(req): Json<LockReq>,
) -> ApiResult<Json<Material>> {
    known(&kind)?;
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::studio::materials::set_locked(&mut tx, id, &kind, req.locked).await? {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(Json(material(&state, school_id, id, &kind).await?))
}

/// Item lock request.
#[derive(Deserialize)]
pub struct ItemLockReq {
    path: String,
    locked: bool,
}

/// Lock or unlock one item.
pub async fn item_lock(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
    Json(req): Json<ItemLockReq>,
) -> ApiResult<Json<Material>> {
    known(&kind)?;
    let (school_id, _) = load(&state, &cu, id).await?;
    let m = material(&state, school_id, id, &kind).await?;
    if !is_item(&kind, &m.content, &req.path) {
        return Err(ApiError::bad("invalid_path"));
    }
    let mut items: Vec<String> = m
        .locked_items
        .into_iter()
        .filter(|p| *p != req.path)
        .collect();
    if req.locked {
        items.push(req.path);
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::materials::set_locked_items(&mut tx, id, &kind, &items).await?;
    tx.commit().await?;
    Ok(Json(material(&state, school_id, id, &kind).await?))
}

/// Item regeneration request.
#[derive(Deserialize)]
pub struct ItemReq {
    path: String,
    #[serde(default)]
    note: String,
    /// Phase 27: make two items of this one (slides only).
    #[serde(default)]
    split: bool,
}

/// Regenerate one item (queued; the rest of the material stays as it is).
pub async fn item_regenerate(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
    Json(req): Json<ItemReq>,
) -> ApiResult<Json<DesignView>> {
    known(&kind)?;
    if req.note.chars().count() > 1000 {
        return Err(ApiError::bad("invalid_tweak"));
    }
    let (school_id, _) = load(&state, &cu, id).await?;
    let m = material(&state, school_id, id, &kind).await?;
    if !is_item(&kind, &m.content, &req.path) {
        return Err(ApiError::bad("invalid_path"));
    }
    if m.locked || m.locked_items.contains(&req.path) {
        return Err(ApiError::bad("item_locked"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let mut instruction = json!({ "path": req.path, "note": req.note.trim() });
    if req.split {
        instruction["split"] = json!(true);
    }
    db::studio::jobs::enqueue(
        &mut tx,
        school_id,
        id,
        "item",
        Some(&kind),
        Some(&instruction),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
