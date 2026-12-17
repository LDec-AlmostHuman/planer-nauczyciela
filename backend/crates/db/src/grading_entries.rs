//! Entries of an assessment (Phase 12, COMPLIANCE-REVIEW: CR-02): one per student, with a state
//! (`value`, `not_graded`, `absent`, `not_applicable`) - missing data is never stored as a number.

use crate::DbError;
use domain::grading::entry::EntryInput;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Entries of an assessment.
pub async fn list(
    conn: &mut PgConnection,
    assessment_id: Uuid,
) -> Result<Vec<EntryInput>, DbError> {
    let rows = sqlx::query("SELECT student_id, state, points, level, grade, comment FROM assessment_entries WHERE assessment_id = $1")
        .bind(assessment_id)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .iter()
        .map(|r| EntryInput {
            student_id: r.get("student_id"),
            state: r.get("state"),
            points: r.get("points"),
            level: r.get("level"),
            grade: r.get("grade"),
            comment: r.get("comment"),
        })
        .collect())
}

/// Store entries (one per student; replaces that student's earlier entry).
pub async fn put(
    conn: &mut PgConnection,
    school_id: Uuid,
    assessment_id: Uuid,
    entries: &[EntryInput],
) -> Result<(), DbError> {
    for e in entries {
        sqlx::query(
            "INSERT INTO assessment_entries (assessment_id, student_id, school_id, state, points, level, grade, comment) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT (assessment_id, student_id) DO UPDATE SET state = EXCLUDED.state, \
             points = EXCLUDED.points, level = EXCLUDED.level, grade = EXCLUDED.grade, comment = EXCLUDED.comment",
        )
        .bind(assessment_id)
        .bind(e.student_id)
        .bind(school_id)
        .bind(&e.state)
        .bind(e.points)
        .bind(e.level)
        .bind(&e.grade)
        .bind(e.comment.as_deref().map(str::trim).filter(|c| !c.is_empty()))
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
