//! Unit materials: generate for all units, list, teacher edit (gated).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::programme_access::{ProgrammeView, owned, readable, view};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::materials::MaterialsItem;
use domain::materials::UnitMaterials;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// Queue one materials job per unit (edited units are kept by the worker).
pub async fn generate(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ProgrammeView>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let outline = p.outline.clone().ok_or(ApiError::bad("outline_missing"))?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    if p.status != "lessons_ready" || db::jobs::busy(&mut tx, id).await? {
        return Err(ApiError::bad("programme_busy"));
    }
    // 2026-12-11: materials waiting for the teacher's chat are not "busy", but asked for again
    // they would wait twice.
    if db::plan_chat::waiting(&mut tx, id)
        .await?
        .iter()
        .any(|w| w.stage == "materials")
    {
        return Err(ApiError::bad("programme_busy"));
    }
    for u in &outline.units {
        db::jobs::enqueue(&mut tx, p.school_id, id, "materials", Some(u.index as i32)).await?;
    }
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "materials_requested",
        json!({ "programme_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, p, &class).await?))
}

/// Materials of all units.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<MaterialsItem>>> {
    let (p, _) = readable(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    let items = db::materials::list(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(items))
}

/// Edit request.
#[derive(Deserialize)]
pub struct EditReq {
    content: UnitMaterials,
}

/// Teacher edits the materials of one unit.
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, unit)): Path<(Uuid, i32)>,
    Json(req): Json<EditReq>,
) -> ApiResult<Json<MaterialsItem>> {
    let (p, _) = owned(&state, &cu, id).await?;
    if req.content.summary.trim().is_empty() {
        return Err(ApiError::bad("invalid_materials"));
    }
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    if !db::materials::update(&mut tx, id, unit, &req.content).await? {
        return Err(ApiError::NOT_FOUND);
    }
    let item = db::materials::list(&mut tx, id)
        .await?
        .into_iter()
        .find(|m| m.unit_index == unit)
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(item))
}
