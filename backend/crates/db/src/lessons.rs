//! Generated (and teacher-edited) lessons.

use crate::DbError;
use chrono::NaiveDate;
use domain::plan::LessonRequirement;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A lesson as sent to the UI.
#[derive(Debug, Clone, Serialize)]
pub struct Lesson {
    /// Id.
    pub id: Uuid,
    /// Programme.
    #[serde(skip)]
    pub programme_id: Uuid,
    /// Global lesson number.
    pub seq: i32,
    /// Teaching week / zjazd index.
    pub period_index: i32,
    /// Date; none in a plan without a timetable (Phase 22) or beyond the calendar's end.
    pub date: Option<NaiveDate>,
    /// Unit index.
    pub unit_index: i32,
    /// Topic.
    pub topic: String,
    /// Objectives.
    pub objectives: Vec<String>,
    /// Course of the lesson.
    pub activities: String,
    /// Homework.
    pub homework: Option<String>,
    /// Set reading code.
    pub reading: Option<String>,
    /// Produced by AI.
    pub ai_generated: bool,
    /// Changed by the teacher.
    pub edited: bool,
    /// planned | done | revisit (Phase 10).
    pub status: String,
    /// Teacher's note to the status.
    pub status_note: Option<String>,
    /// Requirements with stage.
    pub requirements: Vec<LessonRequirement>,
    /// Repeat lesson inserted by the teacher (can be removed again).
    pub added: bool,
    /// References to culture and pop culture (Phase 16).
    pub culture_refs: Vec<String>,
    /// Phase 22 (C3): continues the topic of the lesson before (hour 2..N of a topic).
    pub cont: bool,
}

/// Values for insert/update.
pub struct LessonData<'a> {
    /// Topic.
    pub topic: &'a str,
    /// Objectives.
    pub objectives: &'a [String],
    /// Course of the lesson.
    pub activities: &'a str,
    /// Homework.
    pub homework: Option<&'a str>,
    /// Set reading code.
    pub reading: Option<&'a str>,
    /// Requirements with stage.
    pub requirements: &'a [LessonRequirement],
    /// References to culture and pop culture (Phase 16).
    pub culture_refs: &'a [String],
}

const COLS: &str = "id, programme_id, seq, period_index, date, unit_index, topic, objectives, activities, homework, reading, ai_generated, edited, status, status_note, requirements, added, culture_refs, cont";

fn map(r: &PgRow) -> Lesson {
    let Json(objectives): Json<Vec<String>> = r.try_get("objectives").unwrap_or(Json(Vec::new()));
    Lesson {
        id: r.get("id"),
        programme_id: r.get("programme_id"),
        seq: r.get("seq"),
        period_index: r.get("period_index"),
        date: r.get("date"),
        unit_index: r.get("unit_index"),
        topic: r.get("topic"),
        objectives,
        activities: r.get("activities"),
        homework: r.get("homework"),
        reading: r.get("reading"),
        ai_generated: r.get("ai_generated"),
        edited: r.get("edited"),
        status: r.get("status"),
        status_note: r.get("status_note"),
        requirements: r
            .try_get::<Json<Vec<LessonRequirement>>, _>("requirements")
            .map(|j| j.0)
            .unwrap_or_default(),
        added: r.get("added"),
        culture_refs: r
            .try_get::<Json<Vec<String>>, _>("culture_refs")
            .map(|j| j.0)
            .unwrap_or_default(),
        cont: r.get("cont"),
    }
}

