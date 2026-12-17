//! Phase 23 Stage 2, step H6: a class's pupil data - register numbers (with their PINs and
//! sessions), homework, hand-ins and grades - for the teacher's retention question: what is held,
//! "Zostaw" (ask again later) and "Usuń" (all of it, at once).

use crate::DbError;
use chrono::NaiveDate;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// What a class holds.
#[derive(Debug, Clone)]
pub struct Held {
    /// Class.
    pub class_id: Uuid,
    /// Class name.
    pub name: String,
    /// "2026/2027".
    pub school_year: String,
    /// After "Zostaw": the day of the next question.
    pub remind_after: Option<NaiveDate>,
    /// Register numbers.
    pub seats: i64,
    /// Homework.
    pub homework: i64,
    /// Pupils' works (started or handed in).
    pub works: i64,
}

const SELECT: &str = "SELECT c.id, c.name, c.school_year, c.pupil_data_remind_after, \
     (SELECT count(*) FROM pupil_seats s WHERE s.class_id = c.id) AS seats, \
     (SELECT count(*) FROM homework h WHERE h.class_id = c.id) AS homework, \
     (SELECT count(*) FROM homework_submissions w JOIN homework h ON h.id = w.homework_id \
        WHERE h.class_id = c.id) AS works \
     FROM classes c";

fn map(r: &sqlx::postgres::PgRow) -> Held {
    Held {
        class_id: r.get("id"),
        name: r.get("name"),
        school_year: r.get("school_year"),
        remind_after: r.get("pupil_data_remind_after"),
        seats: r.get("seats"),
        homework: r.get("homework"),
        works: r.get("works"),
    }
}

/// The teacher's classes that hold any pupil data (archived ones too), by name.
pub async fn held_by(conn: &mut PgConnection, teacher_id: Uuid) -> Result<Vec<Held>, DbError> {
    let sql = format!(
        "{SELECT} WHERE c.teacher_id = $1 AND (EXISTS (SELECT 1 FROM pupil_seats s WHERE s.class_id = c.id) \
         OR EXISTS (SELECT 1 FROM homework h WHERE h.class_id = c.id)) ORDER BY c.name, c.school_year"
    );
    let rows = sqlx::query(&sql).bind(teacher_id).fetch_all(conn).await?;
    Ok(rows.iter().map(map).collect())
}

/// What one class holds (zeros when nothing).
pub async fn of_class(conn: &mut PgConnection, class_id: Uuid) -> Result<Option<Held>, DbError> {
    let sql = format!("{SELECT} WHERE c.id = $1");
    let row = sqlx::query(&sql)
        .bind(class_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// "Zostaw": ask again from `date`.
pub async fn remind_after(
    conn: &mut PgConnection,
    class_id: Uuid,
    date: NaiveDate,
) -> Result<(), DbError> {
    sqlx::query("UPDATE classes SET pupil_data_remind_after = $2 WHERE id = $1")
        .bind(class_id)
        .bind(date)
        .execute(conn)
        .await?;
    Ok(())
}

/// "Usuń": the class's homework (with every hand-in and grade) and its register numbers (with
/// PINs and sessions); the question starts over for data added later.
pub async fn delete(conn: &mut PgConnection, class_id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM homework WHERE class_id = $1")
        .bind(class_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM pupil_seats WHERE class_id = $1")
        .bind(class_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("UPDATE classes SET pupil_data_remind_after = NULL WHERE id = $1")
        .bind(class_id)
        .execute(conn)
        .await?;
    Ok(())
}
