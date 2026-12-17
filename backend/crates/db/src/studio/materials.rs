//! Studio materials. Teacher-edited materials are kept when the pack is regenerated; every
//! content change first stores the previous content as a version (Phase 09 undo/history);
//! locked materials and locked items are protected by the callers (worker and API).

use super::versions::snapshot;
use crate::DbError;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// One material of a design.
#[derive(Debug, Clone, Serialize)]
pub struct Material {
    /// Kind.
    pub kind: String,
    /// Content (shape depends on kind).
    pub content: serde_json::Value,
    /// Produced by AI.
    pub ai_generated: bool,
    /// Changed by the teacher.
    pub edited: bool,
    /// Whole material locked by the teacher.
    pub locked: bool,
    /// Locked items (JSON pointers).
    pub locked_items: Vec<String>,
    /// Number of stored earlier versions.
    pub versions: i64,
    /// Phase 21: approved by the teacher; any later change makes it a draft again.
    pub approved: bool,
    /// Phase 21: why a document of the material could not be built (`{file, detail}`).
    pub doc_error: Option<serde_json::Value>,
    /// Phase 21: the documents were not built since the last change.
    #[serde(skip)]
    pub doc_stale: bool,
    /// Last content change (the document check is tied to it).
    #[serde(skip)]
    pub updated_at: DateTime<Utc>,
}

const SELECT: &str = "SELECT m.kind, m.content, m.ai_generated, m.edited, m.locked, m.locked_items, \
    (SELECT count(*) FROM lesson_material_versions v WHERE v.design_id = m.design_id AND v.kind = m.kind) AS versions, \
    m.approved, m.doc_error, m.updated_at, m.doc_checked_at IS DISTINCT FROM m.updated_at AS doc_stale \
    FROM lesson_materials m";

fn map(r: &PgRow) -> Material {
    let Json(content): Json<serde_json::Value> = r.get("content");
    let Json(locked_items): Json<Vec<String>> = r.get("locked_items");
    let doc_error: Option<Json<serde_json::Value>> = r.get("doc_error");
    Material {
        kind: r.get("kind"),
        content,
        ai_generated: r.get("ai_generated"),
        edited: r.get("edited"),
        locked: r.get("locked"),
        locked_items,
        versions: r.get("versions"),
        approved: r.get("approved"),
        doc_error: doc_error.map(|j| j.0),
        doc_stale: r.get("doc_stale"),
        updated_at: r.get("updated_at"),
    }
}

/// Store AI output for a whole material (skipped when the teacher edited it, unless `force`).
pub async fn put_generated(
    conn: &mut PgConnection,
    school_id: Uuid,
    design_id: Uuid,
    kind: &str,
    content: &serde_json::Value,
    force: bool,
) -> Result<(), DbError> {
    if let Some(current) = get(conn, design_id, kind).await? {
        if current.edited && !force {
            return Ok(());
        }
        snapshot(conn, design_id, kind).await?;
    }
    sqlx::query(
        "INSERT INTO lesson_materials (design_id, school_id, kind, content) VALUES ($1,$2,$3,$4) \
         ON CONFLICT (design_id, kind) DO UPDATE SET content = EXCLUDED.content, ai_generated = true, edited = false, \
         approved = false, updated_at = now() WHERE lesson_materials.edited = false OR $5",
    )
    .bind(design_id)
    .bind(school_id)
    .bind(kind)
    .bind(Json(content))
    .bind(force)
    .execute(conn)
    .await?;
    Ok(())
}

