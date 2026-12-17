//! Anonymous answers of a student round (Phase 11, COMPLIANCE-REVIEW: CR-04): storing, listing,
//! teacher moderation and the clean-up of raw answers 30 days after the round closed.

use super::rounds::Round;
use crate::DbError;
use serde::Serialize;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Days raw answers are kept after the round closed.
pub const KEEP_DAYS: i32 = 30;

/// One answer.
#[derive(Debug, Clone, Serialize)]
pub struct Response {
    /// Id.
    pub id: Uuid,
    /// Question or example (PII-scrubbed).
    pub question: Option<String>,
    /// Chosen option indexes.
    pub choices: Vec<u32>,
    /// Preference codes.
    pub preferences: Vec<String>,
    /// Hidden by the teacher.
    pub hidden: bool,
}

/// Store an answer.
pub async fn add(
    conn: &mut PgConnection,
    r: &Round,
    question: Option<&str>,
    choices: &[u32],
    preferences: &[String],
) -> Result<(), DbError> {
    sqlx::query("INSERT INTO student_responses (id, design_id, school_id, question, choices, preferences) VALUES ($1,$2,$3,$4,$5,$6)")
        .bind(Uuid::new_v4())
        .bind(r.design_id)
        .bind(r.school_id)
        .bind(question)
        .bind(Json(choices))
        .bind(Json(preferences))
        .execute(conn)
        .await?;
    Ok(())
}

/// Answers of a round, oldest first.
pub async fn responses(conn: &mut PgConnection, design_id: Uuid) -> Result<Vec<Response>, DbError> {
    let rows = sqlx::query("SELECT id, question, choices, preferences, hidden FROM student_responses WHERE design_id = $1 ORDER BY created_at").bind(design_id).fetch_all(conn).await?;
    Ok(rows
        .iter()
        .map(|r| Response {
            id: r.get("id"),
            question: r.get("question"),
            choices: r.get::<Json<Vec<u32>>, _>("choices").0,
            preferences: r.get::<Json<Vec<String>>, _>("preferences").0,
            hidden: r.get("hidden"),
        })
        .collect())
}

/// Number of answers of a round.
pub async fn count(conn: &mut PgConnection, design_id: Uuid) -> Result<i64, DbError> {
    Ok(
        sqlx::query_scalar("SELECT count(*) FROM student_responses WHERE design_id = $1")
            .bind(design_id)
            .fetch_one(conn)
            .await?,
    )
}

/// Hide or show an answer (moderation).
pub async fn set_hidden(
    conn: &mut PgConnection,
    design_id: Uuid,
    id: Uuid,
    hidden: bool,
) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE student_responses SET hidden = $3 WHERE design_id = $1 AND id = $2")
            .bind(design_id)
            .bind(id)
            .bind(hidden)
            .execute(conn)
            .await?;
    Ok(res.rows_affected() == 1)
}

/// Delete raw answers of rounds closed more than [`KEEP_DAYS`] days ago (system transaction).
pub async fn cleanup(conn: &mut PgConnection) -> Result<u64, DbError> {
    Ok(sqlx::query(
        "DELETE FROM student_responses r USING student_rounds s WHERE r.design_id = s.design_id \
         AND COALESCE(s.closed_at, s.closes_at) < now() - make_interval(days => $1)",
    )
    .bind(KEEP_DAYS)
    .execute(conn)
    .await?
    .rows_affected())
}
