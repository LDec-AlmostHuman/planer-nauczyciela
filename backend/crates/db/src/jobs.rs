//! Generation job queue (Postgres, `FOR UPDATE SKIP LOCKED`).

use crate::DbError;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A job.
#[derive(Debug, Clone, Serialize)]
pub struct Job {
    /// Id.
    pub id: Uuid,
    /// School.
    #[serde(skip)]
    pub school_id: Uuid,
    /// Programme.
    #[serde(skip)]
    pub programme_id: Uuid,
    /// outline | lessons
    pub stage: String,
    /// Unit for lessons jobs.
    pub unit_index: Option<i32>,
    /// queued | running | done | failed | paste (Phase 22: waits for the teacher's own chat)
    pub status: String,
    /// Error code when failed.
    pub error: Option<String>,
    /// Attempts so far.
    #[serde(skip)]
    pub attempts: i32,
    /// Phase 22 (B5): the answer the teacher pasted from their chat, for this run.
    #[serde(skip)]
    pub pasted: Option<String>,
    /// Phase 22 (B5): why the last pasted answer was not taken (the check's own words).
    pub chat_error: Option<String>,
}

const COLS: &str =
    "id, school_id, programme_id, stage, unit_index, status, error, attempts, pasted, chat_error";

fn map(r: &PgRow) -> Job {
    Job {
        id: r.get("id"),
        school_id: r.get("school_id"),
        programme_id: r.get("programme_id"),
        stage: r.get("stage"),
        unit_index: r.get("unit_index"),
        status: r.get("status"),
        error: r.get("error"),
        attempts: r.get("attempts"),
        pasted: r.get("pasted"),
        chat_error: r.get("chat_error"),
    }
}

/// Queue a job.
pub async fn enqueue(
    conn: &mut PgConnection,
    school_id: Uuid,
    programme_id: Uuid,
    stage: &str,
    unit: Option<i32>,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO generation_jobs (id, school_id, programme_id, stage, unit_index, status) VALUES ($1, $2, $3, $4, $5, 'queued')",
    )
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(programme_id)
    .bind(stage)
    .bind(unit)
    .execute(conn)
    .await?;
    Ok(())
}

/// Jobs of a programme in creation order.
pub async fn list(conn: &mut PgConnection, programme_id: Uuid) -> Result<Vec<Job>, DbError> {
    let rows = sqlx::query(&format!(
        "SELECT {COLS} FROM generation_jobs WHERE programme_id = $1 ORDER BY created_at, unit_index NULLS FIRST"
    ))
    .bind(programme_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(map).collect())
}

/// Remove all jobs of a programme.
pub async fn clear(conn: &mut PgConnection, programme_id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM generation_jobs WHERE programme_id = $1")
        .bind(programme_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// True when a job is queued or running.
pub async fn busy(conn: &mut PgConnection, programme_id: Uuid) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM generation_jobs WHERE programme_id = $1 AND status IN ('queued', 'running'))",
    )
    .bind(programme_id)
    .fetch_one(conn)
    .await?)
}

/// Claim the oldest queued job (system transaction).
pub async fn claim(conn: &mut PgConnection) -> Result<Option<Job>, DbError> {
    let row = sqlx::query(&format!(
        "UPDATE generation_jobs SET status = 'running', attempts = attempts + 1, paused = NULL, updated_at = now() \
         WHERE id = (SELECT id FROM generation_jobs WHERE status = 'queued' \
         AND (not_before IS NULL OR not_before <= now()) ORDER BY created_at, unit_index \
         FOR UPDATE SKIP LOCKED LIMIT 1) RETURNING {COLS}"
    ))
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(map))
}

/// Finish a job: `error = None` means done.
pub async fn finish(
    conn: &mut PgConnection,
    id: Uuid,
    error: Option<&str>,
    tokens: (u64, u64),
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE generation_jobs SET status = CASE WHEN $2::text IS NULL THEN 'done' ELSE 'failed' END, \
         error = $2, pasted = NULL, chat_error = NULL, tokens_in = tokens_in + $3, tokens_out = tokens_out + $4, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(error)
    .bind(i64::try_from(tokens.0).unwrap_or(i64::MAX))
    .bind(i64::try_from(tokens.1).unwrap_or(i64::MAX))
    .execute(conn)
    .await?;
    Ok(())
}

/// Put a job back in the queue (transient failure).
pub async fn requeue(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE generation_jobs SET status = 'queued', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// After a restart: jobs left running go back to the queue.
pub async fn recover(conn: &mut PgConnection) -> Result<u64, DbError> {
    Ok(
        sqlx::query("UPDATE generation_jobs SET status = 'queued' WHERE status = 'running'")
            .execute(conn)
            .await?
            .rows_affected(),
    )
}

/// True when every job of a stage is done.
pub async fn stage_done(
    conn: &mut PgConnection,
    programme_id: Uuid,
    stage: &str,
) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT NOT EXISTS (SELECT 1 FROM generation_jobs WHERE programme_id = $1 AND stage = $2 AND status <> 'done')",
    )
    .bind(programme_id)
    .bind(stage)
    .fetch_one(conn)
    .await?)
}
