//! Phase 23 Stage 2, step H3: a class's homework - a draft until "Zadaj" (`given_at`), seen by
//! pupils from `opens_at` to `closes_at`. `content` is the pupils' view ({intro, variants,
//! scale}); `answer_key` is the teacher's only.

use crate::DbError;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A homework.
#[derive(Debug, Clone)]
pub struct Homework {
    /// Id.
    pub id: Uuid,
    /// School (row-level security).
    pub school_id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// The pack it came from, if any.
    pub design_id: Option<Uuid>,
    /// worksheet | quiz | test | exam.
    pub source: String,
    /// Title.
    pub title: String,
    /// The pupils' view: {intro, variants, scale}.
    pub content: Value,
    /// The key, group by group (teacher only).
    pub answer_key: Value,
    /// Pupils see it from.
    pub opens_at: Option<DateTime<Utc>>,
    /// Hand in by.
    pub closes_at: Option<DateTime<Utc>>,
    /// Time limit from the pupil's start.
    pub minutes: Option<i16>,
    /// Copy and paste blocked for pupils.
    pub block_paste: bool,
    /// Step A5: "dostosuj do uczniów" - the pupils' own versions and the added time are used.
    pub adapt: bool,
    /// Minutes added to the limit of pupils with "więcej czasu".
    pub extra_minutes: Option<i16>,
    /// "Zadaj" - given to the class.
    pub given_at: Option<DateTime<Utc>>,
    /// Made by.
    pub created_by: Uuid,
    /// Made.
    pub created_at: DateTime<Utc>,
    /// Last changed.
    pub updated_at: DateTime<Utc>,
}

const COLS: &str = "id, school_id, class_id, design_id, source, title, content, answer_key, opens_at, \
     closes_at, minutes, block_paste, adapt, extra_minutes, given_at, created_by, created_at, updated_at";

