//! Lesson designs: list, create (queues the first proposal round, or opens the student round -
//! Phase 11), read, delete, start from a year-plan lesson. The class profile is in `profile.rs`.

use super::access::{DesignView, load, view};
use super::rounds::RoundReq;
use super::validate;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::studio::designs::Design;
use domain::studio::DesignInput;
use serde_json::json;
use uuid::Uuid;

/// The user's designs, newest first.
pub async fn list(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Vec<Design>>> {
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let out = db::studio::designs::list(&mut tx, cu.user.id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Check that a year-plan lesson belongs to the given (own) class.
async fn lesson_in_class(
    state: &AppState,
    school_id: Uuid,
    lesson_id: Uuid,
    class_id: Uuid,
) -> ApiResult<db::lessons::Lesson> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let lesson = db::lessons::get(&mut tx, lesson_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let programme = db::programmes::get(&mut tx, lesson.programme_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    if programme.class_id != class_id {
        return Err(ApiError::NOT_FOUND);
    }
    Ok(lesson)
}

/// Store the design and queue its first proposal round ("options" asks for 3 alternatives).
/// Phase 21: with `ask`, the assistant first asks the teacher up to three questions.
/// Phase 22: with `chat`, the lesson is prepared in the teacher's own ChatGPT or Claude chat - the
/// proposal straight away (the teacher talks with the chat; no questions round of its own).
pub(super) async fn start(
    state: &AppState,
    cu: &CurrentUser,
    input: &DesignInput,
    round: Option<&RoundReq>,
    ask: bool,
    chat: bool,
) -> ApiResult<DesignView> {
    validate::input(input, state.config.multimedia)?;
    // Phase 11: "Zaprojektujmy z uczniami" collects anonymous answers first (CR-04).
    let collecting = input.start_mode == "with_students";
    if collecting && !state.config.student_input {
        return Err(ApiError::bad("feature_disabled"));
    }
    let school_id = school_of(cu)?;
    if let Some(class_id) = input.class_id {
        load_owned(state, cu, class_id).await?;
        if let Some(lesson_id) = input.lesson_id {
            lesson_in_class(state, school_id, lesson_id, class_id).await?;
        }
    } else if input.lesson_id.is_some() {
        return Err(ApiError::bad("invalid_design"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    // Phase 22: with the chat as the teacher's assistant every lesson is prepared there.
    let chat =
        chat || crate::ai::is_chat(&mut tx, &state.config.kit_ai, school_id, cu.user.id).await?;
    // The questions are then asked by the chat itself, in the conversation - no paste of their own.
    let chat_questions = ask && chat;
    let ask = ask && !chat;
    let owned = db::studio::sources::by_ids(&mut tx, cu.user.id, &input.source_ids).await?;
    if owned.len() != input.source_ids.len() {
        return Err(ApiError::bad("invalid_design"));
    }
    let id = db::studio::designs::create(&mut tx, school_id, cu.user.id, input).await?;
    if chat {
        db::studio::chat::set_mode(&mut tx, id, true).await?;
    }
    if collecting {
        super::rounds::open(&mut tx, school_id, id, &input.topic, round).await?;
        tx.commit().await?;
        return view(state, school_id, id).await;
    }
    let variants = if input.start_mode == "options" { 3 } else { 1 };
    db::studio::jobs::enqueue(
        &mut tx,
        school_id,
        id,
        if ask { "questions" } else { "proposal" },
        None,
        Some(&if chat_questions {
            json!({ "variants": variants, "chat_questions": true })
        } else {
            json!({ "variants": variants })
        }),
    )
    .await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_design_requested",
        json!({ "design_id": id }),
    )
    .await?;
    tx.commit().await?;
    view(state, school_id, id).await
}

/// Create a design.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<CreateReq>,
) -> ApiResult<Json<DesignView>> {
    let mut input = req.input;
    // Phase 24 A: an older page may still send the former lists.
    domain::studio::taxonomy::normalize(&mut input);
    input.student_input = None;
    input.clarifications = Vec::new();
    // Phase 21: a wzór left as the usual layout with no words is not kept.
    input.settings.styles.retain(|_, s| !s.is_plain());
    let round = req.round.as_ref();
    let view = start(&state, &cu, &input, round, req.questions, req.chat).await?;
    // Phase 21 (the pilot teacher: "wybierz wzór"): this lesson's wzór of each chosen material becomes the
    // teacher's default for the next one; kinds not chosen keep what was saved before.
    let chosen: domain::studio::styles::Styles = input
        .settings
        .pack_scope
        .iter()
        .map(|k| {
            (
                k.clone(),
                input.settings.styles.get(k).cloned().unwrap_or_default(),
            )
        })
        .collect();
    let styles = domain::studio::styles::remembered(&cu.user.material_styles, &chosen);
    if styles != cu.user.material_styles {
        let mut tx = db::system_tx(&state.db).await?;
        db::users::set_material_styles(&mut tx, cu.user.id, &styles).await?;
        tx.commit().await?;
    }
    Ok(Json(view))
}

/// New design, optionally with the student round settings.
#[derive(serde::Deserialize)]
pub struct CreateReq {
    #[serde(flatten)]
    input: DesignInput,
    #[serde(default)]
    round: Option<RoundReq>,
    /// Phase 21: ask the teacher a few questions before the first proposal.
    #[serde(default)]
    questions: bool,
    /// Phase 22: prepare the lesson in the teacher's own ChatGPT or Claude chat.
    #[serde(default)]
    chat: bool,
}

/// One design with jobs and materials.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, _) = load(&state, &cu, id).await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// Delete a design with its materials and jobs.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::designs::delete(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
