//! Podstawa update notifications per programme (tenant data, RLS) - Phase 10.

use crate::DbError;
use crate::curriculum::{Document, doc};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A pending or decided update of one programme.
#[derive(Debug, Clone, Serialize)]
pub struct Update {
    /// Id.
    pub id: Uuid,
    /// Programme.
    pub programme_id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// Class name.
    pub class_name: String,
    /// Owner of the class.
    #[serde(skip)]
    pub teacher_id: Uuid,
    /// New document.
    pub document: Document,
    /// Diff.
    pub diff: serde_json::Value,
    /// Affected lessons `[{seq, topic, codes}]`.
    pub affected: serde_json::Value,
    /// Created.
    pub created_at: DateTime<Utc>,
}

/// Create an update notification (no-op when one exists for this programme and document).
pub async fn add_update(
    conn: &mut PgConnection,
    school_id: Uuid,
    programme_id: Uuid,
    document_id: Uuid,
    diff: &serde_json::Value,
    affected: &serde_json::Value,
) -> Result<(), DbError> {
    sqlx::query("INSERT INTO curriculum_updates (id, school_id, programme_id, document_id, diff, affected) VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT DO NOTHING")
        .bind(Uuid::new_v4())
        .bind(school_id)
        .bind(programme_id)
        .bind(document_id)
        .bind(Json(diff))
        .bind(Json(affected))
        .execute(conn)
        .await?;
    Ok(())
}

/// Pending updates in the current tenant (RLS), newest first.
pub async fn pending(conn: &mut PgConnection) -> Result<Vec<Update>, DbError> {
    let rows = sqlx::query(
        "SELECT u.id AS uid, u.programme_id, c.id AS class_id, c.name AS class_name, c.teacher_id, u.diff, u.affected, u.created_at, \
         d.id, d.subject, d.school_type, d.version, d.title, d.source_url, d.published, d.sections, \
         d.extended_standalone \
         FROM curriculum_updates u JOIN programmes p ON p.id = u.programme_id JOIN classes c ON c.id = p.class_id \
         JOIN curriculum_documents d ON d.id = u.document_id WHERE u.status = 'pending' ORDER BY u.created_at DESC",
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| Update {
            id: r.get("uid"),
            programme_id: r.get("programme_id"),
            class_id: r.get("class_id"),
            class_name: r.get("class_name"),
            teacher_id: r.get("teacher_id"),
            document: doc(r),
            diff: r.get::<Json<serde_json::Value>, _>("diff").0,
            affected: r.get::<Json<serde_json::Value>, _>("affected").0,
            created_at: r.get("created_at"),
        })
        .collect())
}

/// Decide an update (approved | dismissed). Returns false when it is not pending.
pub async fn decide(conn: &mut PgConnection, id: Uuid, status: &str) -> Result<bool, DbError> {
    let res = sqlx::query("UPDATE curriculum_updates SET status = $2, decided_at = now() WHERE id = $1 AND status = 'pending'").bind(id).bind(status).execute(conn).await?;
    Ok(res.rows_affected() == 1)
}
