//! Phase 23 Stage 2, step H2: a class's pupils by register number, each with a hashed PIN. No
//! names - the teacher matches the number in the school's e-register.

use crate::DbError;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A pupil's place in a class.
#[derive(Debug, Clone)]
pub struct Seat {
    /// Id.
    pub id: Uuid,
    /// School (row-level security).
    pub school_id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// Register number.
    pub number: i16,
    /// Argon2 hash of the PIN.
    pub pin_hash: String,
    /// Added.
    pub created_at: DateTime<Utc>,
}

const COLS: &str = "id, school_id, class_id, number, pin_hash, created_at";

pub(crate) fn map(r: &sqlx::postgres::PgRow) -> Seat {
    Seat {
        id: r.get("id"),
        school_id: r.get("school_id"),
        class_id: r.get("class_id"),
        number: r.get("number"),
        pin_hash: r.get("pin_hash"),
        created_at: r.get("created_at"),
    }
}

/// The class's pupils, by number.
pub async fn list(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<Seat>, DbError> {
    let sql = format!("SELECT {COLS} FROM pupil_seats WHERE class_id = $1 ORDER BY number");
    let rows = sqlx::query(&sql).bind(class_id).fetch_all(conn).await?;
    Ok(rows.iter().map(map).collect())
}

/// One pupil of the class by register number.
pub async fn by_number(
    conn: &mut PgConnection,
    class_id: Uuid,
    number: i16,
) -> Result<Option<Seat>, DbError> {
    let sql = format!("SELECT {COLS} FROM pupil_seats WHERE class_id = $1 AND number = $2");
    let row = sqlx::query(&sql)
        .bind(class_id)
        .bind(number)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// Add a pupil (number with its PIN's hash); `false` when the number is taken.
pub async fn add(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    number: i16,
    pin_hash: &str,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "INSERT INTO pupil_seats (school_id, class_id, number, pin_hash) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (class_id, number) DO NOTHING",
    )
    .bind(school_id)
    .bind(class_id)
    .bind(number)
    .bind(pin_hash)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// A new PIN for a pupil; their sessions end. `false` when the number is not in the class.
pub async fn set_pin(
    conn: &mut PgConnection,
    class_id: Uuid,
    number: i16,
    pin_hash: &str,
) -> Result<bool, DbError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE pupil_seats SET pin_hash = $3 WHERE class_id = $1 AND number = $2 RETURNING id",
    )
    .bind(class_id)
    .bind(number)
    .bind(pin_hash)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(id) = id else { return Ok(false) };
    crate::homework::sessions::end_all(conn, id).await?;
    Ok(true)
}

/// Remove a pupil's number (and, by cascade, their sessions and work).
pub async fn delete(conn: &mut PgConnection, class_id: Uuid, number: i16) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM pupil_seats WHERE class_id = $1 AND number = $2")
        .bind(class_id)
        .bind(number)
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}
