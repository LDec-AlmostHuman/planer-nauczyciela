//! Phase 21 (2026-12-10): which AI assistant a school or a teacher uses, and jobs that wait for
//! the provider's limit or credit (`not_before`, `paused`) instead of failing.

use crate::DbError;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// One assistant setting (a school default, or a teacher's own).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiSetting {
    /// `local` | `anthropic` | `openai`.
    pub provider: String,
    /// Model id; empty means the provider's default.
    pub model: String,
    /// The key, encrypted by the portal (`None` for `local`).
    pub api_key_enc: Option<Vec<u8>>,
    /// Last characters of the key, for display.
    pub key_hint: String,
    /// `true` when this is the teacher's own row, `false` for the school default.
    pub own: bool,
}

fn map(r: &sqlx::postgres::PgRow) -> AiSetting {
    let user: Option<Uuid> = r.get("user_id");
    AiSetting {
        provider: r.get("provider"),
        model: r.get("model"),
        api_key_enc: r.get("api_key_enc"),
        key_hint: r.get("key_hint"),
        own: user.is_some(),
    }
}

const COLS: &str = "user_id, provider, model, api_key_enc, key_hint";

/// The setting that applies to a teacher: their own row, else the school's, else `None`
/// (the gateway's own provider - Bielik in the kit).
pub async fn effective(
    conn: &mut PgConnection,
    school_id: Uuid,
    user_id: Option<Uuid>,
) -> Result<Option<AiSetting>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {COLS} FROM ai_settings WHERE school_id = $1 AND (user_id IS NULL OR user_id = $2) \
         ORDER BY user_id NULLS LAST LIMIT 1"
    ))
    .bind(school_id)
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(map))
}

/// The school's default row, or a teacher's own row (`user_id`), without falling back.
pub async fn get(
    conn: &mut PgConnection,
    school_id: Uuid,
    user_id: Option<Uuid>,
) -> Result<Option<AiSetting>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {COLS} FROM ai_settings WHERE school_id = $1 AND user_id IS NOT DISTINCT FROM $2"
    ))
    .bind(school_id)
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(map))
}

/// What to store. `key: None` keeps the stored key (changing only the model).
pub struct NewSetting<'a> {
    /// `local` | `anthropic` | `openai`.
    pub provider: &'a str,
    /// Model id (empty = provider default).
    pub model: &'a str,
    /// New encrypted key and its hint; `None` keeps the stored one.
    pub key: Option<(&'a [u8], &'a str)>,
}

