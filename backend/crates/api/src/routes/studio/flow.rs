//! Proposal flow: quick tweaks (new AI round), choosing an alternative, teacher edits and
//! approval (queues one job per material in the pack).

use super::access::{DesignView, load_idle, view};
use super::validate::{self, TWEAKS};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::studio::Proposal;
use domain::studio::items::GENERATION_ORDER;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// Tweak request.
#[derive(Deserialize)]
pub struct TweakReq {
    kind: String,
    #[serde(default)]
    note: String,
}

/// Ask the AI to change the current proposal.
pub async fn tweak(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<TweakReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    let valid = TWEAKS.contains(&req.kind.as_str())
        && req.note.chars().count() <= 1000
        && (req.kind != "custom" || !req.note.trim().is_empty());
    if !valid {
        return Err(ApiError::bad("invalid_tweak"));
    }
    if design.proposal.is_none() {
        return Err(ApiError::bad("proposal_missing"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::jobs::clear_stage(&mut tx, id, "proposal").await?;
    let instruction =
        json!({ "variants": 1, "tweak": { "kind": req.kind, "note": req.note.trim() } });
    db::studio::jobs::enqueue(&mut tx, school_id, id, "proposal", None, Some(&instruction)).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Ask for a fresh proposal round (after a failed job, or for new alternatives).
pub async fn retry(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    let variants = if design.input.start_mode == "options" {
        3
    } else {
        1
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::jobs::clear_stage(&mut tx, id, "proposal").await?;
    // Phase 21: after failed questions the retry goes straight to the proposal.
    db::studio::jobs::clear_stage(&mut tx, id, "questions").await?;
    db::studio::jobs::enqueue(
        &mut tx,
        school_id,
        id,
        "proposal",
        None,
        Some(&json!({ "variants": variants })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Choice of an alternative.
#[derive(Deserialize)]
pub struct ChooseReq {
    variant: usize,
}

/// Take one of the alternatives as the proposal.
pub async fn choose(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ChooseReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    let chosen = design
        .variants
        .get(req.variant)
        .ok_or(ApiError::bad("invalid_variant"))?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::designs::set_proposal(&mut tx, id, chosen, false).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Edited proposal.
#[derive(Deserialize)]
pub struct ProposalReq {
    proposal: Proposal,
}

/// Teacher edits the proposal (before or after approval; approving again rebuilds the pack).
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ProposalReq>,
) -> ApiResult<Json<DesignView>> {
    validate::proposal(&req.proposal, state.config.multimedia)?;
    let (school_id, _) = load_idle(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::designs::set_proposal(&mut tx, id, &req.proposal, true).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Approve the proposal: queue the materials of its pack. Earlier materials are replaced,
/// except the ones the teacher locked.
pub async fn approve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    let proposal = design.proposal.ok_or(ApiError::bad("proposal_missing"))?;
    // Tasks and questions first, so slides and scenario steps can refer to them (Phase 09).
    let scope: Vec<&str> = GENERATION_ORDER
        .iter()
        .copied()
        .filter(|k| {
            let chosen = proposal.pack_scope.iter().any(|p| p == k);
            // Optional kinds only when chosen and (animation) the multimedia flag is on - CR-03.
            if domain::studio::OPTIONAL_KINDS.contains(k) {
                chosen && state.config.multimedia
            } else if proposal.pack_scope.is_empty() {
                // Phase 21: no choice means the default pack, not every kind there is.
                domain::studio::MATERIAL_KINDS.contains(k)
            } else {
                chosen
            }
        })
        .collect();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::materials::clear_unlocked(&mut tx, id).await?;
    db::studio::jobs::clear_stage(&mut tx, id, "material").await?;
    for kind in &scope {
        db::studio::jobs::enqueue(&mut tx, school_id, id, "material", Some(kind), None).await?;
    }
    db::studio::designs::set_status(&mut tx, id, "approved").await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_design_approved",
        json!({ "design_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
