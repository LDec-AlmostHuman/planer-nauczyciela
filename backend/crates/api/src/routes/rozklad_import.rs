//! Phase 17 (the pilot teacher, 2026-11-10): the teacher's own rozkład materiału becomes the plan - no
//! retyping. The browser reads the file (pdf.js text layer, or Tesseract OCR of a scan or photo;
//! Word files are read here) and sends the text; the server parses it into numbered topics, the
//! teacher checks the list, and the plan is created with those topics. The AI then only fills in
//! goals and course, unit by unit, keeping the topics (`fill` jobs).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::routes::programme_access::{ProgrammeView, owned, view};
use crate::rozklad::PlanError;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::rozklad_import::ImportResult;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

/// Text sent by the browser (or typed by the teacher).
#[derive(Deserialize)]
pub struct TextReq {
    text: String,
}

/// Parse a rozkład from text into numbered topics (nothing is stored).
pub async fn parse_text(
    cu: CurrentUser,
    Json(req): Json<TextReq>,
) -> ApiResult<Json<ImportResult>> {
    school_of(&cu)?;
    if req.text.chars().count() > 200_000 {
        return Err(ApiError::bad("invalid_rozklad"));
    }
    // Phase 22 (C4): a table pasted from Excel or Word is read by its columns.
    Ok(Json(domain::rozklad_import::read(&req.text)))
}

/// Text of an attached Word, Excel, CSV, TXT or Markdown file; `null` for other kinds.
pub async fn file_text(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, file_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Value>> {
    load_owned(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_of(&cu)?).await?;
    let (name, _, data) = db::class_files::get(&mut tx, class_id, file_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    // Phase 17: Word, Excel, CSV, TXT and Markdown are read here; PDFs and images in the browser.
    let text = crate::rozklad_files::text(&name, &data);
    Ok(Json(json!({ "text": text })))
}

/// Plan from the checked topics.
#[derive(Deserialize)]
pub struct ImportReq {
    /// Topics in order (as checked/edited by the teacher); Phase 22 (C3): with their hours.
    topics: Vec<crate::rozklad::TopicIn>,
    /// Name of the source file (shown in the plan).
    #[serde(default)]
    source: String,
    /// Replace an existing plan of the class.
    #[serde(default)]
    replace: bool,
}

/// Create the class plan from the teacher's topics (owner only); lessons carry topics only.
pub async fn import(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(req): Json<ImportReq>,
) -> ApiResult<Json<Option<ProgrammeView>>> {
    let class = load_owned(&state, &cu, class_id).await?;
    let school_id = school_of(&cu)?;
    // Phase 22: a class without a timetable takes the rozkład in hours (its lessons get dates when
    // the timetable is added).
    let topics = crate::rozklad::topics(&req.topics);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if let Some(p) = db::programmes::by_class(&mut tx, class_id).await? {
        if !req.replace {
            return Err(ApiError::bad("programme_exists"));
        }
        if db::jobs::busy(&mut tx, p.id).await? {
            return Err(ApiError::bad("programme_busy"));
        }
    }
    let pid = crate::rozklad::create_plan(&mut tx, school_id, &class, &topics, &req.source)
        .await
        .map_err(|e| match e {
            PlanError::Invalid => ApiError::bad("invalid_rozklad"),
            PlanError::TooLong => ApiError::bad("rozklad_too_long"),
            PlanError::Internal => ApiError::INTERNAL,
        })?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "rozklad_imported",
        json!({ "programme_id": pid, "lessons": crate::rozklad::total_hours(&topics) }),
    )
    .await?;
    let p = db::programmes::get(&mut tx, pid)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(Some(view(&state, p, &class).await?)))
}

/// Queue the AI fill of an imported plan: goals and course for every unit, topics kept.
pub async fn fill(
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
    for u in &outline.units {
        db::jobs::enqueue(&mut tx, p.school_id, id, "fill", Some(u.index as i32)).await?;
    }
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(Some(view(&state, p, &class).await?)))
}
