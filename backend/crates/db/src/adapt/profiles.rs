//! Step A1: a pupil's profile - the teacher's zalecenia and note, and the pupil's own choices. It
//! hangs on the register number and goes with it.

use crate::DbError;
use domain::adapt::profile::Choices;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// What helps one pupil (empty when nothing is set).
#[derive(Debug, Clone)]
pub struct Profile {
    /// The pupil's seat.
    pub seat_id: Uuid,
    /// Register number.
    pub number: i16,
    /// The teacher's zalecenia (codes).
    pub needs: Vec<String>,
    /// The teacher's note.
    pub note: String,
    /// The pupil's own choices, once made.
    pub choices: Option<Choices>,
}

const SELECT: &str = "SELECT s.id, s.number, COALESCE(p.needs, '{}') AS needs, COALESCE(p.note, '') AS note, \
     p.choices FROM pupil_seats s LEFT JOIN pupil_profiles p ON p.seat_id = s.id";

fn map(r: &sqlx::postgres::PgRow) -> Profile {
    let choices: Option<Json<Choices>> = r.get("choices");
    Profile {
        seat_id: r.get("id"),
        number: r.get("number"),
        needs: r.get("needs"),
        note: r.get("note"),
        choices: choices.map(|c| c.0),
    }
}

/// Every number of the class with its profile, by number.
pub async fn of_class(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<Profile>, DbError> {
    let sql = format!("{SELECT} WHERE s.class_id = $1 ORDER BY s.number");
    let rows = sqlx::query(&sql).bind(class_id).fetch_all(conn).await?;
    Ok(rows.iter().map(map).collect())
}

/// One pupil's profile.
pub async fn of_seat(conn: &mut PgConnection, seat_id: Uuid) -> Result<Option<Profile>, DbError> {
    let sql = format!("{SELECT} WHERE s.id = $1");
    let row = sqlx::query(&sql).bind(seat_id).fetch_optional(conn).await?;
    Ok(row.as_ref().map(map))
}

/// The teacher's zalecenia and note; `false` when the number is not in the class.
pub async fn set_needs(
    conn: &mut PgConnection,
    class_id: Uuid,
    number: i16,
    needs: &[String],
    note: &str,
) -> Result<bool, DbError> {
    let r = sqlx::query(
        "INSERT INTO pupil_profiles (seat_id, school_id, needs, note) \
         SELECT id, school_id, $3, $4 FROM pupil_seats WHERE class_id = $1 AND number = $2 \
         ON CONFLICT (seat_id) DO UPDATE SET needs = EXCLUDED.needs, note = EXCLUDED.note, updated_at = now()",
    )
    .bind(class_id)
    .bind(number)
    .bind(needs)
    .bind(note)
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

/// The pupil's own "Jak chcesz się uczyć?".
pub async fn set_choices(
    conn: &mut PgConnection,
    seat_id: Uuid,
    choices: Choices,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO pupil_profiles (seat_id, school_id, choices) \
         SELECT id, school_id, $2 FROM pupil_seats WHERE id = $1 \
         ON CONFLICT (seat_id) DO UPDATE SET choices = EXCLUDED.choices, updated_at = now()",
    )
    .bind(seat_id)
    .bind(Json(choices))
    .execute(conn)
    .await?;
    Ok(())
}