/// Insert one AI-generated lesson into a slot. An existing lesson at that seq is replaced only
/// when the teacher has not edited it (unit regeneration keeps teacher edits). `cont`: the
/// lesson continues the topic before (Phase 22, C3).
#[allow(clippy::too_many_arguments)]
pub async fn put_generated(
    conn: &mut PgConnection,
    school_id: Uuid,
    programme_id: Uuid,
    seq: i32,
    period_index: i32,
    date: Option<NaiveDate>,
    unit_index: i32,
    cont: bool,
    d: &LessonData<'_>,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO lessons (id, school_id, programme_id, seq, period_index, date, unit_index, topic, objectives, activities, homework, reading, requirements, culture_refs, cont) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15) ON CONFLICT (programme_id, seq) DO UPDATE SET \
         period_index = EXCLUDED.period_index, date = EXCLUDED.date, unit_index = EXCLUDED.unit_index, topic = EXCLUDED.topic, \
         objectives = EXCLUDED.objectives, activities = EXCLUDED.activities, homework = EXCLUDED.homework, \
         reading = EXCLUDED.reading, requirements = EXCLUDED.requirements, culture_refs = EXCLUDED.culture_refs, \
         cont = EXCLUDED.cont, ai_generated = true, edited = false, updated_at = now() WHERE lessons.edited = false",
    )
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(programme_id)
    .bind(seq)
    .bind(period_index)
    .bind(date)
    .bind(unit_index)
    .bind(d.topic)
    .bind(Json(d.objectives))
    .bind(d.activities)
    .bind(d.homework)
    .bind(d.reading)
    .bind(Json(d.requirements))
    .bind(Json(d.culture_refs))
    .bind(cont)
    .execute(conn)
    .await?;
    Ok(())
}

/// Phase 22 (C3): join lessons to the topic before them (`cont`) or split them off, with the
/// topic each hour takes; a teacher's change (kept by unit regeneration).
pub async fn set_block(
    conn: &mut PgConnection,
    changes: &[(Uuid, bool, &str)],
) -> Result<(), DbError> {
    for (id, cont, topic) in changes {
        sqlx::query(
            "UPDATE lessons SET cont = $2, topic = $3, edited = true, updated_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(cont)
        .bind(topic)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Phase 22 (C3): correct `cont` flags after a generation (not a teacher's change).
pub async fn set_conts(conn: &mut PgConnection, changes: &[(Uuid, bool)]) -> Result<(), DbError> {
    for (id, cont) in changes {
        sqlx::query("UPDATE lessons SET cont = $2 WHERE id = $1")
            .bind(id)
            .bind(cont)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

/// Phase 25 B6: the requirements matched to a lesson that has none - a lesson the teacher tagged
/// meanwhile keeps its own (nothing else of the lesson changes).
pub async fn fill_requirements(
    conn: &mut PgConnection,
    id: Uuid,
    requirements: &[LessonRequirement],
) -> Result<bool, DbError> {
    let r = sqlx::query(
        "UPDATE lessons SET requirements = $2, updated_at = now() \
         WHERE id = $1 AND requirements = '[]'::jsonb",
    )
    .bind(id)
    .bind(Json(requirements))
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

/// Lessons of a programme in order.
pub async fn list(conn: &mut PgConnection, programme_id: Uuid) -> Result<Vec<Lesson>, DbError> {
    let rows = sqlx::query(&format!(
        "SELECT {COLS} FROM lessons WHERE programme_id = $1 ORDER BY seq"
    ))
    .bind(programme_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(map).collect())
}

/// One lesson.
pub async fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<Lesson>, DbError> {
    let row = sqlx::query(&format!("SELECT {COLS} FROM lessons WHERE id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// Teacher edit: marks the lesson as edited.
pub async fn update(conn: &mut PgConnection, id: Uuid, d: &LessonData<'_>) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE lessons SET topic = $2, objectives = $3, activities = $4, homework = $5, reading = $6, requirements = $7, \
         culture_refs = $8, edited = true, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(d.topic)
    .bind(Json(d.objectives))
    .bind(d.activities)
    .bind(d.homework)
    .bind(d.reading)
    .bind(Json(d.requirements))
    .bind(Json(d.culture_refs))
    .execute(conn)
    .await?;
    Ok(())
}

/// Remove all lessons of a programme.
pub async fn clear(conn: &mut PgConnection, programme_id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM lessons WHERE programme_id = $1")
        .bind(programme_id)
        .execute(conn)
        .await?;
    Ok(())
}
