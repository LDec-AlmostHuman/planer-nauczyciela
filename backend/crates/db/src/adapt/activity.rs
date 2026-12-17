//! Step A2: what a signed-in pupil does in a lesson, as sums per part and day, and their
//! "Sprawdź, co potrafisz". Both go with the register number.

use crate::DbError;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// The most rows kept per pupil: 200 lessons with ten parts opened on one day each. A pupil past
/// it keeps adding to rows they have; no new ones are made.
pub const MAX_ROWS: i64 = 2_000;

/// The most time kept for one part on one day (4 hours).
pub const MAX_SECONDS: i32 = 4 * 60 * 60;

/// One part of one lesson on one day.
#[derive(Debug, Clone, Serialize)]
pub struct PartDay {
    /// Lesson (its design).
    pub design_id: Uuid,
    /// Kind of material, or "check".
    pub part: String,
    /// Day.
    pub day: NaiveDate,
    /// Times opened.
    pub opens: i32,
    /// Time with the part on screen and the pupil there.
    pub seconds: i32,
}

/// Add time (and an opening) to a part of a lesson; `false` when the pupil's record is full.
pub async fn add(
    conn: &mut PgConnection,
    seat_id: Uuid,
    design_id: Uuid,
    part: &str,
    day: NaiveDate,
    opened: bool,
    seconds: i32,
) -> Result<bool, DbError> {
    let opens = i32::from(opened);
    let hit = sqlx::query(
        "UPDATE pupil_activity SET opens = opens + $5, seconds = LEAST(seconds + $6, $7) \
         WHERE seat_id = $1 AND design_id = $2 AND part = $3 AND day = $4",
    )
    .bind(seat_id)
    .bind(design_id)
    .bind(part)
    .bind(day)
    .bind(opens)
    .bind(seconds)
    .bind(MAX_SECONDS)
    .execute(&mut *conn)
    .await?;
    if hit.rows_affected() == 1 {
        return Ok(true);
    }
    let r = sqlx::query(
        "INSERT INTO pupil_activity (seat_id, design_id, part, day, school_id, opens, seconds) \
         SELECT s.id, $2, $3, $4, s.school_id, $5, LEAST($6, $7) FROM pupil_seats s \
         WHERE s.id = $1 AND (SELECT count(*) FROM pupil_activity a WHERE a.seat_id = $1) < $8 \
         ON CONFLICT (seat_id, design_id, part, day) DO UPDATE SET \
         opens = pupil_activity.opens + EXCLUDED.opens, \
         seconds = LEAST(pupil_activity.seconds + EXCLUDED.seconds, $7)",
    )
    .bind(seat_id)
    .bind(design_id)
    .bind(part)
    .bind(day)
    .bind(opens)
    .bind(seconds)
    .bind(MAX_SECONDS)
    .bind(MAX_ROWS)
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

/// Everything recorded for a pupil, oldest first.
pub async fn of_seat(conn: &mut PgConnection, seat_id: Uuid) -> Result<Vec<PartDay>, DbError> {
    let rows = sqlx::query(
        "SELECT design_id, part, day, opens, seconds FROM pupil_activity WHERE seat_id = $1 \
         ORDER BY day, design_id, part",
    )
    .bind(seat_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| PartDay {
            design_id: r.get("design_id"),
            part: r.get("part"),
            day: r.get("day"),
            opens: r.get("opens"),
            seconds: r.get("seconds"),
        })
        .collect())
}

/// A pupil's "Sprawdź, co potrafisz" of one lesson.
#[derive(Debug, Clone, Serialize)]
pub struct Check {
    /// Lesson (its design).
    pub design_id: Uuid,
    /// Answers given to the question (until the right one).
    pub tries: i16,
    /// The first answer was right; `None` - the question not answered.
    pub first_right: Option<bool>,
    /// When the right answer came.
    pub right_at: Option<DateTime<Utc>>,
    /// Ticked in "Czy potrafię...?".
    pub ticked: i16,
    /// Items of that list.
    pub items: i16,
}

/// The pupil answered the lesson's question; after the right answer nothing more is counted.
pub async fn answered(
    conn: &mut PgConnection,
    seat_id: Uuid,
    design_id: Uuid,
    right: bool,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO pupil_checks (seat_id, design_id, school_id, tries, first_right, right_at) \
         SELECT s.id, $2, s.school_id, 1, $3, CASE WHEN $3 THEN now() END FROM pupil_seats s WHERE s.id = $1 \
         ON CONFLICT (seat_id, design_id) DO UPDATE SET tries = LEAST(pupil_checks.tries + 1, 99), \
         first_right = COALESCE(pupil_checks.first_right, EXCLUDED.first_right), \
         right_at = EXCLUDED.right_at, updated_at = now() WHERE pupil_checks.right_at IS NULL",
    )
    .bind(seat_id)
    .bind(design_id)
    .bind(right)
    .execute(conn)
    .await?;
    Ok(())
}

/// How much of "Czy potrafię...?" is ticked now.
pub async fn ticked(
    conn: &mut PgConnection,
    seat_id: Uuid,
    design_id: Uuid,
    ticked: i16,
    items: i16,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO pupil_checks (seat_id, design_id, school_id, ticked, items) \
         SELECT s.id, $2, s.school_id, $3, $4 FROM pupil_seats s WHERE s.id = $1 \
         ON CONFLICT (seat_id, design_id) DO UPDATE SET ticked = EXCLUDED.ticked, \
         items = EXCLUDED.items, updated_at = now()",
    )
    .bind(seat_id)
    .bind(design_id)
    .bind(ticked)
    .bind(items)
    .execute(conn)
    .await?;
    Ok(())
}

/// A pupil's checks of every lesson.
pub async fn checks(conn: &mut PgConnection, seat_id: Uuid) -> Result<Vec<Check>, DbError> {
    let rows = sqlx::query(
        "SELECT design_id, tries, first_right, right_at, ticked, items FROM pupil_checks \
         WHERE seat_id = $1",
    )
    .bind(seat_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| Check {
            design_id: r.get("design_id"),
            tries: r.get("tries"),
            first_right: r.get("first_right"),
            right_at: r.get("right_at"),
            ticked: r.get("ticked"),
            items: r.get("items"),
        })
        .collect())
}
