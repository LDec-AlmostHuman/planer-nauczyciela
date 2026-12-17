//! Studio materials: teacher edits (kept on regeneration, with impacts on the rest of the pack)
//! and regeneration of one material (refused when locked).

use super::access::{DesignView, load, load_idle, view};
use super::impacts::{changed_paths, merge};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::studio::materials::Material;
use domain::studio::impact::detect;
use domain::studio::{ALL_KINDS, Impact, validate_material};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// `not_found` for unknown material kinds.
pub fn known(kind: &str) -> ApiResult<()> {
    if ALL_KINDS.contains(&kind) {
        Ok(())
    } else {
        Err(ApiError::NOT_FOUND)
    }
}

/// Edited material.
#[derive(Deserialize)]
pub struct MaterialReq {
    /// Content.
    pub content: serde_json::Value,
}

/// Validated content of a request (size and shape).
pub fn checked(kind: &str, content: &serde_json::Value) -> ApiResult<()> {
    let size = serde_json::to_string(content).map_or(usize::MAX, |s| s.len());
    if size > 200_000 || validate_material(kind, content).is_err() {
        return Err(ApiError::bad("invalid_material"));
    }
    Ok(())
}

/// Saved material with the places to check.
#[derive(Serialize)]
pub struct Saved {
    material: Material,
    impacts: Vec<Impact>,
}

/// Teacher edits a material (marked as edited, previous content kept as a version); returns the
/// saved material and the impacts of the change, which are also stored on the design.
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
    Json(req): Json<MaterialReq>,
) -> ApiResult<Json<Saved>> {
    known(&kind)?;
    checked(&kind, &req.content)?;
    let (school_id, design) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::studio::materials::list(&mut tx, id).await?;
    let old = all
        .iter()
        .find(|m| m.kind == kind)
        .ok_or(ApiError::NOT_FOUND)?;
    let pairs: Vec<(String, serde_json::Value)> = all
        .iter()
        .map(|m| (m.kind.clone(), m.content.clone()))
        .collect();
    let impacts = detect(&kind, &old.content, &req.content, &pairs);
    let changed = changed_paths(&kind, &old.content, &req.content);
    let stored = merge(design.impacts, &kind, &changed, &impacts);
    db::studio::materials::replace(&mut tx, id, &kind, &req.content, true).await?;
    db::studio::designs::set_impacts(&mut tx, id, &stored).await?;
    let material = db::studio::materials::get(&mut tx, id, &kind)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(Saved { material, impacts }))
}

/// Phase 21: "Popraw" - what the next version should change (empty: make it again).
#[derive(Deserialize)]
pub struct RegenerateReq {
    #[serde(default)]
    note: String,
}

/// Generate one material again (replaces the teacher's edit of that material only; locked
/// items are kept, a locked material is refused). Phase 21: with a note, the next version is
/// made from the current one as the note asks ("Popraw").
pub async fn regenerate(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
    body: Option<Json<RegenerateReq>>,
) -> ApiResult<Json<DesignView>> {
    known(&kind)?;
    let note = body
        .map(|Json(b)| b.note.trim().to_string())
        .unwrap_or_default();
    if note.chars().count() > 1000 {
        return Err(ApiError::bad("invalid_note"));
    }
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    if !matches!(design.status.as_str(), "approved" | "materials_ready") {
        return Err(ApiError::bad("proposal_not_approved"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if db::studio::materials::get(&mut tx, id, &kind)
        .await?
        .is_some_and(|m| m.locked)
    {
        return Err(ApiError::bad("material_locked"));
    }
    // Phase 27 (the pilot teacher's test 3, "w formie oddzielnego pliku"): a material that was not in the
    // pack joins it - the checks, the key and the package then count it in.
    if !domain::studio::kinds::allowed(&kind, state.config.multimedia) {
        return Err(ApiError::bad("invalid_material"));
    }
    if let Some(mut p) = design.proposal
        && !p.pack_scope.is_empty()
        && !p.pack_scope.contains(&kind)
    {
        p.pack_scope.push(kind.clone());
        p.normalise_scope();
        db::studio::designs::set_pack_scope(&mut tx, id, &p.pack_scope).await?;
    }
    db::studio::jobs::clear_kind(&mut tx, id, &kind).await?;
    db::studio::jobs::enqueue(
        &mut tx,
        school_id,
        id,
        "material",
        Some(&kind),
        Some(&json!({ "force": true, "note": note })),
    )
    .await?;
    db::studio::designs::set_status(&mut tx, id, "approved").await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
