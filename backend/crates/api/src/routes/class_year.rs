//! Phase 24 D (Phase 20 revision 2, item 15; the user, 2026-12-11): "Przenieś na nowy rok
//! szkolny", the notice on the old class ("Zostaw") and the archive. Only the class's own teacher
//! may do any of it (`load_owned`: another teacher gets 404, a school admin 403).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of, validate};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use calendar::CalendarError;
use domain::ClassData;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// Copy the class to the next school year (`domain::class_year`, `db::class_year::copy_work`)
/// and lay the copied plan on the new calendar; returns the new class. The old class stays as it
/// is, with a notice about its new version.
///
/// Phase 25 stage 4d (2026-12-12): a primary class whose copy follows the new text
/// (`catalog::primary::crosses`) takes the new text's newest version, not the old one's, and a
/// language class the new text's level for its old variant (`catalog::variants::new_text_level`);
/// its lessons come without the old requirements (`copy_work`).
pub async fn next_year(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ClassData>> {
    let old = load_owned(&state, &cu, id).await?;
    let mut input = domain::class_year::next_year_input(&old.input).map_err(|e| match e {
        CalendarError::UnknownSchoolYear => ApiError::bad("next_year_unknown"),
        other => other.into(),
    })?;
    let o = &old.input;
    let new_text = catalog::primary::crosses(
        &o.school_type,
        &o.subject,
        o.grade,
        &o.school_year,
        &input.school_year,
    );
    if new_text {
        input.curriculum_version = None;
        if let Some(level) = o
            .variant
            .as_deref()
            .and_then(catalog::variants::new_text_level)
        {
            input.variant = Some(level.to_string());
        }
    }
    validate(&input)?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    // The row stays locked to the commit, so two clicks make one copy.
    if !db::class_year::lock_unmoved(&mut tx, id).await? {
        return Err(ApiError::bad("class_moved"));
    }
    if db::class_year::busy(&mut tx, id).await? {
        return Err(ApiError::bad("class_busy"));
    }
    let new_id = db::classes::create(&mut tx, school_id, cu.user.id, &input).await?;
    db::class_year::copy_work(&mut tx, id, new_id, new_text).await?;
    let class = db::classes::get(&mut tx, new_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    // The lessons get the new year's dates (Phase 22 `relay`: what the calendar has no room for
    // stays undated; a zjazd class without its new dates keeps the lessons as its hours).
    if let Some(p) = db::programmes::by_class(&mut tx, new_id).await? {
        crate::routes::plan_access::relay(&mut tx, &p, &class).await?;
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "class_moved_to_next_year",
        json!({ "class_id": id, "new_class_id": new_id, "school_year": class.input.school_year,
            "new_text": new_text }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(class))
}

/// Request of the archive switch.
#[derive(Debug, Deserialize)]
pub struct ArchiveReq {
    /// Archive (true) or bring back (false).
    pub archived: bool,
}

/// Archive a class or bring it back from "Archiwum".
pub async fn archive(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ArchiveReq>,
) -> ApiResult<Json<ClassData>> {
    load_owned(&state, &cu, id).await?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::class_year::set_archived(&mut tx, id, req.archived).await?;
    let event = if req.archived {
        "class_archived"
    } else {
        "class_unarchived"
    };
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        event,
        json!({ "class_id": id }),
    )
    .await?;
    let class = db::classes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(class))
}

/// "Zostaw": keep the old class without the notice about its new version.
pub async fn keep(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ClassData>> {
    load_owned(&state, &cu, id).await?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::class_year::hide_notice(&mut tx, id).await?;
    let class = db::classes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(class))
}
