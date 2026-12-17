//! Demo only (Phase 11, COMPLIANCE-REVIEW: CR-04): a design that is still collecting anonymous
//! student answers - fictional answers, no names - so the round view has something to show.

use anyhow::{Result, ensure};
use chrono::{Duration, Utc};
use db::studio::rounds::Round;
use serde::Deserialize;
use sqlx::PgConnection;
use uuid::Uuid;

/// Round of a demo design.
#[derive(Deserialize)]
pub struct DemoRound {
    question: String,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    ask_preferences: bool,
    #[serde(default)]
    answers: Vec<DemoAnswer>,
}

/// One fictional answer.
#[derive(Deserialize)]
struct DemoAnswer {
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    choices: Vec<u32>,
    #[serde(default)]
    preferences: Vec<String>,
}

/// Open the round (7 days) with its answers; the design stays `collecting`.
pub async fn seed(
    tx: &mut PgConnection,
    school_id: Uuid,
    design_id: Uuid,
    r: &DemoRound,
) -> Result<()> {
    let round = Round {
        design_id,
        school_id,
        token: Uuid::new_v4().simple().to_string(),
        question: r.question.clone(),
        options: r.options.clone(),
        ask_preferences: r.ask_preferences,
        closes_at: Utc::now() + Duration::days(7),
        closed_at: None,
    };
    db::studio::rounds::create(tx, school_id, &round).await?;
    for a in &r.answers {
        ensure!(
            a.choices
                .iter()
                .all(|c| (*c as usize) < round.options.len()),
            "demo answer choice out of range"
        );
        db::studio::rounds::add(
            tx,
            &round,
            a.question.as_deref(),
            &a.choices,
            &a.preferences,
        )
        .await?;
    }
    db::studio::designs::set_status(tx, design_id, "collecting").await?;
    Ok(())
}
