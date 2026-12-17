//! Studio job queue (Postgres, `FOR UPDATE SKIP LOCKED`), separate from year-plan generation.

use crate::DbError;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A studio job.
#[derive(Debug, Clone, Serialize)]
pub struct StudioJob {
    /// Id.
    pub id: Uuid,
    /// School.
    #[serde(skip)]
    pub school_id: Uuid,
    /// Design.
    #[serde(skip)]
    pub design_id: Uuid,
    /// proposal | material
    pub stage: String,
    /// Material kind for material jobs.
    pub kind: Option<String>,
    /// Extra instruction (tweak, variants, force).
    #[serde(skip)]
    pub instruction: Option<serde_json::Value>,
    /// queued | running | done | failed | paste (Phase 22: waits for the teacher's chat answer)
    pub status: String,
    /// Error code when failed.
    pub error: Option<String>,
    /// Attempts so far.
    #[serde(skip)]
    pub attempts: i32,
    /// Phase 22: the answer the teacher pasted from their chat, for this run.
    #[serde(skip)]
    pub pasted: Option<String>,
    /// Phase 22: why the last pasted answer was not taken (the check's own words).
    pub chat_error: Option<String>,
}

const COLS: &str = "id, school_id, design_id, stage, kind, instruction, status, error, attempts, pasted, chat_error";

fn map(r: &PgRow) -> StudioJob {
    let instruction: Option<Json<serde_json::Value>> = r.get("instruction");
    StudioJob {
        id: r.get("id"),
        school_id: r.get("school_id"),
        design_id: r.get("design_id"),
        stage: r.get("stage"),
        kind: r.get("kind"),
        instruction: instruction.map(|j| j.0),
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
    design_id: Uuid,
    stage: &str,
    kind: Option<&str>,
    instruction: Option<&serde_json::Value>,
) -> Result<(), DbError> {
    sqlx::query("INSERT INTO studio_jobs (id, school_id, design_id, stage, kind, instruction, status) VALUES ($1,$2,$3,$4,$5,$6,'queued')")
        .bind(Uuid::new_v4())
        .bind(school_id)
        .bind(design_id)
        .bind(stage)
        .bind(kind)
        .bind(instruction.map(Json))
        .execute(conn)
        .await?;
    Ok(())
}

/// Jobs of a design in creation order.
pub async fn list(conn: &mut PgConnection, design_id: Uuid) -> Result<Vec<StudioJob>, DbError> {
    let rows = sqlx::query(&format!(
        "SELECT {COLS} FROM studio_jobs WHERE design_id = $1 ORDER BY created_at"
    ))
    .bind(design_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(map).collect())
}

/// Remove finished jobs of a stage (before a new round); Phase 22: also those waiting for a
/// chat answer, which the new round replaces.
pub async fn clear_stage(
    conn: &mut PgConnection,
    design_id: Uuid,
    stage: &str,
) -> Result<(), DbError> {
    sqlx::query("DELETE FROM studio_jobs WHERE design_id = $1 AND stage = $2 AND status IN ('done', 'failed', 'paste')")
        .bind(design_id)
        .bind(stage)
        .execute(conn)
        .await?;
    Ok(())
}

/// Remove finished jobs of one material kind (before regenerating it); Phase 22: also one
/// waiting for a chat answer.
pub async fn clear_kind(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
) -> Result<(), DbError> {
    sqlx::query("DELETE FROM studio_jobs WHERE design_id = $1 AND kind = $2 AND status IN ('done', 'failed', 'paste')")
        .bind(design_id)
        .bind(kind)
        .execute(conn)
        .await?;
    Ok(())
}

/// True when a job of the design is queued or running.
pub async fn busy(conn: &mut PgConnection, design_id: Uuid) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM studio_jobs WHERE design_id = $1 AND status IN ('queued', 'running'))")
        .bind(design_id)
        .fetch_one(conn)
        .await?)
}

