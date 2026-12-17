//! Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): a class's code, its "Sala lekcyjna"
//! link and the lessons shared with it. Nothing here is about a pupil: the code belongs to the
//! class, a shared lesson keeps the pupils' view of its materials as shared, and `opens` is a
//! count only.

use crate::DbError;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A class's code.
#[derive(Debug, Clone, Serialize)]
pub struct ClassCode {
    /// Class.
    pub class_id: Uuid,
    /// School (tenant).
    pub school_id: Uuid,
    /// Code as stored (8 characters, no dash).
    pub code: String,
    /// Switched on by the teacher.
    pub active: bool,
    /// Optional end of validity.
    pub expires_at: Option<DateTime<Utc>>,
    /// "Sala lekcyjna" (https).
    pub meeting_url: Option<String>,
    /// When the code was made or last renewed.
    pub updated_at: DateTime<Utc>,
}

impl ClassCode {
    /// The code lets pupils in at `now`.
    pub fn open(&self, now: DateTime<Utc>) -> bool {
        self.active && self.expires_at.is_none_or(|e| e > now)
    }
}

fn code_row(r: &PgRow) -> ClassCode {
    ClassCode {
        class_id: r.get("class_id"),
        school_id: r.get("school_id"),
        code: r.get("code"),
        active: r.get("active"),
        expires_at: r.get("expires_at"),
        meeting_url: r.get("meeting_url"),
        updated_at: r.get("updated_at"),
    }
}

const CODE_COLS: &str = "class_id, school_id, code, active, expires_at, meeting_url, updated_at";

/// The class's code, if it has one.
pub async fn code_of(
    conn: &mut PgConnection,
    class_id: Uuid,
) -> Result<Option<ClassCode>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {CODE_COLS} FROM class_codes WHERE class_id = $1"
    ))
    .bind(class_id)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(code_row))
}

/// The class of a code (system transaction: pupils have no school context).
pub async fn by_code(conn: &mut PgConnection, code: &str) -> Result<Option<ClassCode>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {CODE_COLS} FROM class_codes WHERE code = $1"
    ))
    .bind(code)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(code_row))
}

/// Make the class's code, or renew it (the old one stops working at once); switched on, the
/// meeting link kept, and the expiry kept unless it has passed. `false` when the code is taken by any class (the caller
/// draws another in the same transaction - `DO NOTHING` does not abort it, as an error would).
pub async fn put_code(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    code: &str,
) -> Result<bool, DbError> {
    let old = code_of(conn, class_id).await?;
    sqlx::query("DELETE FROM class_codes WHERE class_id = $1")
        .bind(class_id)
        .execute(&mut *conn)
        .await?;
    let r = sqlx::query(
        "INSERT INTO class_codes (class_id, school_id, code, expires_at, meeting_url) \
         VALUES ($1, $2, $3, CASE WHEN $4::timestamptz > now() THEN $4::timestamptz END, $5) \
         ON CONFLICT DO NOTHING",
    )
    .bind(class_id)
    .bind(school_id)
    .bind(code)
    .bind(old.as_ref().and_then(|c| c.expires_at))
    .bind(old.as_ref().and_then(|c| c.meeting_url.clone()))
    .execute(&mut *conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

/// Switch the code on or off, its expiry and the meeting link.
pub async fn set_code(
    conn: &mut PgConnection,
    class_id: Uuid,
    active: bool,
    expires_at: Option<DateTime<Utc>>,
    meeting_url: Option<&str>,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE class_codes SET active = $2, expires_at = $3, meeting_url = $4, updated_at = now() \
         WHERE class_id = $1",
    )
    .bind(class_id)
    .bind(active)
    .bind(expires_at)
    .bind(meeting_url)
    .execute(conn)
    .await?;
    Ok(())
}

/// A lesson shared with a class.
#[derive(Debug, Clone, Serialize)]
pub struct Shared {
    /// Design.
    pub design_id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// Topic.
    pub topic: String,
    /// The pupils' materials as shared: `[{kind, content}]`.
    pub materials: serde_json::Value,
    /// Shared (or last updated) at.
    pub shared_at: DateTime<Utc>,
    /// Times pupils opened it.
    pub opens: i32,
    /// The year-plan lesson it was made from (number and date), if it is in the plan.
    pub seq: Option<i32>,
    /// Date of that lesson.
    pub date: Option<NaiveDate>,
}

const SHARED_SELECT: &str = "SELECT s.design_id, s.class_id, s.topic, s.materials, s.shared_at, \
    s.opens, l.seq, l.date FROM shared_lessons s JOIN lesson_designs d ON d.id = s.design_id \
    LEFT JOIN lessons l ON l.id = d.lesson_id";

fn shared_row(r: &PgRow) -> Shared {
    let materials: Json<serde_json::Value> = r.get("materials");
    Shared {
        design_id: r.get("design_id"),
        class_id: r.get("class_id"),
        topic: r.get("topic"),
        materials: materials.0,
        shared_at: r.get("shared_at"),
        opens: r.get("opens"),
        seq: r.get("seq"),
        date: r.get("date"),
    }
}

/// Share the lesson with the class, or (shared before) replace what pupils see with `materials`
/// ("Zaktualizuj"); the count of opens is kept.
pub async fn share(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    design_id: Uuid,
    topic: &str,
    materials: &serde_json::Value,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO shared_lessons (design_id, school_id, class_id, topic, materials) \
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT (design_id) DO UPDATE SET class_id = EXCLUDED.class_id, \
         topic = EXCLUDED.topic, materials = EXCLUDED.materials, shared_at = now()",
    )
    .bind(design_id)
    .bind(school_id)
    .bind(class_id)
    .bind(topic)
    .bind(Json(materials))
    .execute(conn)
    .await?;
    Ok(())
}

/// "Cofnij udostępnienie": pupils no longer see it. `false` when it was not shared.
pub async fn unshare(conn: &mut PgConnection, design_id: Uuid) -> Result<bool, DbError> {
    let r = sqlx::query("DELETE FROM shared_lessons WHERE design_id = $1")
        .bind(design_id)
        .execute(conn)
        .await?;
    Ok(r.rows_affected() == 1)
}

/// The lesson as shared, if it is.
pub async fn shared(conn: &mut PgConnection, design_id: Uuid) -> Result<Option<Shared>, DbError> {
    let row = sqlx::query(&format!("{SHARED_SELECT} WHERE s.design_id = $1"))
        .bind(design_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(shared_row))
}

/// The class's shared lessons in the plan's order (those outside the plan last, by date shared).
pub async fn of_class(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<Shared>, DbError> {
    let rows = sqlx::query(&format!(
        "{SHARED_SELECT} WHERE s.class_id = $1 ORDER BY l.seq NULLS LAST, s.shared_at"
    ))
    .bind(class_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(shared_row).collect())
}

/// A pupil opens the lesson: one more in the count (`count`; not for the teacher's preview), and
/// the lesson - if it is the class's.
pub async fn open(
    conn: &mut PgConnection,
    class_id: Uuid,
    design_id: Uuid,
    count: bool,
) -> Result<Option<Shared>, DbError> {
    let hit = sqlx::query(
        "UPDATE shared_lessons SET opens = opens + $3::int WHERE design_id = $1 AND class_id = $2",
    )
    .bind(design_id)
    .bind(class_id)
    .bind(i32::from(count))
    .execute(&mut *conn)
    .await?;
    if hit.rows_affected() == 0 {
        return Ok(None);
    }
    shared(conn, design_id).await
}
