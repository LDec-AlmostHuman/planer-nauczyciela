//! Lessons of a programme: list and teacher edit (gated).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, load_readable};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::lessons::{Lesson, LessonData};
use domain::plan::{LessonRequirement, valid_requirements};
use serde::Deserialize;
use uuid::Uuid;

/// Lessons of a programme the user can read.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Lesson>>> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    load_readable(&state, &cu, p.class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let lessons = db::lessons::list(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(lessons))
}

/// Lesson edit request.
#[derive(Deserialize)]
pub struct LessonReq {
    topic: String,
    #[serde(default)]
    objectives: Vec<String>,
    #[serde(default)]
    activities: String,
    #[serde(default)]
    homework: Option<String>,
    #[serde(default)]
    reading: Option<String>,
    /// Requirement tags; absent = unchanged (Phase 10).
    #[serde(default)]
    requirements: Option<Vec<LessonRequirement>>,
    /// Culture references; absent = unchanged (Phase 16).
    #[serde(default)]
    culture_refs: Option<Vec<String>>,
}

/// Teacher edits a lesson (owner of the class only).
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<LessonReq>,
) -> ApiResult<Json<Lesson>> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let lesson = db::lessons::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let p = db::programmes::get(&mut tx, lesson.programme_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let class = load_owned(&state, &cu, p.class_id).await?;
    if req.topic.trim().is_empty() || req.topic.chars().count() > 300 {
        return Err(ApiError::bad("invalid_lesson"));
    }
    let objectives: Vec<String> = req
        .objectives
        .into_iter()
        .map(|o| o.trim().to_string())
        .filter(|o| !o.is_empty())
        .collect();
    let homework = req
        .homework
        .as_deref()
        .map(str::trim)
        .filter(|h| !h.is_empty());
    let reading = req.reading.as_deref().filter(|r| !r.is_empty());
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let target = (&class).into();
    let official = crate::podstawa::whole_for_class(&mut tx, &target).await?;
    let lists = crate::podstawa::class_readings(&mut tx, &target).await?;
    tx.commit().await?;
    // A catalogue reading, or (Phase 25 B3) an item of the class's podstawa's reading lists.
    if reading.is_some_and(|r| {
        catalog::readings::reading(r).is_none() && domain::plan::readings::find(&lists, r).is_none()
    }) {
        return Err(ApiError::bad("invalid_lesson"));
    }
    let mut requirements = req.requirements.unwrap_or(lesson.requirements);
    // 2026-12-12 (Phase 25 B3's browser check): a tag picked from the podstawa came with the act's
    // whole text, and 866 of the official requirements are longer than a tag holds (polski I.1.1,
    // 320 characters; łacina ZR I.7, 3340), so such a lesson could not be saved - demo 4A's first
    // among them. A tag of the class's podstawa now gets its official text as a generated plan's
    // does (`official::align`, cut to fit); a code it does not have becomes a tag of its own.
    domain::plan::official::align_tags(&mut requirements, &official);
    if !valid_requirements(&requirements) {
        return Err(ApiError::bad("invalid_lesson"));
    }
    let culture_refs = match req.culture_refs {
        Some(list) => clean_refs(list).ok_or(ApiError::bad("invalid_lesson"))?,
        None => lesson.culture_refs,
    };
    let data = LessonData {
        topic: req.topic.trim(),
        objectives: &objectives,
        activities: req.activities.trim(),
        homework,
        reading,
        requirements: &requirements,
        culture_refs: &culture_refs,
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::lessons::update(&mut tx, id, &data).await?;
    // Phase 22 (C3): a topic of several hours is shared by its hours.
    crate::routes::plan_blocks::share_topic(&mut tx, p.id, id, data.topic).await?;
    let lesson = db::lessons::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(lesson))
}

/// Culture references from the editor: trimmed, empty lines dropped; at most 6 of 200 characters.
fn clean_refs(list: Vec<String>) -> Option<Vec<String>> {
    let refs: Vec<String> = list
        .into_iter()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect();
    (refs.len() <= 6 && refs.iter().all(|r| r.chars().count() <= 200)).then_some(refs)
}