/// Claim the oldest queued job (system transaction).
pub async fn claim(conn: &mut PgConnection) -> Result<Option<StudioJob>, DbError> {
    let row = sqlx::query(&format!(
        "UPDATE studio_jobs SET status = 'running', attempts = attempts + 1, paused = NULL, updated_at = now() \
         WHERE id = (SELECT id FROM studio_jobs WHERE status = 'queued' \
         AND (not_before IS NULL OR not_before <= now()) ORDER BY created_at \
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
        "UPDATE studio_jobs SET status = CASE WHEN $2::text IS NULL THEN 'done' ELSE 'failed' END, \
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
    sqlx::query("UPDATE studio_jobs SET status = 'queued', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// After a restart: jobs left running go back to the queue.
pub async fn recover(conn: &mut PgConnection) -> Result<u64, DbError> {
    Ok(
        sqlx::query("UPDATE studio_jobs SET status = 'queued' WHERE status = 'running'")
            .execute(conn)
            .await?
            .rows_affected(),
    )
}

/// True when no material job of the design is left unfinished or failed.
pub async fn materials_done(conn: &mut PgConnection, design_id: Uuid) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM studio_jobs WHERE design_id = $1 AND stage = 'material' AND status <> 'done')")
        .bind(design_id)
        .fetch_one(conn)
        .await?)
}

/// Phase 27 (the pilot teacher's test 4: after a failure every retry made more errors): the failed jobs of a
/// design go back to the queue with their own instructions; what succeeded stays.
pub async fn requeue_failed(conn: &mut PgConnection, design_id: Uuid) -> Result<u64, DbError> {
    Ok(sqlx::query(
        "UPDATE studio_jobs SET status = 'queued', error = NULL, attempts = 0, not_before = NULL, \
         updated_at = now() WHERE design_id = $1 AND status = 'failed' AND stage IN ('material', 'item', 'review')",
    )
    .bind(design_id)
    .execute(conn)
    .await?
    .rows_affected())
}

/// Phase 27: take back what still waits in the queue (a running job finishes by itself).
pub async fn stop(conn: &mut PgConnection, design_id: Uuid) -> Result<u64, DbError> {
    Ok(
        sqlx::query("DELETE FROM studio_jobs WHERE design_id = $1 AND status = 'queued'")
            .bind(design_id)
            .execute(conn)
            .await?
            .rows_affected(),
    )
}

/// Phase 27 (the pilot teacher's test 4, "Asystent mocno zwolnił"): another lesson of the same teacher whose
/// tasks the assistant does first.
#[derive(Debug, Clone, Serialize)]
pub struct Ahead {
    /// Lesson.
    pub design_id: Uuid,
    /// Its topic.
    pub topic: String,
    /// Tasks before this design's next one.
    pub jobs: i64,
}

/// The teacher's other lessons ahead of this design in the queue (one worker, oldest first).
pub async fn ahead(conn: &mut PgConnection, design_id: Uuid) -> Result<Vec<Ahead>, DbError> {
    let rows = sqlx::query(
        "SELECT d.id, COALESCE(d.input->>'topic', '') AS topic, count(*) AS jobs \
         FROM studio_jobs j JOIN lesson_designs d ON d.id = j.design_id \
         WHERE j.design_id <> $1 AND j.status IN ('queued', 'running') \
         AND d.teacher_id = (SELECT teacher_id FROM lesson_designs WHERE id = $1) \
         AND j.created_at < (SELECT min(created_at) FROM studio_jobs WHERE design_id = $1 AND status = 'queued') \
         AND NOT EXISTS (SELECT 1 FROM studio_jobs WHERE design_id = $1 AND status = 'running') \
         GROUP BY d.id ORDER BY min(j.created_at)",
    )
    .bind(design_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| Ahead {
            design_id: r.get("id"),
            topic: r.get("topic"),
            jobs: r.get("jobs"),
        })
        .collect())
}
