//! Phase 21 (the user: "loop of questions before the first prompt"): the teacher's answers to
//! the assistant's questions, or "Pomiń" - then the first proposal round is queued. Also the way
//! on when the questions could not be asked (the job failed): the proposal comes without them.

use super::access::{DesignView, load_idle, view};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::studio_questions::queue_proposal;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

/// Longest answer kept.
const ANSWER_CHARS: usize = 1000;

/// Answers in the order of the questions, or `skip`.
#[derive(Deserialize)]
pub struct AnswersReq {
    #[serde(default)]
    answers: Vec<String>,
    #[serde(default)]
    skip: bool,
}

/// Keep the answers (none when skipped) and queue the first proposal.
pub async fn answer(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AnswersReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    // Waiting for answers, or still a draft without a proposal (the questions job failed).
    let waiting = design.status == "questions"
        || (design.status == "draft" && design.proposal.is_none() && design.variants.is_empty());
    let mut input = design.input.clone();
    let valid = waiting
        && req.answers.len() <= input.clarifications.len()
        && req
            .answers
            .iter()
            .all(|a| a.chars().count() <= ANSWER_CHARS);
    if !valid {
        return Err(ApiError::bad("invalid_answers"));
    }
    for (i, c) in input.clarifications.iter_mut().enumerate() {
        c.answer = match (req.skip, req.answers.get(i)) {
            (false, Some(a)) => a.trim().to_string(),
            _ => String::new(),
        };
    }
    let answered = input
        .clarifications
        .iter()
        .filter(|c| !c.answer.is_empty())
        .count();
    let variants = if input.start_mode == "options" { 3 } else { 1 };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::designs::set_input(&mut tx, id, &input).await?;
    db::studio::designs::set_status(&mut tx, id, "draft").await?;
    // A failed questions job is not an error any more once the teacher goes on.
    db::studio::jobs::clear_stage(&mut tx, id, "questions").await?;
    queue_proposal(&mut tx, school_id, id, Some(variants)).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_questions_answered",
        json!({ "design_id": id, "answered": answered, "skipped": req.skip }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}
