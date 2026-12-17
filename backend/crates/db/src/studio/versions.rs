//! Version history of studio materials and proposals (undo and restore, Phase 09). The previous
//! content is copied inside the caller's transaction before every change; 30 versions are kept.

use crate::DbError;
use chrono::{DateTime, Utc};
use domain::studio::Proposal;
use serde::Serialize;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Versions kept per material / proposal.
pub const KEEP: i64 = 30;

/// A stored version (content returned only on restore).
#[derive(Debug, Clone, Serialize)]
pub struct Version {
    /// Id.
    pub id: Uuid,
    /// ai | teacher | restore
    pub source: String,
    /// When it was replaced.
    pub created_at: DateTime<Utc>,
}

/// Copy the current content of a material into its history (no-op when it does not exist).
pub async fn snapshot(conn: &mut PgConnection, design_id: Uuid, kind: &str) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO lesson_material_versions (id, design_id, school_id, kind, content, source) \
         SELECT $3, design_id, school_id, kind, content, CASE WHEN edited THEN 'teacher' ELSE 'ai' END \
         FROM lesson_materials WHERE design_id = $1 AND kind = $2",
    )
    .bind(design_id)
    .bind(kind)
    .bind(Uuid::new_v4())
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "DELETE FROM lesson_material_versions WHERE design_id = $1 AND kind = $2 AND id NOT IN \
         (SELECT id FROM lesson_material_versions WHERE design_id = $1 AND kind = $2 ORDER BY created_at DESC LIMIT $3)",
    )
    .bind(design_id)
    .bind(kind)
    .bind(KEEP)
    .execute(conn)
    .await?;
    Ok(())
}

/// History of a material, newest first.
pub async fn list(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
) -> Result<Vec<Version>, DbError> {
    let rows = sqlx::query("SELECT id, source, created_at FROM lesson_material_versions WHERE design_id = $1 AND kind = $2 ORDER BY created_at DESC")
        .bind(design_id)
        .bind(kind)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .iter()
        .map(|r| Version {
            id: r.get("id"),
            source: r.get("source"),
            created_at: r.get("created_at"),
        })
        .collect())
}

/// Content and source of one material version (`None` = newest).
pub async fn content(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    id: Option<Uuid>,
) -> Result<Option<(Uuid, serde_json::Value, String)>, DbError> {
    let row = sqlx::query(
        "SELECT id, content, source FROM lesson_material_versions WHERE design_id = $1 AND kind = $2 \
         AND ($3::uuid IS NULL OR id = $3) ORDER BY created_at DESC LIMIT 1",
    )
    .bind(design_id)
    .bind(kind)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|r| {
        let Json(c): Json<serde_json::Value> = r.get("content");
        (r.get("id"), c, r.get("source"))
    }))
}

/// Remove one version (the newest one after an undo).
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM lesson_material_versions WHERE id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM lesson_design_versions WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Copy the current proposal into its history (no-op without a proposal).
pub async fn snapshot_proposal(conn: &mut PgConnection, design_id: Uuid) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO lesson_design_versions (id, design_id, school_id, proposal, source) \
         SELECT $2, id, school_id, proposal, CASE WHEN proposal_edited THEN 'teacher' ELSE 'ai' END \
         FROM lesson_designs WHERE id = $1 AND proposal IS NOT NULL",
    )
    .bind(design_id)
    .bind(Uuid::new_v4())
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM lesson_design_versions WHERE design_id = $1 AND id NOT IN (SELECT id FROM lesson_design_versions WHERE design_id = $1 ORDER BY created_at DESC LIMIT $2)")
        .bind(design_id)
        .bind(KEEP)
        .execute(conn)
        .await?;
    Ok(())
}

/// Proposal history, newest first.
pub async fn list_proposal(
    conn: &mut PgConnection,
    design_id: Uuid,
) -> Result<Vec<Version>, DbError> {
    let rows = sqlx::query("SELECT id, source, created_at FROM lesson_design_versions WHERE design_id = $1 ORDER BY created_at DESC").bind(design_id).fetch_all(conn).await?;
    Ok(rows
        .iter()
        .map(|r| Version {
            id: r.get("id"),
            source: r.get("source"),
            created_at: r.get("created_at"),
        })
        .collect())
}

/// One stored proposal.
pub async fn proposal(
    conn: &mut PgConnection,
    design_id: Uuid,
    id: Uuid,
) -> Result<Option<Proposal>, DbError> {
    let row =
        sqlx::query("SELECT proposal FROM lesson_design_versions WHERE design_id = $1 AND id = $2")
            .bind(design_id)
            .bind(id)
            .fetch_optional(conn)
            .await?;
    row.map(|r| {
        r.try_get::<Json<Proposal>, _>("proposal")
            .map(|j| j.0)
            .map_err(|e| DbError::Corrupt(e.to_string()))
    })
    .transpose()
}
