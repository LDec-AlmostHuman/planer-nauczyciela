//! Public read-only API v1 for school systems ("we publish, they pull"). Authenticated by school
//! API key; data scoped to the key's school through row-level security; 423 when locked.

use crate::auth::api_key::ApiClient;
use crate::error::{ApiError, ApiResult};
use crate::routes::classes::summary;
use crate::routes::export_data::build;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use domain::{ClassData, ClassSummary};
use serde_json::{Value, json};
use uuid::Uuid;

async fn class(state: &AppState, c: ApiClient, id: Uuid) -> ApiResult<ClassData> {
    let mut tx = db::tenant_tx(&state.db, c.school_id).await?;
    let class = db::classes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(class)
}

/// All classes of the school.
pub async fn classes(
    State(state): State<AppState>,
    c: ApiClient,
) -> ApiResult<Json<Vec<ClassSummary>>> {
    let mut tx = db::tenant_tx(&state.db, c.school_id).await?;
    let list = db::classes::list(&mut tx, c.school_id, None).await?;
    tx.commit().await?;
    Ok(Json(list.iter().map(summary).collect()))
}

/// One class with its schedule size.
pub async fn class_detail(
    State(state): State<AppState>,
    c: ApiClient,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let cl = class(&state, c, id).await?;
    let s = calendar::compute(&cl.input.calendar)?;
    Ok(Json(json!({
        "id": cl.id, "name": cl.input.name, "subject": cl.input.subject, "school_type": cl.input.school_type,
        "grade": cl.input.grade, "school_year": cl.input.school_year, "teacher_name": cl.teacher_name,
        "start": cl.input.calendar.start, "end": cl.input.calendar.end,
        "total_lessons": s.total_slots, "teaching_periods": s.teaching_periods
    })))
}

/// Lessons of a class (empty until generated).
pub async fn lessons(
    State(state): State<AppState>,
    c: ApiClient,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    class(&state, c, id).await?;
    let mut tx = db::tenant_tx(&state.db, c.school_id).await?;
    let lessons = match db::programmes::by_class(&mut tx, id).await? {
        Some(p) if p.status == "lessons_ready" => db::lessons::list(&mut tx, p.id).await?,
        _ => Vec::new(),
    };
    tx.commit().await?;
    let out: Vec<Value> = lessons
        .iter()
        .map(|l| json!({ "seq": l.seq, "date": l.date, "period": l.period_index, "unit": l.unit_index,
            "topic": l.topic, "objectives": l.objectives, "homework": l.homework, "reading": l.reading, "ai_generated": l.ai_generated && !l.edited }))
        .collect();
    Ok(Json(json!(out)))
}

/// iCal feed of a class's lessons.
pub async fn calendar_ics(
    State(state): State<AppState>,
    c: ApiClient,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let cl = class(&state, c, id).await?;
    let mut tx = db::tenant_tx(&state.db, c.school_id).await?;
    let p = db::programmes::by_class(&mut tx, id)
        .await?
        .ok_or(ApiError::bad("lessons_missing"))?;
    tx.commit().await?;
    let d = build(&state, &p, &cl).await?;
    Ok((
        [(CONTENT_TYPE, "text/calendar; charset=utf-8")],
        export::lessons_ics(&d),
    )
        .into_response())
}
