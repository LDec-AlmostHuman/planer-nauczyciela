//! Public student page of a round (Phase 11). COMPLIANCE-REVIEW: CR-04 - input from minors
//! without accounts: no names asked, free text PII-scrubbed on arrival, rate limit per IP, answer
//! cap, round expiry; answers only while the feature is on and the school's licence is active.

use crate::auth::client_ip::ClientIp;
use crate::error::{ApiError, ApiResult};
use crate::generation::pii::scrub;
use crate::routes::studio::{MAX_ANSWERS, PREFERENCES};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use chrono::Utc;
use db::studio::rounds::Round;
use serde::Deserialize;
use serde_json::{Value, json};

/// What a public request needs about the round.
struct Active {
    round: Round,
    topic: String,
    subject: String,
    /// Phase 21: the teacher's own name of the class's subject.
    subject_name: Option<String>,
    collecting: bool,
}

impl Active {
    fn closed(&self) -> bool {
        !self.collecting || self.round.closed(Utc::now())
    }
}

/// Round of a token, if the feature is on and the school's licence active.
async fn active(state: &AppState, token: &str) -> ApiResult<Active> {
    if !state.config.student_input || token.len() > 64 {
        return Err(ApiError::NOT_FOUND);
    }
    let mut tx = db::system_tx(&state.db).await?;
    let round = db::studio::rounds::by_token(&mut tx, token)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let design = db::studio::designs::get(&mut tx, round.design_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let class = match design.input.class_id {
        Some(id) => db::classes::get(&mut tx, id).await?,
        None => None,
    };
    let licences = db::licences::load_verified(&mut tx, round.school_id, &state.keys).await?;
    tx.commit().await?;
    if !licences.iter().any(|l| l.covers((state.today)())) {
        return Err(ApiError::NOT_FOUND);
    }
    let subject_name = class.as_ref().and_then(|c| c.input.subject_name.clone());
    let subject = class.map_or_else(
        || design.input.subject.clone().unwrap_or_default(),
        |c| c.input.subject,
    );
    Ok(Active {
        round,
        topic: design.input.topic,
        subject,
        subject_name,
        collecting: design.status == "collecting",
    })
}

/// What the student sees: topic, subject code and the question (no class, teacher or school).
pub async fn get(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> ApiResult<Json<Value>> {
    let a = active(&state, &token).await?;
    Ok(Json(json!({
        "topic": a.topic, "subject": a.subject, "subject_name": a.subject_name, "question": a.round.question, "options": a.round.options,
        "ask_preferences": a.round.ask_preferences, "closed": a.closed()
    })))
}

/// An anonymous answer.
#[derive(Deserialize)]
pub struct AnswerReq {
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    choices: Vec<u32>,
    #[serde(default)]
    preferences: Vec<String>,
}

/// Store an answer.
pub async fn post(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(token): Path<String>,
    Json(req): Json<AnswerReq>,
) -> ApiResult<Json<Value>> {
    let a = active(&state, &token).await?;
    if a.closed() {
        return Err(ApiError::bad("round_closed"));
    }
    let round = a.round;
    let question = req
        .question
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(scrub);
    let mut choices = req.choices.clone();
    choices.sort_unstable();
    choices.dedup();
    let ok = question.as_deref().is_none_or(|q| q.chars().count() <= 300)
        && choices.iter().all(|c| (*c as usize) < round.options.len())
        && req.preferences.len() <= PREFERENCES.len()
        && req
            .preferences
            .iter()
            .all(|p| PREFERENCES.contains(&p.as_str()))
        && (round.ask_preferences || req.preferences.is_empty())
        && (question.is_some() || !choices.is_empty() || !req.preferences.is_empty());
    if !ok {
        return Err(ApiError::bad("invalid_response"));
    }
    if !state.limits.student_answers.allow(&ip) {
        return Err(ApiError::new(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
        ));
    }
    let mut tx = db::system_tx(&state.db).await?;
    if db::studio::rounds::count(&mut tx, round.design_id).await? >= MAX_ANSWERS {
        return Err(ApiError::bad("round_full"));
    }
    db::studio::rounds::add(
        &mut tx,
        &round,
        question.as_deref(),
        &choices,
        &req.preferences,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
