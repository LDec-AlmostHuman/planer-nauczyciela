//! 2026-12-11: designs made from a year-plan lesson linked again after the plan's lessons were
//! made anew (`domain::plan::relink`). A design made from a plan lesson keeps that lesson's id in
//! its request (`input.lesson_id`) when the lesson is deleted and `lesson_id` is set to NULL, so
//! only those designs are linked again - never one the teacher made without a plan lesson.

use crate::DbError;
use domain::plan::relink::matches;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Link the class's designs that lost their plan lesson to the programme's lesson of the same
/// topic. Returns how many were linked.
pub async fn relink(
    conn: &mut PgConnection,
    class_id: Uuid,
    programme_id: Uuid,
) -> Result<usize, DbError> {
    let rows = sqlx::query(
        "SELECT id, coalesce(input->>'topic', '') FROM lesson_designs \
         WHERE class_id = $1 AND lesson_id IS NULL AND input->>'lesson_id' IS NOT NULL",
    )
    .bind(class_id)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Ok(0);
    }
    let orphans: Vec<(Uuid, String)> = rows.iter().map(|r| (r.get(0), r.get(1))).collect();
    let orphans: Vec<(Uuid, &str)> = orphans.iter().map(|(d, t)| (*d, t.as_str())).collect();
    let lessons = crate::lessons::list(conn, programme_id).await?;
    let lessons: Vec<(Uuid, &str, bool)> = lessons
        .iter()
        .map(|l| (l.id, l.topic.as_str(), l.cont))
        .collect();
    let found = matches(&orphans, &lessons);
    for (design, lesson) in &found {
        sqlx::query(
            "UPDATE lesson_designs SET lesson_id = $2, \
             input = jsonb_set(input, '{lesson_id}', to_jsonb($2::text)) \
             WHERE id = $1 AND lesson_id IS NULL",
        )
        .bind(design)
        .bind(lesson)
        .execute(&mut *conn)
        .await?;
    }
    Ok(found.len())
}
