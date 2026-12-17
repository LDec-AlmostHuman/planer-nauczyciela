//! Teacher's source library (texts, extracted files, links as references).

use crate::DbError;
use chrono::{DateTime, Utc};
use domain::studio::video::Video;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Stored source (content is returned only where needed).
#[derive(Debug, Clone, Serialize)]
pub struct Source {
    /// Id.
    pub id: Uuid,
    /// text | file | link
    pub kind: String,
    /// Title.
    pub title: String,
    /// Link (reference only, never fetched).
    pub url: Option<String>,
    /// Uploaded file name.
    pub file_name: Option<String>,
    /// Number of characters of text.
    pub chars: i32,
    /// Created.
    pub created_at: DateTime<Utc>,
    /// Film metadata (Phase 12, CR-03).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,
    /// Text (omitted in lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Phase 27 (the pilot teacher's tests 3 and 4: "Ciągle pojawia się źródło Inwokacja"): the subjects each
/// source was used for, worked out from the teacher's lessons - the wizard shows the sources of
/// the lesson's own subject first.
pub async fn subjects(
    conn: &mut PgConnection,
    teacher_id: Uuid,
) -> Result<Vec<(Uuid, String)>, DbError> {
    let rows = sqlx::query(
        "SELECT DISTINCT s.id, COALESCE(c.subject, d.input->>'subject') AS subject \
         FROM lesson_designs d \
         CROSS JOIN LATERAL jsonb_array_elements_text(COALESCE(d.input->'source_ids', '[]'::jsonb)) AS used(id) \
         JOIN teacher_sources s ON s.id::text = used.id AND s.teacher_id = d.teacher_id \
         LEFT JOIN classes c ON c.id = d.class_id \
         WHERE d.teacher_id = $1 AND COALESCE(c.subject, d.input->>'subject') IS NOT NULL",
    )
    .bind(teacher_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("id"), r.get("subject")))
        .collect())
}

/// New source.
pub struct NewSource<'a> {
    /// Kind.
    pub kind: &'a str,
    /// Title.
    pub title: &'a str,
    /// Link.
    pub url: Option<&'a str>,
    /// File name.
    pub file_name: Option<&'a str>,
    /// Text.
    pub content: &'a str,
}

fn map(r: &PgRow, with_content: bool) -> Source {
    let content: String = r.get("content");
    Source {
        id: r.get("id"),
        kind: r.get("kind"),
        title: r.get("title"),
        url: r.get("url"),
        file_name: r.get("file_name"),
        chars: i32::try_from(content.chars().count()).unwrap_or(i32::MAX),
        created_at: r.get("created_at"),
        video: r
            .try_get::<Option<Json<Video>>, _>("video")
            .ok()
            .flatten()
            .map(|j| j.0),
        content: with_content.then_some(content),
    }
}

/// Add a source to a teacher's library.
pub async fn create(
    conn: &mut PgConnection,
    school_id: Uuid,
    teacher_id: Uuid,
    s: &NewSource<'_>,
) -> Result<Source, DbError> {
    let row = sqlx::query(
        "INSERT INTO teacher_sources (id, school_id, teacher_id, kind, title, url, file_name, content) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING id, kind, title, url, file_name, content, created_at, video",
    )
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(teacher_id)
    .bind(s.kind)
    .bind(s.title)
    .bind(s.url)
    .bind(s.file_name)
    .bind(s.content)
    .fetch_one(conn)
    .await?;
    Ok(map(&row, false))
}

/// A teacher's library (without content).
pub async fn list(conn: &mut PgConnection, teacher_id: Uuid) -> Result<Vec<Source>, DbError> {
    let rows = sqlx::query("SELECT id, kind, title, url, file_name, content, created_at, video FROM teacher_sources WHERE teacher_id = $1 ORDER BY created_at DESC")
        .bind(teacher_id)
        .fetch_all(conn)
        .await?;
    Ok(rows.iter().map(|r| map(r, false)).collect())
}

/// Sources by id that belong to the teacher (with content).
pub async fn by_ids(
    conn: &mut PgConnection,
    teacher_id: Uuid,
    ids: &[Uuid],
) -> Result<Vec<Source>, DbError> {
    let rows = sqlx::query("SELECT id, kind, title, url, file_name, content, created_at, video FROM teacher_sources WHERE teacher_id = $1 AND id = ANY($2)")
        .bind(teacher_id)
        .bind(ids)
        .fetch_all(conn)
        .await?;
    Ok(rows.iter().map(|r| map(r, true)).collect())
}

/// Delete a teacher's source.
pub async fn delete(conn: &mut PgConnection, teacher_id: Uuid, id: Uuid) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM teacher_sources WHERE id = $1 AND teacher_id = $2")
        .bind(id)
        .bind(teacher_id)
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// Set or clear the film metadata of a link (Phase 12, CR-03).
pub async fn set_video(
    conn: &mut PgConnection,
    teacher_id: Uuid,
    id: Uuid,
    video: Option<&Video>,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE teacher_sources SET video = $3 WHERE id = $1 AND teacher_id = $2 AND kind = 'link'",
    )
    .bind(id)
    .bind(teacher_id)
    .bind(video.map(Json))
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}
