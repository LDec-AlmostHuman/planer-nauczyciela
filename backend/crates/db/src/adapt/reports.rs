//! Step A4: what a pupil's report is read from - the lessons they were in, by topic and date - and
//! the last summary "jak się uczy" with its suggestions.

use crate::DbError;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A lesson the pupil has something recorded in.
#[derive(Debug, Clone)]
pub struct Lesson {
    /// Its design.
    pub design_id: Uuid,
    /// Topic (as shared; the design's own once it is not shared any more).
    pub topic: String,
    /// Date in the year plan.
    pub date: Option<NaiveDate>,
    /// Still shared with the class.
    pub shared: bool,
    /// The pupil has an approved version of it.
    pub own: bool,
}

/// The lessons of a pupil's record, in the order the pupil first came to them.
pub async fn lessons(conn: &mut PgConnection, seat_id: Uuid) -> Result<Vec<Lesson>, DbError> {
    let rows = sqlx::query(
        "SELECT d.id, COALESCE(s.topic, d.input->>'topic', '') AS topic, l.date, \
         s.design_id IS NOT NULL AS shared, v.approved_at IS NOT NULL AS own \
         FROM (SELECT design_id, min(day) AS day FROM ( \
             SELECT design_id, day FROM pupil_activity WHERE seat_id = $1 UNION ALL \
             SELECT design_id, updated_at::date FROM pupil_checks WHERE seat_id = $1) x \
             GROUP BY design_id) a \
         JOIN lesson_designs d ON d.id = a.design_id \
         LEFT JOIN shared_lessons s ON s.design_id = d.id \
         LEFT JOIN lessons l ON l.id = d.lesson_id \
         LEFT JOIN pupil_versions v ON v.design_id = d.id AND v.seat_id = $1 \
         ORDER BY a.day, l.date NULLS LAST, d.id",
    )
    .bind(seat_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| Lesson {
            design_id: r.get("id"),
            topic: r.get("topic"),
            date: r.get("date"),
            shared: r.get("shared"),
            own: r.get("own"),
        })
        .collect())
}

/// A suggested change to the profile and what the teacher did with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggested {
    /// Zalecenie (code).
    pub need: String,
    /// add | remove
    pub change: String,
    /// Why.
    pub reason: String,
    /// open | accepted | dismissed
    pub state: String,
}

/// The last summary of a pupil.
#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    /// 3-5 sentences.
    pub summary: String,
    /// Suggested changes.
    pub suggestions: Vec<Suggested>,
    /// Made.
    pub made_at: DateTime<Utc>,
}

/// The pupil's last summary (`lock`: for the teacher's answer to a suggestion).
pub async fn summary(
    conn: &mut PgConnection,
    seat_id: Uuid,
    lock: bool,
) -> Result<Option<Summary>, DbError> {
    let sql = format!(
        "SELECT summary, suggestions, made_at FROM pupil_reports WHERE seat_id = $1{}",
        if lock { " FOR UPDATE" } else { "" }
    );
    let row = sqlx::query(&sql).bind(seat_id).fetch_optional(conn).await?;
    Ok(row.map(|r| {
        let suggestions: Json<Vec<Suggested>> = r.get("suggestions");
        Summary {
            summary: r.get("summary"),
            suggestions: suggestions.0,
            made_at: r.get("made_at"),
        }
    }))
}

/// Keep a new summary; the one before it goes.
pub async fn save(
    conn: &mut PgConnection,
    seat_id: Uuid,
    summary: &str,
    suggestions: &[Suggested],
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO pupil_reports (seat_id, school_id, summary, suggestions) \
         SELECT id, school_id, $2, $3 FROM pupil_seats WHERE id = $1 \
         ON CONFLICT (seat_id) DO UPDATE SET summary = EXCLUDED.summary, \
         suggestions = EXCLUDED.suggestions, made_at = now()",
    )
    .bind(seat_id)
    .bind(summary)
    .bind(Json(suggestions))
    .execute(conn)
    .await?;
    Ok(())
}

/// The teacher answered a suggestion.
pub async fn set_suggestions(
    conn: &mut PgConnection,
    seat_id: Uuid,
    suggestions: &[Suggested],
) -> Result<(), DbError> {
    sqlx::query("UPDATE pupil_reports SET suggestions = $2 WHERE seat_id = $1")
        .bind(seat_id)
        .bind(Json(suggestions))
        .execute(conn)
        .await?;
    Ok(())
}
