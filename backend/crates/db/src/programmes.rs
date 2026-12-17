//! Programmes: one per class; holds the teacher prompt, status and the year outline.

use crate::DbError;
use chrono::{DateTime, Utc};
use domain::generation::Outline;
use domain::plan::LostSlot;
use domain::plan::semester::PlanBrief;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Stored programme.
#[derive(Debug, Clone, Serialize)]
pub struct Programme {
    /// Id.
    pub id: Uuid,
    /// School.
    #[serde(skip)]
    pub school_id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// Teacher prompt.
    pub prompt: String,
    /// draft | outline_ready | approved | lessons_ready
    pub status: String,
    /// Year outline.
    pub outline: Option<Outline>,
    /// Created.
    pub created_at: DateTime<Utc>,
    /// Updated.
    pub updated_at: DateTime<Utc>,
    /// Reserve target: lessons kept free when the outline is made (Phase 10).
    pub reserve: i32,
    /// Slots where the planned lesson did not take place.
    pub lost_slots: Vec<LostSlot>,
    /// Phase 21: `year` | `I` | `II` - the window of the class calendar the plan uses.
    pub semester: String,
    /// Phase 21: the teacher's scope and assumptions ("Utwórz nowy rozkład").
    pub brief: PlanBrief,
    /// Phase 22: the semester's hours for a class without lessons in its calendar (none when the
    /// calendar gives them).
    pub hours: Option<i32>,
    /// Phase 22 (B5): the teacher prepares this plan in their own ChatGPT or Claude chat.
    pub via_chat: bool,
    /// Phase 25 B6: moved onto the new primary text, its lessons lost their requirements - the
    /// plan offers "Przypisz wymagania z nowej podstawy".
    pub requirements_dropped: bool,
}

const COLS: &str = "id, school_id, class_id, prompt, status, outline, created_at, updated_at, \
     reserve, lost_slots, semester, brief, hours, via_chat, requirements_dropped";

fn map(r: &PgRow) -> Result<Programme, DbError> {
    let outline: Option<Json<Outline>> = r
        .try_get("outline")
        .map_err(|e| DbError::Corrupt(e.to_string()))?;
    Ok(Programme {
        id: r.get("id"),
        school_id: r.get("school_id"),
        class_id: r.get("class_id"),
        prompt: r.get("prompt"),
        status: r.get("status"),
        outline: outline.map(|j| j.0),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
        reserve: r.get("reserve"),
        lost_slots: r
            .try_get::<Json<Vec<LostSlot>>, _>("lost_slots")
            .map_err(|e| DbError::Corrupt(e.to_string()))?
            .0,
        semester: r.get("semester"),
        // An unreadable brief only empties the form; the plan itself is unaffected.
        brief: serde_json::from_value(r.get("brief")).unwrap_or_default(),
        hours: r.get("hours"),
        via_chat: r.get("via_chat"),
        requirements_dropped: r.get("requirements_dropped"),
    })
}

/// Programme of a class.
pub async fn by_class(
    conn: &mut PgConnection,
    class_id: Uuid,
) -> Result<Option<Programme>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {COLS} FROM programmes WHERE class_id = $1"
    ))
    .bind(class_id)
    .fetch_optional(conn)
    .await?;
    row.as_ref().map(map).transpose()
}

/// Programme by id.
pub async fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<Programme>, DbError> {
    let row = sqlx::query(&format!("SELECT {COLS} FROM programmes WHERE id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?;
    row.as_ref().map(map).transpose()
}

/// What a programme is made from: the prompt, the reserve and (Phase 21) the semester and the
/// teacher's scope and assumptions.
pub struct Start<'a> {
    /// Teacher prompt (composed from the brief when there is one).
    pub prompt: &'a str,
    /// Lessons kept free at the end of the window.
    pub reserve: i32,
    /// `year` | `I` | `II`.
    pub semester: &'a str,
    /// Scope and assumptions.
    pub brief: &'a PlanBrief,
    /// Phase 22: the hours of a class without a timetable.
    pub hours: Option<i32>,
}

/// Create or reset the programme of a class (status draft, no outline, no lessons, no jobs).
pub async fn reset(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    s: &Start<'_>,
) -> Result<Uuid, DbError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO programmes (id, school_id, class_id, prompt, status, reserve, semester, brief, hours) \
         VALUES ($1, $2, $3, $4, 'draft', $5, $6, $7, $8) \
         ON CONFLICT (class_id) DO UPDATE SET prompt = EXCLUDED.prompt, status = 'draft', outline = NULL, \
         reserve = EXCLUDED.reserve, semester = EXCLUDED.semester, brief = EXCLUDED.brief, \
         hours = EXCLUDED.hours, lost_slots = '[]', updated_at = now() RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(class_id)
    .bind(s.prompt)
    .bind(s.reserve)
    .bind(s.semester)
    .bind(Json(s.brief))
    .bind(s.hours)
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM lessons WHERE programme_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM generation_jobs WHERE programme_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM unit_materials WHERE programme_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(id)
}

/// Store the outline and status.
pub async fn set_outline(
    conn: &mut PgConnection,
    id: Uuid,
    outline: &Outline,
    status: &str,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE programmes SET outline = $2, status = $3, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(Json(outline))
    .bind(status)
    .execute(conn)
    .await?;
    Ok(())
}

/// Change the status.
pub async fn set_status(conn: &mut PgConnection, id: Uuid, status: &str) -> Result<(), DbError> {
    sqlx::query("UPDATE programmes SET status = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(status)
        .execute(conn)
        .await?;
    Ok(())
}

/// Change the reserve target (outline not approved yet).
pub async fn set_reserve(conn: &mut PgConnection, id: Uuid, reserve: i32) -> Result<(), DbError> {
    sqlx::query("UPDATE programmes SET reserve = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(reserve)
        .execute(conn)
        .await?;
    Ok(())
}

/// Replace the lost slots.
pub async fn set_lost_slots(
    conn: &mut PgConnection,
    id: Uuid,
    lost: &[LostSlot],
) -> Result<(), DbError> {
    sqlx::query("UPDATE programmes SET lost_slots = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(Json(lost))
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 22: the hours of a plan without a timetable (a class whose timetable was removed keeps
/// its plan's lessons as its hours).
pub async fn set_hours(
    conn: &mut PgConnection,
    id: Uuid,
    hours: Option<i32>,
) -> Result<(), DbError> {
    sqlx::query("UPDATE programmes SET hours = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(hours)
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 25 B6: clear the offer "Przypisz wymagania z nowej podstawy" (queued, or "Nie teraz").
pub async fn clear_requirements_dropped(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    set_requirements_dropped(conn, id, false).await
}

/// Phase 25 B6: show or hide the offer "Przypisz wymagania z nowej podstawy" (a failed job of
/// the map shows it again).
pub async fn set_requirements_dropped(
    conn: &mut PgConnection,
    id: Uuid,
    on: bool,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE programmes SET requirements_dropped = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(on)
    .execute(conn)
    .await?;
    Ok(())
}
