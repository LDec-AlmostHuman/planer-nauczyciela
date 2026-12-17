//! Phase 22 (B5, the pilot teacher's prototype: the rozkład prepared in the teacher's own ChatGPT or Claude
//! chat): year-plan jobs that wait for the chat, as the studio's do (`studio::chat`). A job in chat
//! mode stops with the task the gateway would get (status `paste`); the teacher copies its prompt,
//! pastes the chat's answer, and the job runs again with it, through the same checks as a model's.

use crate::DbError;
use serde::Serialize;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A plan job waiting for the chat's answer.
#[derive(Debug, Clone, Serialize)]
pub struct Waiting {
    /// Job id.
    pub id: Uuid,
    /// outline | lessons | fill
    pub stage: String,
    /// Dział of a lessons or fill job.
    pub unit_index: Option<i32>,
    /// The gateway task path (`/v1/tasks/...`).
    #[serde(skip)]
    pub path: String,
    /// The task the gateway would get (scrubbed).
    #[serde(skip)]
    pub task: serde_json::Value,
    /// Why the last pasted answer was not taken.
    pub chat_error: Option<String>,
}

/// Stop the job until the teacher pastes the chat's answer to this task.
pub async fn park(
    conn: &mut PgConnection,
    id: Uuid,
    path: &str,
    task: &serde_json::Value,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE generation_jobs SET status = 'paste', chat_path = $2, chat_task = $3, pasted = NULL, \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(path)
    .bind(Json(task))
    .execute(conn)
    .await?;
    Ok(())
}

/// The pasted answer was not taken: the job waits again, with the reason for the teacher.
pub async fn refuse(conn: &mut PgConnection, id: Uuid, reason: &str) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE generation_jobs SET status = 'paste', pasted = NULL, chat_error = $2, \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

/// The plan's jobs waiting for the chat, in queue order (the outline, then the działy).
pub async fn waiting(conn: &mut PgConnection, programme_id: Uuid) -> Result<Vec<Waiting>, DbError> {
    let rows = sqlx::query(
        "SELECT id, stage, unit_index, chat_path, chat_task, chat_error FROM generation_jobs \
         WHERE programme_id = $1 AND status = 'paste' ORDER BY created_at, unit_index NULLS FIRST",
    )
    .bind(programme_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let task: Option<Json<serde_json::Value>> = r.get("chat_task");
            Waiting {
                id: r.get("id"),
                stage: r.get("stage"),
                unit_index: r.get("unit_index"),
                path: r.get::<Option<String>, _>("chat_path").unwrap_or_default(),
                task: task.map(|j| j.0).unwrap_or_default(),
                chat_error: r.get("chat_error"),
            }
        })
        .collect())
}

/// The teacher's answer for a waiting job: it is queued to run with it. False when the job no
/// longer waits (the plan was made again).
pub async fn answer(conn: &mut PgConnection, id: Uuid, text: &str) -> Result<bool, DbError> {
    Ok(sqlx::query(
        "UPDATE generation_jobs SET status = 'queued', pasted = $2, chat_error = NULL, \
         not_before = NULL, updated_at = now() WHERE id = $1 AND status = 'paste'",
    )
    .bind(id)
    .bind(text)
    .execute(conn)
    .await?
    .rows_affected()
        == 1)
}

/// The plan goes to the chat (`on`) or back to the AI assistant. Going to the chat, jobs paused
/// for the provider's limit or credit (Phase 21) are released, so they move to the chat at once;
/// going back, the waiting jobs are queued for the assistant.
pub async fn set_mode(
    conn: &mut PgConnection,
    programme_id: Uuid,
    on: bool,
) -> Result<(), DbError> {
    sqlx::query("UPDATE programmes SET via_chat = $2, updated_at = now() WHERE id = $1")
        .bind(programme_id)
        .bind(on)
        .execute(&mut *conn)
        .await?;
    if on {
        sqlx::query(
            "UPDATE generation_jobs SET not_before = NULL, paused = NULL, updated_at = now() \
             WHERE programme_id = $1 AND status = 'queued'",
        )
        .bind(programme_id)
        .execute(&mut *conn)
        .await?;
    } else {
        sqlx::query(
            "UPDATE generation_jobs SET status = 'queued', pasted = NULL, chat_error = NULL, \
             updated_at = now() WHERE programme_id = $1 AND status = 'paste'",
        )
        .bind(programme_id)
        .execute(conn)
        .await?;
    }
    Ok(())
}
