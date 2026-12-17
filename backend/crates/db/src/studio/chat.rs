//! Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): studio jobs
//! that wait for the teacher's own ChatGPT or Claude chat. A job in chat mode stops with the task
//! the gateway would get (status `paste`); the teacher copies its prompt, pastes the chat's answer,
//! and the job runs again with it, through the same checks as a model's answer.

use crate::DbError;
use serde::Serialize;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A job waiting for the chat's answer.
#[derive(Debug, Clone, Serialize)]
pub struct Waiting {
    /// Job id.
    pub id: Uuid,
    /// proposal | material | item | review | questions
    pub stage: String,
    /// Material kind of a material or item job.
    pub kind: Option<String>,
    /// The gateway task path (`/v1/tasks/...`).
    #[serde(skip)]
    pub path: String,
    /// The task the gateway would get (scrubbed).
    #[serde(skip)]
    pub task: serde_json::Value,
    /// The job's instruction (variants, the questions asked in the chat).
    #[serde(skip)]
    pub instruction: serde_json::Value,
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
        "UPDATE studio_jobs SET status = 'paste', chat_path = $2, chat_task = $3, pasted = NULL, \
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
        "UPDATE studio_jobs SET status = 'paste', pasted = NULL, chat_error = $2, updated_at = now() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

/// The design's jobs waiting for the chat, oldest first.
pub async fn waiting(conn: &mut PgConnection, design_id: Uuid) -> Result<Vec<Waiting>, DbError> {
    let rows = sqlx::query(
        "SELECT id, stage, kind, chat_path, chat_task, instruction, chat_error FROM studio_jobs \
         WHERE design_id = $1 AND status = 'paste' ORDER BY created_at",
    )
    .bind(design_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let task: Option<Json<serde_json::Value>> = r.get("chat_task");
            let instruction: Option<Json<serde_json::Value>> = r.get("instruction");
            Waiting {
                id: r.get("id"),
                stage: r.get("stage"),
                kind: r.get("kind"),
                path: r.get::<Option<String>, _>("chat_path").unwrap_or_default(),
                task: task.map(|j| j.0).unwrap_or_default(),
                instruction: instruction.map(|j| j.0).unwrap_or_default(),
                chat_error: r.get("chat_error"),
            }
        })
        .collect())
}

/// The teacher's answer for a waiting job: it is queued to run with it. False when the job no
/// longer waits (a new round replaced it).
pub async fn answer(conn: &mut PgConnection, id: Uuid, text: &str) -> Result<bool, DbError> {
    Ok(sqlx::query(
        "UPDATE studio_jobs SET status = 'queued', pasted = $2, chat_error = NULL, not_before = NULL, \
         updated_at = now() WHERE id = $1 AND status = 'paste'",
    )
    .bind(id)
    .bind(text)
    .execute(conn)
    .await?
    .rows_affected()
        == 1)
}

/// The lesson goes to the chat (`on`) or back to the AI assistant. Going to the chat, jobs paused
/// for the provider's limit or credit (Phase 21) are released, so they move to the chat at once;
/// going back, the waiting jobs are queued for the assistant.
pub async fn set_mode(conn: &mut PgConnection, design_id: Uuid, on: bool) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET via_chat = $2, updated_at = now() WHERE id = $1")
        .bind(design_id)
        .bind(on)
        .execute(&mut *conn)
        .await?;
    if on {
        sqlx::query(
            "UPDATE studio_jobs SET not_before = NULL, paused = NULL, updated_at = now() \
             WHERE design_id = $1 AND status = 'queued'",
        )
        .bind(design_id)
        .execute(&mut *conn)
        .await?;
    } else {
        sqlx::query(
            "UPDATE studio_jobs SET status = 'queued', pasted = NULL, chat_error = NULL, \
             updated_at = now() WHERE design_id = $1 AND status = 'paste'",
        )
        .bind(design_id)
        .execute(conn)
        .await?;
    }
    Ok(())
}