/// Store the school default (`user_id = None`) or a teacher's own setting.
pub async fn set(
    conn: &mut PgConnection,
    school_id: Uuid,
    user_id: Option<Uuid>,
    s: &NewSetting<'_>,
) -> Result<(), DbError> {
    let updated = sqlx::query(
        "UPDATE ai_settings SET provider = $3, model = $4, \
         api_key_enc = CASE WHEN $3 IN ('local', 'chat') THEN NULL WHEN $5::bytea IS NULL THEN api_key_enc ELSE $5 END, \
         key_hint = CASE WHEN $3 IN ('local', 'chat') THEN '' WHEN $5::bytea IS NULL THEN key_hint ELSE $6 END, \
         updated_at = now() WHERE school_id = $1 AND user_id IS NOT DISTINCT FROM $2",
    )
    .bind(school_id)
    .bind(user_id)
    .bind(s.provider)
    .bind(s.model)
    .bind(s.key.map(|k| k.0))
    .bind(s.key.map(|k| k.1).unwrap_or_default())
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if updated == 0 {
        sqlx::query(
            "INSERT INTO ai_settings (id, school_id, user_id, provider, model, api_key_enc, key_hint) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(Uuid::new_v4())
        .bind(school_id)
        .bind(user_id)
        .bind(s.provider)
        .bind(s.model)
        .bind(s.key.map(|k| k.0))
        .bind(s.key.map(|k| k.1).unwrap_or_default())
        .execute(conn)
        .await?;
    }
    Ok(())
}

/// Remove a teacher's own setting (the school default applies again) or the school default.
pub async fn clear(
    conn: &mut PgConnection,
    school_id: Uuid,
    user_id: Option<Uuid>,
) -> Result<(), DbError> {
    sqlx::query("DELETE FROM ai_settings WHERE school_id = $1 AND user_id IS NOT DISTINCT FROM $2")
        .bind(school_id)
        .bind(user_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The job queues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Queue {
    /// Year-plan generation (`generation_jobs`).
    Plan,
    /// Lesson studio (`studio_jobs`).
    Studio,
    /// Phase 23 Stage 3: the pupils' versions of shared lessons and homework (`pupil_versions`).
    Version,
}

impl Queue {
    fn table(self) -> &'static str {
        match self {
            Queue::Plan => "generation_jobs",
            Queue::Studio => "studio_jobs",
            Queue::Version => "pupil_versions",
        }
    }
}

/// Put a claimed job back to wait until `until` because of the provider (`reason`: `rate_limit`
/// or `quota`). The claim's attempt is not counted - waiting for a limit is not a failure.
pub async fn pause(
    conn: &mut PgConnection,
    queue: Queue,
    id: Uuid,
    until: DateTime<Utc>,
    reason: &str,
) -> Result<(), DbError> {
    sqlx::query(&format!(
        "UPDATE {} SET status = 'queued', not_before = $2, paused = $3, \
         attempts = GREATEST(attempts - 1, 0), updated_at = now() WHERE id = $1",
        queue.table()
    ))
    .bind(id)
    .bind(until)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

/// A job waiting for the provider, as the teacher sees it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Paused {
    /// `rate_limit` | `quota`.
    pub reason: String,
    /// When it is tried again.
    pub resume_at: DateTime<Utc>,
    /// Number of waiting jobs.
    pub jobs: i64,
}

/// The teacher's jobs waiting for the provider (every queue), grouped by reason.
pub async fn paused_for(
    conn: &mut PgConnection,
    school_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<Paused>, DbError> {
    let rows = sqlx::query(
        "SELECT paused, MIN(not_before) AS resume_at, COUNT(*) AS jobs FROM ( \
           SELECT j.paused, j.not_before FROM studio_jobs j JOIN lesson_designs d ON d.id = j.design_id \
             WHERE j.school_id = $1 AND d.teacher_id = $2 AND j.status = 'queued' AND j.paused IS NOT NULL \
           UNION ALL \
           SELECT j.paused, j.not_before FROM pupil_versions j LEFT JOIN lesson_designs d ON d.id = j.design_id \
             LEFT JOIN homework h ON h.id = j.homework_id \
             WHERE j.school_id = $1 AND $2 IN (d.teacher_id, h.created_by) AND j.status = 'queued' AND j.paused IS NOT NULL \
           UNION ALL \
           SELECT j.paused, j.not_before FROM generation_jobs j JOIN programmes p ON p.id = j.programme_id \
             JOIN classes c ON c.id = p.class_id \
             WHERE j.school_id = $1 AND c.teacher_id = $2 AND j.status = 'queued' AND j.paused IS NOT NULL \
         ) w GROUP BY paused ORDER BY paused",
    )
    .bind(school_id)
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| Paused {
            reason: r.get("paused"),
            resume_at: r.get("resume_at"),
            jobs: r.get("jobs"),
        })
        .collect())
}

/// "Odśwież": the teacher's waiting jobs are tried at once. Returns how many.
pub async fn resume_now(
    conn: &mut PgConnection,
    school_id: Uuid,
    user_id: Uuid,
) -> Result<u64, DbError> {
    let a = sqlx::query(
        "UPDATE studio_jobs j SET not_before = NULL FROM lesson_designs d \
         WHERE d.id = j.design_id AND j.school_id = $1 AND d.teacher_id = $2 \
         AND j.status = 'queued' AND j.paused IS NOT NULL",
    )
    .bind(school_id)
    .bind(user_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    let b = sqlx::query(
        "UPDATE generation_jobs j SET not_before = NULL FROM programmes p, classes c \
         WHERE p.id = j.programme_id AND c.id = p.class_id AND j.school_id = $1 AND c.teacher_id = $2 \
         AND j.status = 'queued' AND j.paused IS NOT NULL",
    )
    .bind(school_id)
    .bind(user_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    let c = sqlx::query(
        "UPDATE pupil_versions j SET not_before = NULL WHERE j.school_id = $1 \
         AND (j.design_id IN (SELECT id FROM lesson_designs WHERE teacher_id = $2) \
           OR j.homework_id IN (SELECT id FROM homework WHERE created_by = $2)) \
         AND j.status = 'queued' AND j.paused IS NOT NULL",
    )
    .bind(school_id)
    .bind(user_id)
    .execute(conn)
    .await?
    .rows_affected();
    Ok(a + b + c)
}
