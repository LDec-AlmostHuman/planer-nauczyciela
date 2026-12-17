//! Step A3: the pupils' own versions of a shared lesson - the study set they are made from and one
//! row per register number and lesson. The queue that makes them is in `version_queue.rs`.
//! Step A5: a version may also be of a homework (`Of`).

use super::profiles::Profile;
use crate::DbError;
use chrono::{DateTime, Utc};
use domain::adapt::profile::Choices;
use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// What a version is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Of {
    /// A shared lesson (its design).
    Lesson(Uuid),
    /// A homework.
    Homework(Uuid),
}

impl Of {
    fn column(self) -> &'static str {
        match self {
            Of::Lesson(_) => "design_id",
            Of::Homework(_) => "homework_id",
        }
    }

    fn id(self) -> Uuid {
        match self {
            Of::Lesson(id) | Of::Homework(id) => id,
        }
    }
}

/// A pupil's version of a lesson or of a homework.
#[derive(Debug, Clone)]
pub struct Version {
    /// Id (new with every new version; also the live progress's id).
    pub id: Uuid,
    /// School.
    pub school_id: Uuid,
    /// The pupil's seat.
    pub seat_id: Uuid,
    /// Lesson or homework.
    pub of: Of,
    /// queued | running | paste | done | failed
    pub status: String,
    /// The zalecenia it is made for.
    pub needs: Vec<String>,
    /// The note it is made for.
    pub note: String,
    /// The pupil's choices it is made for.
    pub choices: Option<Choices>,
    /// `[{kind, content}]` made so far, with the answers.
    pub materials: Value,
    /// Approved by the teacher.
    pub approved_at: Option<DateTime<Utc>>,
    /// Error code when failed.
    pub error: Option<String>,
    /// Why the chat's answer was not taken.
    pub chat_error: Option<String>,
    /// Runs that found no model.
    pub attempts: i32,
    /// Waits for the AI provider (`rate_limit` | `quota` | `spend_limit`).
    pub paused: Option<String>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

pub(super) const COLS: &str = "id, school_id, seat_id, design_id, homework_id, status, needs, note, choices, materials, \
     approved_at, error, chat_error, attempts, paused, updated_at";

pub(super) fn map(r: &PgRow) -> Version {
    let choices: Option<Json<Choices>> = r.get("choices");
    let materials: Json<Value> = r.get("materials");
    Version {
        id: r.get("id"),
        school_id: r.get("school_id"),
        seat_id: r.get("seat_id"),
        // One of the two is always there (the table's check).
        of: r
            .get::<Option<Uuid>, _>("design_id")
            .map_or_else(|| Of::Homework(r.get("homework_id")), Of::Lesson),
        status: r.get("status"),
        needs: r.get("needs"),
        note: r.get("note"),
        choices: choices.map(|c| c.0),
        materials: materials.0,
        approved_at: r.get("approved_at"),
        error: r.get("error"),
        chat_error: r.get("chat_error"),
        attempts: r.get("attempts"),
        paused: r.get("paused"),
        updated_at: r.get("updated_at"),
    }
}

/// Keep the study set a lesson is shared with; `true` when it is new or differs from the last one
/// (the versions made from the old one are then out of date).
pub async fn save_study(
    conn: &mut PgConnection,
    school_id: Uuid,
    design_id: Uuid,
    materials: &Value,
) -> Result<bool, DbError> {
    let r = sqlx::query(
        "INSERT INTO lesson_studies (design_id, school_id, materials) VALUES ($1, $2, $3) \
         ON CONFLICT (design_id) DO UPDATE SET materials = EXCLUDED.materials, updated_at = now() \
         WHERE lesson_studies.materials IS DISTINCT FROM EXCLUDED.materials",
    )
    .bind(design_id)
    .bind(school_id)
    .bind(Json(materials))
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

/// The study set the lesson was last shared with.
pub async fn study(conn: &mut PgConnection, design_id: Uuid) -> Result<Option<Value>, DbError> {
    let row: Option<Json<Value>> =
        sqlx::query_scalar("SELECT materials FROM lesson_studies WHERE design_id = $1")
            .bind(design_id)
            .fetch_optional(conn)
            .await?;
    Ok(row.map(|j| j.0))
}

/// Queue a new version for a pupil's profile as it is now, in the place of the one they had.
pub async fn enqueue(
    conn: &mut PgConnection,
    school_id: Uuid,
    of: Of,
    p: &Profile,
) -> Result<(), DbError> {
    let column = of.column();
    let drop = format!("DELETE FROM pupil_versions WHERE seat_id = $1 AND {column} = $2");
    sqlx::query(&drop)
        .bind(p.seat_id)
        .bind(of.id())
        .execute(&mut *conn)
        .await?;
    sqlx::query(&format!(
        "INSERT INTO pupil_versions (id, school_id, seat_id, {column}, needs, note, choices, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, clock_timestamp())"
    ))
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(p.seat_id)
    .bind(of.id())
    .bind(&p.needs)
    .bind(&p.note)
    .bind(p.choices.map(Json))
    .execute(conn)
    .await?;
    Ok(())
}

/// Try a failed version again, keeping the materials it has; `false` when it has not failed.
pub async fn retry(conn: &mut PgConnection, id: Uuid) -> Result<bool, DbError> {
    let r = sqlx::query(
        "UPDATE pupil_versions SET status = 'queued', error = NULL, attempts = 0, updated_at = now() \
         WHERE id = $1 AND status = 'failed'",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

/// Every version of the lesson or the homework.
pub async fn all(conn: &mut PgConnection, of: Of) -> Result<Vec<Version>, DbError> {
    let sql = format!(
        "SELECT {COLS} FROM pupil_versions WHERE {} = $1 ORDER BY created_at",
        of.column()
    );
    let rows = sqlx::query(&sql).bind(of.id()).fetch_all(conn).await?;
    Ok(rows.iter().map(map).collect())
}

/// One pupil's version of it.
pub async fn of_seat(
    conn: &mut PgConnection,
    of: Of,
    seat_id: Uuid,
) -> Result<Option<Version>, DbError> {
    let sql = format!(
        "SELECT {COLS} FROM pupil_versions WHERE {} = $1 AND seat_id = $2",
        of.column()
    );
    let row = sqlx::query(&sql)
        .bind(of.id())
        .bind(seat_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// The study set changed: none of the lesson's versions holds any more.
pub async fn clear(conn: &mut PgConnection, design_id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM pupil_versions WHERE design_id = $1")
        .bind(design_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Step A5: the tasks of a version the teacher corrected by hand, or what is left of it after a
/// change of the class's tasks - then (`error`) the rest must be made again and it is not approved.
pub async fn set_materials(
    conn: &mut PgConnection,
    id: Uuid,
    materials: &Value,
    error: Option<&str>,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE pupil_versions SET materials = $2, error = $3, updated_at = now(), \
         status = CASE WHEN $3::text IS NULL THEN status ELSE 'failed' END, \
         approved_at = CASE WHEN $3::text IS NULL THEN approved_at END WHERE id = $1",
    )
    .bind(id)
    .bind(Json(materials))
    .bind(error)
    .execute(conn)
    .await?;
    Ok(())
}

/// Approve finished versions of these numbers (`None`: all of them), or take the approval back.
/// Returns how many changed.
pub async fn approve(
    conn: &mut PgConnection,
    of: Of,
    numbers: Option<&[i16]>,
    on: bool,
) -> Result<u64, DbError> {
    let r = sqlx::query(&format!(
        "UPDATE pupil_versions v SET approved_at = CASE WHEN $3 THEN now() END FROM pupil_seats s \
         WHERE s.id = v.seat_id AND v.{} = $1 AND ($2::smallint[] IS NULL OR s.number = ANY($2)) \
         AND v.status = 'done' AND (v.approved_at IS NOT NULL) <> $3",
        of.column()
    ))
    .bind(of.id())
    .bind(numbers)
    .bind(on)
    .execute(conn)
    .await?;
    Ok(r.rows_affected())
}
