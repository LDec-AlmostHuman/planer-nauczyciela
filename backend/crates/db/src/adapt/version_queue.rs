//! Step A3: the queue that makes the pupils' versions (`pupil_versions` is also its own queue),
//! like the studio's. The worker takes one material of one version at a time.

use super::versions::{COLS, Version, map};
use crate::DbError;
use serde_json::Value;
use sqlx::PgConnection;
use sqlx::types::Json;
use uuid::Uuid;

/// Claim the oldest queued version (system transaction).
pub async fn claim(conn: &mut PgConnection) -> Result<Option<Version>, DbError> {
    let row = sqlx::query(&format!(
        "UPDATE pupil_versions SET status = 'running', attempts = attempts + 1, paused = NULL, updated_at = now() \
         WHERE id = (SELECT id FROM pupil_versions WHERE status = 'queued' \
         AND (not_before IS NULL OR not_before <= now()) ORDER BY created_at \
         FOR UPDATE SKIP LOCKED LIMIT 1) RETURNING {COLS}"
    ))
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(map))
}

/// Keep the materials made so far: `done` when none is left, else back in the queue for the next.
pub async fn made(
    conn: &mut PgConnection,
    id: Uuid,
    materials: &Value,
    done: bool,
    tokens: (u64, u64),
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE pupil_versions SET materials = $2, status = CASE WHEN $3 THEN 'done' ELSE 'queued' END, \
         attempts = 0, error = NULL, chat_error = NULL, tokens_in = tokens_in + $4, \
         tokens_out = tokens_out + $5, updated_at = now() WHERE id = $1 AND status IN ('running', 'paste')",
    )
    .bind(id)
    .bind(Json(materials))
    .bind(done)
    .bind(i64::try_from(tokens.0).unwrap_or(i64::MAX))
    .bind(i64::try_from(tokens.1).unwrap_or(i64::MAX))
    .execute(conn)
    .await?;
    Ok(())
}

/// The version cannot be made; the materials it has stay for another try.
pub async fn fail(conn: &mut PgConnection, id: Uuid, error: &str) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE pupil_versions SET status = 'failed', error = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(error)
    .execute(conn)
    .await?;
    Ok(())
}

/// Back in the queue (the model is not available yet).
pub async fn requeue(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE pupil_versions SET status = 'queued', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The version waits for the teacher's own chat.
pub async fn park(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE pupil_versions SET status = 'paste', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The chat's answer for a version was taken in part or not at all: what it has so far, and why
/// the rest was refused. It goes on waiting.
pub async fn refuse(
    conn: &mut PgConnection,
    id: Uuid,
    materials: &Value,
    reason: Option<&str>,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE pupil_versions SET materials = $2, chat_error = $3, updated_at = now() \
         WHERE id = $1 AND status = 'paste'",
    )
    .bind(id)
    .bind(Json(materials))
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

/// After a restart: versions left running go back to the queue.
pub async fn recover(conn: &mut PgConnection) -> Result<u64, DbError> {
    Ok(
        sqlx::query("UPDATE pupil_versions SET status = 'queued' WHERE status = 'running'")
            .execute(conn)
            .await?
            .rows_affected(),
    )
}
