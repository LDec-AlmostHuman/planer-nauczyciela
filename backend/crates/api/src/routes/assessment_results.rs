//! Results of an assessment (Phase 12, COMPLIANCE-REVIEW: CR-02): entries per student, validated
//! against the assessment, the scale and the class roster; and an assessment created from a studio
//! quiz. No AI in grading.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::assessments::{AssessmentView, guard, insert, own, view};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::grading::entry::{AssessmentInput, EntryInput};
use serde::Deserialize;
use uuid::Uuid;

/// Entries request.
#[derive(Deserialize)]
pub struct EntriesReq {
    entries: Vec<EntryInput>,
}

/// Store results (each validated; students must be on the class list).
pub async fn entries(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(aid): Path<Uuid>,
    Json(req): Json<EntriesReq>,
) -> ApiResult<Json<AssessmentView>> {
    let (school_id, a) = own(&state, &cu, aid).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let scale = db::grading::scale(&mut tx, school_id).await?;
    let students = db::roster::list(&mut tx, a.class_id).await?;
    let ok = req.entries.len() <= 60
        && req.entries.iter().all(|e| {
            students.iter().any(|s| s.id == e.student_id) && e.valid(&a.input, scale.as_ref())
        });
    if !ok {
        return Err(ApiError::bad("invalid_entry"));
    }
    db::grading_entries::put(&mut tx, school_id, aid, &req.entries).await?;
    let v = view(&mut tx, a, scale.as_ref()).await?;
    tx.commit().await?;
    Ok(Json(v))
}

/// Create a points assessment from a studio quiz (max points of group A).
pub async fn from_design(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, design_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<AssessmentView>> {
    let school_id = guard(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let design = db::studio::designs::get(&mut tx, design_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let quiz = db::studio::materials::get(&mut tx, design_id, "quiz").await?;
    tx.commit().await?;
    if design.teacher_id != cu.user.id || design.input.class_id != Some(id) {
        return Err(ApiError::NOT_FOUND);
    }
    let quiz = quiz.ok_or(ApiError::bad("materials_missing"))?;
    let points: u64 = quiz
        .content
        .pointer("/variants/0/questions")
        .and_then(|q| q.as_array())
        .map_or(0, |q| q.iter().filter_map(|x| x["points"].as_u64()).sum());
    let a = AssessmentInput {
        title: quiz.content["title"]
            .as_str()
            .unwrap_or("Kartkówka")
            .chars()
            .take(120)
            .collect(),
        date: (state.today)(),
        category: "kartkowka".into(),
        area: "knowledge".into(),
        kind: "points".into(),
        max_points: Some(points as f64),
        levels: vec![],
        weight: 1,
    };
    Ok(Json(
        insert(&state, school_id, id, &a, Some(design_id)).await?,
    ))
}
