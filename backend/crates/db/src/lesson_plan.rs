//! Year plan 2.0 lesson operations (Phase 10): status, new dates after a reflow, inserting a
//! repeat lesson after another one and removing it again. `seq` stays unique: renumbering goes
//! through negative values in two steps.

use crate::DbError;
use crate::lessons::LessonData;
use chrono::NaiveDate;
use sqlx::PgConnection;
use sqlx::types::Json;
use uuid::Uuid;

/// Set the status of a lesson.
pub async fn set_status(
    conn: &mut PgConnection,
    id: Uuid,
    status: &str,
    note: Option<&str>,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE lessons SET status = $2, status_note = $3, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .bind(note)
    .execute(conn)
    .await?;
    Ok(())
}

/// Store the slot of every lesson (ids in lesson order) and their units.
pub async fn set_slots(
    conn: &mut PgConnection,
    slots: &[(Uuid, i32, Option<NaiveDate>)],
) -> Result<(), DbError> {
    for (id, period, date) in slots {
        sqlx::query("UPDATE lessons SET period_index = $2, date = $3 WHERE id = $1")
            .bind(id)
            .bind(period)
            .bind(date)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

async fn shift(
    conn: &mut PgConnection,
    programme_id: Uuid,
    after: i32,
    by: i32,
) -> Result<(), DbError> {
    sqlx::query("UPDATE lessons SET seq = -(seq + $3) WHERE programme_id = $1 AND seq > $2")
        .bind(programme_id)
        .bind(after)
        .bind(by)
        .execute(&mut *conn)
        .await?;
    sqlx::query("UPDATE lessons SET seq = -seq WHERE programme_id = $1 AND seq < 0")
        .bind(programme_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Insert a teacher-added lesson right after lesson `after` (same unit). Dates are set by the
/// following reflow; until then the new lesson takes the date of the lesson before it.
#[allow(clippy::too_many_arguments)]
pub async fn insert_after(
    conn: &mut PgConnection,
    school_id: Uuid,
    programme_id: Uuid,
    after: i32,
    unit_index: i32,
    period_index: i32,
    date: Option<NaiveDate>,
    d: &LessonData<'_>,
) -> Result<Uuid, DbError> {
    shift(conn, programme_id, after, 1).await?;
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO lessons (id, school_id, programme_id, seq, period_index, date, unit_index, topic, objectives, activities, \
         homework, reading, requirements, culture_refs, ai_generated, edited, added) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,false,true,true)",
    )
    .bind(id)
    .bind(school_id)
    .bind(programme_id)
    .bind(after + 1)
    .bind(period_index)
    .bind(date)
    .bind(unit_index)
    .bind(d.topic)
    .bind(Json(d.objectives))
    .bind(d.activities)
    .bind(d.homework)
    .bind(d.reading)
    .bind(Json(d.requirements))
    // Phase 22: the culture references `repeat` passes were dropped here before.
    .bind(Json(d.culture_refs))
    .execute(conn)
    .await?;
    Ok(id)
}

/// Remove a teacher-added lesson and close the gap in the numbering.
pub async fn remove_added(
    conn: &mut PgConnection,
    programme_id: Uuid,
    id: Uuid,
    seq: i32,
) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM lessons WHERE id = $1 AND added")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    if res.rows_affected() == 1 {
        shift(conn, programme_id, seq, -1).await?;
    }
    Ok(res.rows_affected() == 1)
}

/// Replace the requirement tags of a lesson (curriculum update; not a teacher edit).
pub async fn set_requirements(
    conn: &mut PgConnection,
    id: Uuid,
    requirements: &[domain::plan::LessonRequirement],
) -> Result<(), DbError> {
    sqlx::query("UPDATE lessons SET requirements = $2 WHERE id = $1")
        .bind(id)
        .bind(Json(requirements))
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 17: lessons of a plan imported from the teacher's own rozkład are the teacher's, not AI's.
pub async fn mark_imported(conn: &mut PgConnection, programme_id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE lessons SET ai_generated = false WHERE programme_id = $1")
        .bind(programme_id)
        .execute(conn)
        .await?;
    Ok(())
}
