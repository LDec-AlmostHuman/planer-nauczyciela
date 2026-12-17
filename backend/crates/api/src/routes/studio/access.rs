//! Access to lesson designs: each teacher sees and changes only their own designs.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::school_of;
use crate::state::AppState;
use db::studio::designs::Design;
use db::studio::jobs::StudioJob;
use db::studio::materials::Material;
use serde::Serialize;
use uuid::Uuid;

/// Design as sent to the UI: stored design plus jobs and materials.
#[derive(Serialize)]
pub struct DesignView {
    /// Design.
    #[serde(flatten)]
    pub design: Design,
    /// Jobs of the current round.
    pub jobs: Vec<StudioJob>,
    /// Materials.
    pub materials: Vec<Material>,
    /// A job is queued or running.
    pub busy: bool,
    /// Phase 27: the teacher's other lessons the assistant works on first.
    pub ahead: Vec<db::studio::jobs::Ahead>,
    /// Student round (Phase 11), when the design was started with the students.
    pub round: Option<super::rounds::RoundView>,
    /// Phase 21: the pre-share checks of the pack as it is now, so each material shows its
    /// own findings as soon as it is generated.
    pub checks: Vec<domain::studio::checks::Check>,
}

/// Load the user's own design (`not_found` for other users' designs).
pub async fn load(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<(Uuid, Design)> {
    let school_id = school_of(cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let design = db::studio::designs::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    if design.teacher_id != cu.user.id {
        return Err(ApiError::NOT_FOUND);
    }
    Ok((school_id, design))
}

/// Load the user's design and refuse when a job is still running.
pub async fn load_idle(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<(Uuid, Design)> {
    let (school_id, design) = load(state, cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let busy = db::studio::jobs::busy(&mut tx, id).await?;
    tx.commit().await?;
    if busy {
        return Err(ApiError::bad("studio_busy"));
    }
    Ok((school_id, design))
}

/// Full view of a design (re-read after changes).
pub async fn view(state: &AppState, school_id: Uuid, id: Uuid) -> ApiResult<DesignView> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let design = db::studio::designs::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let jobs = db::studio::jobs::list(&mut tx, id).await?;
    let ahead = if jobs.iter().any(|j| j.status == "queued") {
        db::studio::jobs::ahead(&mut tx, id).await?
    } else {
        Vec::new()
    };
    let mut materials = db::studio::materials::list(&mut tx, id).await?;
    let round = match db::studio::rounds::get(&mut tx, id).await? {
        Some(r) => Some(super::rounds::view(
            r,
            &db::studio::rounds::responses(&mut tx, id).await?,
        )),
        None => None,
    };
    tx.commit().await?;
    // Phase 21: the documents of materials changed since the last view are built now.
    super::doc_check::refresh(state, school_id, &design, &mut materials).await?;
    let busy = jobs
        .iter()
        .any(|j| j.status == "queued" || j.status == "running");
    let checks = match &design.proposal {
        Some(p) if !materials.is_empty() => {
            let pairs: Vec<(String, serde_json::Value)> = materials
                .iter()
                .map(|m| (m.kind.clone(), m.content.clone()))
                .collect();
            domain::studio::checks::run(
                design.input.duration,
                p,
                &pairs,
                design.impacts.len(),
                &design.input.settings.styles,
            )
        }
        _ => Vec::new(),
    };
    Ok(DesignView {
        design,
        jobs,
        materials,
        busy,
        ahead,
        round,
        checks,
    })
}
