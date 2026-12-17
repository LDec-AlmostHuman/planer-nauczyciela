//! Phase 23 Stage 2, steps H4-H5: one pupil's work on one homework - started on the server (its
//! deadline fixed then), answers saved as the pupil writes, handed in (or closed at the deadline
//! with what was saved), checked automatically, drafted by the assistant and returned by the
//! teacher. A seat, never a name.

use crate::DbError;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A pupil's work.
#[derive(Debug, Clone)]
pub struct Submission {
    /// Id.
    pub id: Uuid,
    /// School (row-level security).
    pub school_id: Uuid,
    /// Homework.
    pub homework_id: Uuid,
    /// The pupil's seat.
    pub seat_id: Uuid,
    /// Group ("A", "B").
    pub variant: String,
    /// Started (server time).
    pub started_at: DateTime<Utc>,
    /// Deadline (server time).
    pub due_at: DateTime<Utc>,
    /// Answers by task number.
    pub answers: Value,
    /// Last saved.
    pub saved_at: Option<DateTime<Utc>>,
    /// Handed in.
    pub submitted_at: Option<DateTime<Utc>>,
    /// The automatic check (`[{n, right, points}]`).
    pub checked: Option<Value>,
    /// The assistant's draft grade.
    pub draft: Option<Value>,
    /// The teacher's descriptive grade.
    pub feedback: Option<String>,
    /// The mark ("5", "bdb", "18/20").
    pub mark: Option<String>,
    /// The teacher's notes per task (`{"1": "..."}`) and points given (`{"points": {"3": 2}}`).
    pub task_notes: Option<Value>,
    /// Returned to the pupil.
    pub returned_at: Option<DateTime<Utc>>,
    /// Step A5: the pupil's own tasks as they were at the start; `None` - the class's.
    pub own: Option<Value>,
}

const COLS: &str = "id, school_id, homework_id, seat_id, variant, started_at, due_at, answers, saved_at, \
     submitted_at, checked, draft, feedback, mark, task_notes, returned_at, own";

fn map(r: &sqlx::postgres::PgRow) -> Submission {
    Submission {
        id: r.get("id"),
        school_id: r.get("school_id"),
        homework_id: r.get("homework_id"),
        seat_id: r.get("seat_id"),
        variant: r.get("variant"),
        started_at: r.get("started_at"),
        due_at: r.get("due_at"),
        answers: r.get("answers"),
        saved_at: r.get("saved_at"),
        submitted_at: r.get("submitted_at"),
        checked: r.get("checked"),
        draft: r.get("draft"),
        feedback: r.get("feedback"),
        mark: r.get("mark"),
        task_notes: r.get("task_notes"),
        returned_at: r.get("returned_at"),
        own: r.get("own"),
    }
}

