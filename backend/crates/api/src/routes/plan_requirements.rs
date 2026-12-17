//! Phase 25 B6 (2026-12-12; the user: "Drop, offer the map" - "the class page offers 'Przypisz
//! wymagania z nowej podstawy' (the requirements map on the copied plan)"): a plan moved to the
//! next school year onto the new primary text has lessons without requirements
//! (`Programme::requirements_dropped`). "Przypisz wymagania z nowej podstawy" queues one job per
//! dział with such lessons (`generation::stages::requirements`); "Nie teraz" only hides the
//! offer. Either clears it.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::programme_access::{ProgrammeView, owned, view};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use serde_json::json;
use uuid::Uuid;

/// "Przypisz wymagania z nowej podstawy": the map for every dział with lessons that have none.
pub async fn queue(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let outline = p.outline.clone().ok_or(ApiError::bad("lessons_missing"))?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    if db::jobs::busy(&mut tx, id).await? {
        return Err(ApiError::bad("programme_busy"));
    }
    if crate::podstawa::for_class(&mut tx, &(&class).into())
        .await?
        .is_empty()
    {
        return Err(ApiError::bad("podstawa_missing"));
    }
    let lessons = db::lessons::list(&mut tx, id).await?;
    let units: Vec<i32> = outline
        .units
        .iter()
        .map(|u| u.index as i32)
        .filter(|u| {
            lessons
                .iter()
                .any(|l| l.unit_index == *u && l.requirements.is_empty())
        })
        .collect();
    for u in &units {
        db::jobs::enqueue(&mut tx, p.school_id, id, "requirements", Some(*u)).await?;
    }
    db::programmes::clear_requirements_dropped(&mut tx, id).await?;
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "plan_requirements_queued",
        json!({ "programme_id": id, "units": units }),
    )
    .await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(Some(view(&state, p, &class).await?)))
}

/// "Nie teraz": the offer is hidden; the lessons stay as they are.
pub async fn dismiss(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::programmes::clear_requirements_dropped(&mut tx, id).await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(Some(view(&state, p, &class).await?)))
}