/// Replace the content of an existing material, keeping the old one as a version.
/// `teacher` marks the material as edited (AI item changes keep the flag as it was).
pub async fn replace(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    content: &serde_json::Value,
    teacher: bool,
) -> Result<bool, DbError> {
    snapshot(conn, design_id, kind).await?;
    let res = sqlx::query("UPDATE lesson_materials SET content = $3, edited = edited OR $4, approved = false, updated_at = now() WHERE design_id = $1 AND kind = $2")
        .bind(design_id)
        .bind(kind)
        .bind(Json(content))
        .bind(teacher)
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// One material.
pub async fn get(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
) -> Result<Option<Material>, DbError> {
    let row = sqlx::query(&format!("{SELECT} WHERE m.design_id = $1 AND m.kind = $2"))
        .bind(design_id)
        .bind(kind)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// Materials of a design, in pack order.
pub async fn list(conn: &mut PgConnection, design_id: Uuid) -> Result<Vec<Material>, DbError> {
    let rows = sqlx::query(&format!("{SELECT} WHERE m.design_id = $1"))
        .bind(design_id)
        .fetch_all(conn)
        .await?;
    let mut out: Vec<Material> = rows.iter().map(map).collect();
    out.sort_by_key(|m| domain::studio::ALL_KINDS.iter().position(|k| *k == m.kind));
    Ok(out)
}

/// Lock or unlock a whole material.
pub async fn set_locked(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    locked: bool,
) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE lesson_materials SET locked = $3 WHERE design_id = $1 AND kind = $2")
            .bind(design_id)
            .bind(kind)
            .bind(locked)
            .execute(conn)
            .await?;
    Ok(res.rows_affected() == 1)
}

/// Replace the list of locked items.
pub async fn set_locked_items(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    items: &[String],
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_materials SET locked_items = $3 WHERE design_id = $1 AND kind = $2")
        .bind(design_id)
        .bind(kind)
        .bind(Json(items))
        .execute(conn)
        .await?;
    Ok(())
}

/// Remove unlocked materials (a new proposal was approved); locked ones stay. Phase 20 (the pilot teacher:
/// "Historia wersji - skąd się biorą wersje"): each is kept in its version history first -
/// approving again used to lose the materials, including the teacher's edits.
pub async fn clear_unlocked(conn: &mut PgConnection, design_id: Uuid) -> Result<(), DbError> {
    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT kind FROM lesson_materials WHERE design_id = $1 AND NOT locked")
            .bind(design_id)
            .fetch_all(&mut *conn)
            .await?;
    for kind in &kinds {
        crate::studio::versions::snapshot(&mut *conn, design_id, kind).await?;
    }
    sqlx::query("DELETE FROM lesson_materials WHERE design_id = $1 AND NOT locked")
        .bind(design_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Set content without keeping the current one (undo: the version being restored is removed by
/// the caller, so repeated undo walks back through the history). `edited` comes from the
/// version's source, so undoing back to AI content marks the material as AI content again.
pub async fn set_content(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    content: &serde_json::Value,
    edited: bool,
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_materials SET content = $3, edited = $4, approved = false, updated_at = now() WHERE design_id = $1 AND kind = $2")
        .bind(design_id)
        .bind(kind)
        .bind(Json(content))
        .bind(edited)
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 27: the same content with its links to moved items corrected - no new version, and an
/// approved material stays approved; its documents are built again.
pub async fn set_links(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    content: &serde_json::Value,
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_materials SET content = $3, updated_at = now() WHERE design_id = $1 AND kind = $2")
        .bind(design_id)
        .bind(kind)
        .bind(Json(content))
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 21: approve a material, or make it a draft again.
pub async fn set_approved(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    approved: bool,
) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE lesson_materials SET approved = $3 WHERE design_id = $1 AND kind = $2")
            .bind(design_id)
            .bind(kind)
            .bind(approved)
            .execute(conn)
            .await?;
    Ok(res.rows_affected() == 1)
}

/// Phase 21: the result of building the material's documents for the content changed at
/// `checked` (nothing is stored when the content changed again in the meantime).
pub async fn set_doc_check(
    conn: &mut PgConnection,
    design_id: Uuid,
    kind: &str,
    checked: DateTime<Utc>,
    error: Option<&serde_json::Value>,
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_materials SET doc_error = $4, doc_checked_at = $3 WHERE design_id = $1 AND kind = $2 AND updated_at = $3")
        .bind(design_id)
        .bind(kind)
        .bind(checked)
        .bind(error.map(Json))
        .execute(conn)
        .await?;
    Ok(())
}
