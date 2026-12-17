//! Phase 27 (the pilot teacher's test 4): the lesson's place in the assistant's queue - make only the materials
//! that are missing after a failure, and take back what still waits.

use super::access::{DesignView, load, load_idle, view};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::studio::items::GENERATION_ORDER;
use uuid::Uuid;

/// "Przygotuj brakujące materiały": the failed jobs again with their own instructions, and a job
/// for every material of the pack that is neither there nor waiting. What is ready stays - so do
/// the teacher's edits (approving the proposal again would start the whole pack over).
pub async fn missing(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    if !matches!(design.status.as_str(), "approved" | "materials_ready") {
        return Err(ApiError::bad("proposal_not_approved"));
    }
    let proposal = design.proposal.ok_or(ApiError::bad("proposal_missing"))?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::jobs::requeue_failed(&mut tx, id).await?;
    let jobs = db::studio::jobs::list(&mut tx, id).await?;
    let ready = db::studio::materials::list(&mut tx, id).await?;
    let multimedia = state.config.multimedia;
    for kind in GENERATION_ORDER {
        let wanted = proposal.pack_scope.iter().any(|k| k == kind)
            && domain::studio::kinds::allowed(kind, multimedia);
        let waits = jobs.iter().any(|j| {
            j.stage == "material"
                && j.kind.as_deref() == Some(kind)
                && !matches!(j.status.as_str(), "done" | "failed")
        });
        if wanted && !waits && !ready.iter().any(|m| m.kind == kind) {
            db::studio::jobs::clear_kind(&mut tx, id, kind).await?;
            db::studio::jobs::enqueue(&mut tx, school_id, id, "material", Some(kind), None).await?;
        }
    }
    if db::studio::jobs::busy(&mut tx, id).await? {
        db::studio::designs::set_status(&mut tx, id, "approved").await?;
    }
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// "Zatrzymaj": the tasks that still wait are taken back; the one being written finishes. The
/// lesson keeps what is ready, and the rest can be made later ("Przygotuj brakujące materiały").
pub async fn stop(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::jobs::stop(&mut tx, id).await?;
    // Nothing is being written any more: the lesson is ready with what it has.
    if design.status == "approved"
        && db::studio::jobs::materials_done(&mut tx, id).await?
        && !db::studio::materials::list(&mut tx, id).await?.is_empty()
    {
        db::studio::designs::set_status(&mut tx, id, "materials_ready").await?;
    }
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
