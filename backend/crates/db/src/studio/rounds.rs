//! Student rounds (Phase 11, COMPLIANCE-REVIEW: CR-04): one anonymous question per design. The
//! answers, moderation and the 30-day clean-up are in `answers` (re-exported here).

pub use super::answers::*;

use crate::DbError;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A round.
#[derive(Debug, Clone, Serialize)]
pub struct Round {
    /// Design.
    pub design_id: Uuid,
    /// School.
    #[serde(skip)]
    pub school_id: Uuid,
    /// Link token.
    pub token: String,
    /// Question to the students.
    pub question: String,
    /// Agreed options.
    pub options: Vec<String>,
    /// Ask what helps them learn.
    pub ask_preferences: bool,
    /// Closing time.
    pub closes_at: DateTime<Utc>,
    /// Closed early by the teacher.
    pub closed_at: Option<DateTime<Utc>>,
}

impl Round {
    /// True when no more answers are taken.
    pub fn closed(&self, now: DateTime<Utc>) -> bool {
        self.closed_at.is_some() || now >= self.closes_at
    }
}

const COLS: &str =
    "design_id, school_id, token, question, options, ask_preferences, closes_at, closed_at";

fn map(r: &PgRow) -> Round {
    Round {
        design_id: r.get("design_id"),
        school_id: r.get("school_id"),
        token: r.get("token"),
        question: r.get("question"),
        options: r.get::<Json<Vec<String>>, _>("options").0,
        ask_preferences: r.get("ask_preferences"),
        closes_at: r.get("closes_at"),
        closed_at: r.get("closed_at"),
    }
}

/// Open a round for a design.
pub async fn create(conn: &mut PgConnection, school_id: Uuid, r: &Round) -> Result<(), DbError> {
    sqlx::query("INSERT INTO student_rounds (design_id, school_id, token, question, options, ask_preferences, closes_at) VALUES ($1,$2,$3,$4,$5,$6,$7)")
        .bind(r.design_id)
        .bind(school_id)
        .bind(&r.token)
        .bind(&r.question)
        .bind(Json(&r.options))
        .bind(r.ask_preferences)
        .bind(r.closes_at)
        .execute(conn)
        .await?;
    Ok(())
}

/// Round of a design (tenant transaction).
pub async fn get(conn: &mut PgConnection, design_id: Uuid) -> Result<Option<Round>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {COLS} FROM student_rounds WHERE design_id = $1"
    ))
    .bind(design_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(map))
}

/// Round by its public token (system transaction - the student has no tenant).
pub async fn by_token(conn: &mut PgConnection, token: &str) -> Result<Option<Round>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {COLS} FROM student_rounds WHERE token = $1"
    ))
    .bind(token)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(map))
}

/// Change the round settings.
pub async fn update(conn: &mut PgConnection, r: &Round) -> Result<(), DbError> {
    sqlx::query("UPDATE student_rounds SET question = $2, options = $3, ask_preferences = $4, closes_at = $5 WHERE design_id = $1")
        .bind(r.design_id)
        .bind(&r.question)
        .bind(Json(&r.options))
        .bind(r.ask_preferences)
        .bind(r.closes_at)
        .execute(conn)
        .await?;
    Ok(())
}

/// Close the round now (no-op when already closed).
pub async fn close(conn: &mut PgConnection, design_id: Uuid) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE student_rounds SET closed_at = now() WHERE design_id = $1 AND closed_at IS NULL",
    )
    .bind(design_id)
    .execute(conn)
    .await?;
    Ok(())
}
