//! Version history (Phase 09): list, restore and undo for materials; list and restore for the
//! proposal. Restoring keeps the current content as a version (it can be undone); undo steps
//! back and removes the version it used.

use super::access::{DesignView, load, load_idle, view};
use super::materials::known;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::studio::materials::Material;
use db::studio::versions::{self, Version};
use uuid::Uuid;

/// Versions of a material, newest first.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
) -> ApiResult<Json<Vec<Version>>> {
    known(&kind)?;
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let out = versions::list(&mut tx, id, &kind).await?;
    tx.commit().await?;
    Ok(Json(out))
}

async fn saved(tx: &mut db::Tx, id: Uuid, kind: &str) -> ApiResult<Material> {
    db::studio::materials::get(tx, id, kind)
        .await?
        .ok_or(ApiError::NOT_FOUND)
}

/// Restore one version (the current content becomes a version).
pub async fn restore(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind, vid)): Path<(Uuid, String, Uuid)>,
) -> ApiResult<Json<Material>> {
    known(&kind)?;
    let (school_id, _) = load_idle(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let (_, content, _) = versions::content(&mut tx, id, &kind, Some(vid))
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    db::studio::materials::replace(&mut tx, id, &kind, &content, true).await?;
    let m = saved(&mut tx, id, &kind).await?;
    tx.commit().await?;
    Ok(Json(m))
}

/// Undo the last change of a material.
pub async fn undo(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
) -> ApiResult<Json<Material>> {
    known(&kind)?;
    let (school_id, _) = load_idle(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let (vid, content, source) = versions::content(&mut tx, id, &kind, None)
        .await?
        .ok_or(ApiError::bad("no_versions"))?;
    db::studio::materials::set_content(&mut tx, id, &kind, &content, source != "ai").await?;
    versions::delete(&mut tx, vid).await?;
    let m = saved(&mut tx, id, &kind).await?;
    tx.commit().await?;
    Ok(Json(m))
}

/// Proposal versions, newest first.
pub async fn proposal_list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Version>>> {
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let out = versions::list_proposal(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Restore an earlier proposal (the current one becomes a version).
pub async fn proposal_restore(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, vid)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, _) = load_idle(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let p = versions::proposal(&mut tx, id, vid)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    db::studio::designs::set_proposal(&mut tx, id, &p, true).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
