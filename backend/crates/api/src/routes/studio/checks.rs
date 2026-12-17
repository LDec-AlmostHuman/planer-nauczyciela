//! Pre-share checks (deterministic, instant) and the AI review of the pack (queued job).

use super::access::{DesignView, load, load_idle, view};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::studio::checks::{Check, run};
use serde::Serialize;
use uuid::Uuid;

/// Result of the checks.
#[derive(Serialize)]
pub struct Checks {
    ok: bool,
    checks: Vec<Check>,
}

/// Run the checks on the current pack.
pub async fn checks(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Checks>> {
    let (school_id, design) = load(&state, &cu, id).await?;
    let proposal = design.proposal.ok_or(ApiError::bad("proposal_missing"))?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let materials = db::studio::materials::list(&mut tx, id).await?;
    tx.commit().await?;
    let pairs: Vec<(String, serde_json::Value)> =
        materials.into_iter().map(|m| (m.kind, m.content)).collect();
    let mut checks = run(
        design.input.duration,
        &proposal,
        &pairs,
        design.impacts.len(),
        &design.input.settings.styles,
    );
    if state.config.multimedia {
        // Phase 12 (CR-03): films need a recent availability check.
        let mut tx = db::tenant_tx(&state.db, school_id).await?;
        let sources =
            db::studio::sources::by_ids(&mut tx, cu.user.id, &design.input.source_ids).await?;
        tx.commit().await?;
        let today = (state.today)();
        for s in sources
            .iter()
            .filter(|s| s.video.as_ref().is_some_and(|v| v.unchecked(today)))
        {
            let checked = s.video.as_ref().and_then(|v| v.checked_on);
            checks.push(Check {
                level: "warning",
                code: "video_unchecked",
                kind: None,
                path: None,
                params: serde_json::json!({ "title": s.title, "checked_on": checked }),
            });
        }
    }
    Ok(Json(Checks {
        ok: !checks.iter().any(|c| c.level == "error"),
        checks,
    }))
}

/// Queue the AI review of the pack.
pub async fn review(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    if design.status != "materials_ready" {
        return Err(ApiError::bad("materials_missing"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::jobs::clear_stage(&mut tx, id, "review").await?;
    db::studio::jobs::enqueue(&mut tx, school_id, id, "review", None, None).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