/// One pupil's work on a homework.
pub async fn get(
    conn: &mut PgConnection,
    homework_id: Uuid,
    seat_id: Uuid,
) -> Result<Option<Submission>, DbError> {
    let sql =
        format!("SELECT {COLS} FROM homework_submissions WHERE homework_id = $1 AND seat_id = $2");
    let row = sqlx::query(&sql)
        .bind(homework_id)
        .bind(seat_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// One work by id within a homework.
pub async fn by_id(
    conn: &mut PgConnection,
    homework_id: Uuid,
    id: Uuid,
) -> Result<Option<Submission>, DbError> {
    let sql = format!("SELECT {COLS} FROM homework_submissions WHERE homework_id = $1 AND id = $2");
    let row = sqlx::query(&sql)
        .bind(homework_id)
        .bind(id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// Every work of a seat (the pupil's list).
pub async fn of_seat(conn: &mut PgConnection, seat_id: Uuid) -> Result<Vec<Submission>, DbError> {
    let sql = format!("SELECT {COLS} FROM homework_submissions WHERE seat_id = $1");
    let rows = sqlx::query(&sql).bind(seat_id).fetch_all(conn).await?;
    Ok(rows.iter().map(map).collect())
}

/// Every work on a homework with the pupils' register numbers, by number.
pub async fn of_homework(
    conn: &mut PgConnection,
    homework_id: Uuid,
) -> Result<Vec<(i16, Submission)>, DbError> {
    let cols = COLS
        .split(", ")
        .map(|c| format!("w.{c}"))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT p.number, {cols} FROM homework_submissions w JOIN pupil_seats p ON p.id = w.seat_id \
         WHERE w.homework_id = $1 ORDER BY p.number"
    );
    let rows = sqlx::query(&sql).bind(homework_id).fetch_all(conn).await?;
    Ok(rows.iter().map(|r| (r.get("number"), map(r))).collect())
}

/// Start the work (once: a second start returns the first).
pub async fn start(
    conn: &mut PgConnection,
    school_id: Uuid,
    homework_id: Uuid,
    seat_id: Uuid,
    variant: &str,
    due_at: DateTime<Utc>,
    own: Option<&Value>,
) -> Result<Submission, DbError> {
    sqlx::query(
        "INSERT INTO homework_submissions (school_id, homework_id, seat_id, variant, due_at, own) \
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (homework_id, seat_id) DO NOTHING",
    )
    .bind(school_id)
    .bind(homework_id)
    .bind(seat_id)
    .bind(variant)
    .bind(due_at)
    .bind(own)
    .execute(&mut *conn)
    .await?;
    get(conn, homework_id, seat_id)
        .await?
        .ok_or_else(|| DbError::Corrupt("homework_submissions: missing after insert".into()))
}

/// Phase 23 Stage 2 (H7): the demo seed's work, started at a given time (`start` takes the
/// database's clock) - "handed in yesterday" reads as it would in a class.
pub async fn start_at(
    conn: &mut PgConnection,
    school_id: Uuid,
    homework_id: Uuid,
    seat_id: Uuid,
    variant: &str,
    (started_at, due_at): (DateTime<Utc>, DateTime<Utc>),
    own: Option<&Value>,
) -> Result<Submission, DbError> {
    sqlx::query(
        "INSERT INTO homework_submissions (school_id, homework_id, seat_id, variant, started_at, due_at, own) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (homework_id, seat_id) DO NOTHING",
    )
    .bind(school_id)
    .bind(homework_id)
    .bind(seat_id)
    .bind(variant)
    .bind(started_at)
    .bind(due_at)
    .bind(own)
    .execute(&mut *conn)
    .await?;
    get(conn, homework_id, seat_id)
        .await?
        .ok_or_else(|| DbError::Corrupt("homework_submissions: missing after insert".into()))
}

/// Save answers of work not yet handed in.
pub async fn save(
    conn: &mut PgConnection,
    id: Uuid,
    answers: &Value,
    at: DateTime<Utc>,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE homework_submissions SET answers = $2, saved_at = $3 WHERE id = $1 AND submitted_at IS NULL",
    )
    .bind(id)
    .bind(answers)
    .bind(at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Hand in with the automatic check (once).
pub async fn submit(
    conn: &mut PgConnection,
    id: Uuid,
    at: DateTime<Utc>,
    checked: &Value,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE homework_submissions SET submitted_at = $2, checked = $3 WHERE id = $1 AND submitted_at IS NULL",
    )
    .bind(id)
    .bind(at)
    .bind(checked)
    .execute(conn)
    .await?;
    Ok(())
}

/// Phase 23 Stage 2 (H5): keep the assistant's draft of a handed-in work's grade.
pub async fn set_draft(conn: &mut PgConnection, id: Uuid, draft: &Value) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE homework_submissions SET draft = $2 WHERE id = $1 AND submitted_at IS NOT NULL",
    )
    .bind(id)
    .bind(draft)
    .execute(conn)
    .await?;
    Ok(())
}

/// The teacher's grade of a handed-in work.
pub struct Grade<'a> {
    /// The descriptive grade.
    pub feedback: Option<&'a str>,
    /// The mark.
    pub mark: Option<&'a str>,
    /// `{notes: {n: text}, points: {n: points}, total}`.
    pub task_notes: &'a Value,
    /// Returned to the pupil (none: not returned, or taken back).
    pub returned_at: Option<DateTime<Utc>>,
}

/// Save the teacher's grade (handed-in work only); false when the work is not handed in.
pub async fn grade(conn: &mut PgConnection, id: Uuid, g: &Grade<'_>) -> Result<bool, DbError> {
    let r = sqlx::query(
        "UPDATE homework_submissions SET feedback = $2, mark = $3, task_notes = $4, returned_at = $5 \
         WHERE id = $1 AND submitted_at IS NOT NULL",
    )
    .bind(id)
    .bind(g.feedback)
    .bind(g.mark)
    .bind(g.task_notes)
    .bind(g.returned_at)
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}