fn map(r: &sqlx::postgres::PgRow) -> Homework {
    Homework {
        id: r.get("id"),
        school_id: r.get("school_id"),
        class_id: r.get("class_id"),
        design_id: r.get("design_id"),
        source: r.get("source"),
        title: r.get("title"),
        content: r.get("content"),
        answer_key: r.get("answer_key"),
        opens_at: r.get("opens_at"),
        closes_at: r.get("closes_at"),
        minutes: r.get("minutes"),
        block_paste: r.get("block_paste"),
        adapt: r.get("adapt"),
        extra_minutes: r.get("extra_minutes"),
        given_at: r.get("given_at"),
        created_by: r.get("created_by"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

/// A new draft.
pub struct NewHomework<'a> {
    /// School.
    pub school_id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// Pack.
    pub design_id: Option<Uuid>,
    /// Source.
    pub source: &'a str,
    /// Title.
    pub title: &'a str,
    /// Pupils' view.
    pub content: &'a Value,
    /// Key.
    pub answer_key: &'a Value,
    /// Time limit the pack plans.
    pub minutes: Option<i16>,
    /// Step A5: "dostosuj do uczniów" - the pupils' own versions and the added time are used.
    pub adapt: bool,
    /// Minutes added to the limit of pupils with "więcej czasu".
    pub extra_minutes: Option<i16>,
    /// Teacher.
    pub created_by: Uuid,
}

/// Save a new draft.
pub async fn create(conn: &mut PgConnection, n: &NewHomework<'_>) -> Result<Homework, DbError> {
    let sql = format!(
        "INSERT INTO homework (school_id, class_id, design_id, source, title, content, answer_key, \
         minutes, created_by, adapt, extra_minutes) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING {COLS}"
    );
    let row = sqlx::query(&sql)
        .bind(n.school_id)
        .bind(n.class_id)
        .bind(n.design_id)
        .bind(n.source)
        .bind(n.title)
        .bind(n.content)
        .bind(n.answer_key)
        .bind(n.minutes)
        .bind(n.created_by)
        .bind(n.adapt)
        .bind(n.extra_minutes)
        .fetch_one(conn)
        .await?;
    Ok(map(&row))
}

/// One homework of a class.
pub async fn get(
    conn: &mut PgConnection,
    class_id: Uuid,
    id: Uuid,
) -> Result<Option<Homework>, DbError> {
    let sql = format!("SELECT {COLS} FROM homework WHERE class_id = $1 AND id = $2");
    let row = sqlx::query(&sql)
        .bind(class_id)
        .bind(id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// A homework by id (the worker, in a system transaction).
pub async fn by_id(conn: &mut PgConnection, id: Uuid) -> Result<Option<Homework>, DbError> {
    let sql = format!("SELECT {COLS} FROM homework WHERE id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(conn).await?;
    Ok(row.as_ref().map(map))
}

/// The class's homework, newest first.
pub async fn of_class(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<Homework>, DbError> {
    let sql = format!("SELECT {COLS} FROM homework WHERE class_id = $1 ORDER BY created_at DESC");
    let rows = sqlx::query(&sql).bind(class_id).fetch_all(conn).await?;
    Ok(rows.iter().map(map).collect())
}

/// How far the pupils are with one homework.
#[derive(Debug, Clone, Copy, Default)]
pub struct Counts {
    /// Started.
    pub started: i64,
    /// Handed in.
    pub submitted: i64,
    /// Returned with a grade.
    pub returned: i64,
}

/// Counts of the class's homework by id.
pub async fn counts(
    conn: &mut PgConnection,
    class_id: Uuid,
) -> Result<Vec<(Uuid, Counts)>, DbError> {
    let rows = sqlx::query(
        "SELECT s.homework_id, count(*) AS started, count(s.submitted_at) AS submitted, \
         count(s.returned_at) AS returned FROM homework_submissions s \
         JOIN homework h ON h.id = s.homework_id WHERE h.class_id = $1 GROUP BY s.homework_id",
    )
    .bind(class_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let c = Counts {
                started: r.get("started"),
                submitted: r.get("submitted"),
                returned: r.get("returned"),
            };
            (r.get("homework_id"), c)
        })
        .collect())
}

/// What the teacher changes.
pub struct Changes<'a> {
    /// Title.
    pub title: &'a str,
    /// Pupils' view.
    pub content: &'a Value,
    /// Key.
    pub answer_key: &'a Value,
    /// From.
    pub opens_at: Option<DateTime<Utc>>,
    /// Until.
    pub closes_at: Option<DateTime<Utc>>,
    /// Time limit.
    pub minutes: Option<i16>,
    /// Paste blocked.
    pub block_paste: bool,
    /// Step A5: "dostosuj do uczniów" - the pupils' own versions and the added time are used.
    pub adapt: bool,
    /// Minutes added to the limit of pupils with "więcej czasu".
    pub extra_minutes: Option<i16>,
}

/// Save the teacher's changes.
pub async fn update(conn: &mut PgConnection, id: Uuid, c: &Changes<'_>) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE homework SET title = $2, content = $3, answer_key = $4, opens_at = $5, closes_at = $6, \
         minutes = $7, block_paste = $8, adapt = $9, extra_minutes = $10, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(c.title)
    .bind(c.content)
    .bind(c.answer_key)
    .bind(c.opens_at)
    .bind(c.closes_at)
    .bind(c.minutes)
    .bind(c.block_paste)
    .bind(c.adapt)
    .bind(c.extra_minutes)
    .execute(conn)
    .await?;
    Ok(())
}

/// "Zadaj" (`Some`) or take back a homework nobody started (`None`).
pub async fn set_given(
    conn: &mut PgConnection,
    id: Uuid,
    at: Option<DateTime<Utc>>,
) -> Result<(), DbError> {
    sqlx::query("UPDATE homework SET given_at = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(at)
        .execute(conn)
        .await?;
    Ok(())
}

/// Delete a homework with its hand-ins.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM homework WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}
