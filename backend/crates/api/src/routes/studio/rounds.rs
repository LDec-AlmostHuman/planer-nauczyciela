//! Student rounds on the teacher side (Phase 11, COMPLIANCE-REVIEW: CR-04): settings, link token
//! and opening the round with the design. The summary is in `round_summary` (re-exported here).

pub use super::round_summary::{RoundView, student_input, view};

use crate::error::{ApiError, ApiResult};
use base64::Engine;
use chrono::{Duration, Utc};
use db::studio::rounds::Round;
use rand::RngCore;
use serde::Deserialize;
use uuid::Uuid;

/// "What helps me learn" codes.
pub const PREFERENCES: [&str; 8] = [
    "examples",
    "discussion",
    "group_work",
    "visuals",
    "practice_tasks",
    "short_explanations",
    "own_pace",
    "real_life",
];
/// Answers per round.
pub const MAX_ANSWERS: i64 = 200;

/// Round settings from the teacher.
#[derive(Deserialize, Default, Clone)]
pub struct RoundReq {
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default = "yes")]
    ask_preferences: bool,
    #[serde(default = "week")]
    closes_in_days: i64,
}

fn yes() -> bool {
    true
}

fn week() -> i64 {
    7
}

/// Validated round for a design.
pub fn build(
    design_id: Uuid,
    topic: &str,
    req: Option<&RoundReq>,
    token: String,
) -> ApiResult<Round> {
    let req = req.cloned().unwrap_or(RoundReq {
        ask_preferences: true,
        closes_in_days: 7,
        ..Default::default()
    });
    let question = req
        .question
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map_or_else(
            || {
                format!(
                    "Co chcielibyście wiedzieć lub zrobić na lekcji o temacie „{}”?",
                    topic.trim()
                )
            },
            str::to_string,
        );
    let options: Vec<String> = req
        .options
        .iter()
        .map(|o| o.trim().to_string())
        .filter(|o| !o.is_empty())
        .collect();
    let ok = question.chars().count() <= 300
        && options.len() <= 8
        && options.iter().all(|o| o.chars().count() <= 120)
        && (1..=14).contains(&req.closes_in_days);
    if !ok {
        return Err(ApiError::bad("invalid_round"));
    }
    Ok(Round {
        design_id,
        school_id: Uuid::nil(),
        token,
        question,
        options,
        ask_preferences: req.ask_preferences,
        closes_at: Utc::now() + Duration::days(req.closes_in_days),
        closed_at: None,
    })
}

/// Random link token (128 bits, URL-safe).
pub fn token() -> String {
    let mut b = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

/// Open the round of a new design (status `collecting`, no AI job yet).
pub async fn open(
    tx: &mut db::Tx,
    school_id: Uuid,
    design_id: Uuid,
    topic: &str,
    req: Option<&RoundReq>,
) -> ApiResult<()> {
    let round = build(design_id, topic, req, token())?;
    db::studio::rounds::create(tx, school_id, &round).await?;
    db::studio::designs::set_status(tx, design_id, "collecting").await?;
    db::audit::record(
        tx,
        Some(school_id),
        None,
        "student_round_opened",
        serde_json::json!({ "design_id": design_id }),
    )
    .await?;
    Ok(())
}
