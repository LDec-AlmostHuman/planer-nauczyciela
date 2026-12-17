//! Phase 23 Stage 2, step H6 (the user, 2026-12-11: "teacher should approve deleting it, so
//! automatic, but needs to mention it. Otherwise it stays and when logged in should remind every 30
//! days."): pupils' data kept with the teacher's approval. From 60 days after the school year's
//! end the teacher's pages ask, per class, "Usunąć?"; "Zostaw" asks again 30 days later; "Usuń"
//! deletes the class's register numbers, PINs, homework, hand-ins and grades. The class page can
//! delete them at any time. These routes do not depend on the homework flag: data kept from a time
//! it was on can always be removed.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::load_owned;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use chrono::NaiveDate;
use db::homework::retention::Held;
use domain::homework::retention;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

/// A class's pupil data and when the teacher is asked about it.
#[derive(Serialize)]
pub struct HeldView {
    /// Class.
    pub class_id: Uuid,
    /// Class name.
    pub name: String,
    /// "2026/2027".
    pub school_year: String,
    /// Register numbers.
    pub seats: i64,
    /// Homework.
    pub homework: i64,
    /// Pupils' works.
    pub works: i64,
    /// The day of the (next) question.
    pub ask_from: Option<NaiveDate>,
    /// Asked today.
    pub due: bool,
}

fn view(h: Held, today: NaiveDate) -> HeldView {
    HeldView {
        due: (h.seats + h.homework > 0) && retention::is_due(&h.school_year, h.remind_after, today),
        ask_from: h
            .remind_after
            .or_else(|| retention::due_from(&h.school_year)),
        class_id: h.class_id,
        name: h.name,
        school_year: h.school_year,
        seats: h.seats,
        homework: h.homework,
        works: h.works,
    }
}

/// `GET /api/homework/retention` - the teacher's classes whose pupil data is due for the question.
pub async fn due(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Vec<HeldView>>> {
    let Some(school_id) = cu.school_id() else {
        return Ok(Json(vec![]));
    };
    let today = (state.today)();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let held = db::homework::retention::held_by(&mut tx, cu.user.id).await?;
    tx.commit().await?;
    Ok(Json(
        held.into_iter()
            .map(|h| view(h, today))
            .filter(|v| v.due)
            .collect(),
    ))
}

async fn held(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<(Uuid, Held)> {
    load_owned(state, cu, class_id).await?;
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let h = db::homework::retention::of_class(&mut tx, class_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok((school_id, h))
}

/// `GET /api/classes/{id}/pupil-data`.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<HeldView>> {
    let (_, h) = held(&state, &cu, class_id).await?;
    Ok(Json(view(h, (state.today)())))
}

/// `POST /api/classes/{id}/pupil-data/keep` - "Zostaw - przypomnij za 30 dni".
pub async fn keep(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<HeldView>> {
    let (school_id, h) = held(&state, &cu, class_id).await?;
    let today = (state.today)();
    let next = retention::next_reminder(today);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::homework::retention::remind_after(&mut tx, class_id, next).await?;
    let detail = json!({ "class_id": class_id, "remind_after": next, "seats": h.seats, "homework": h.homework, "works": h.works });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_data_kept",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(
        Held {
            remind_after: Some(next),
            ..h
        },
        today,
    )))
}

/// `DELETE /api/classes/{id}/pupil-data` - "Usuń": numbers, PINs, homework, hand-ins and grades.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<HeldView>> {
    let (school_id, h) = held(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::homework::retention::delete(&mut tx, class_id).await?;
    let detail =
        json!({ "class_id": class_id, "seats": h.seats, "homework": h.homework, "works": h.works });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_data_deleted",
        detail,
    )
    .await?;
    let h = db::homework::retention::of_class(&mut tx, class_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(view(h, (state.today)())))
}
