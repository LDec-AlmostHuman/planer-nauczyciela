//! Files kept with a class (Phase 16): the teacher's own "rozkład materiału" as a scan, photo or
//! document. Bytes live in Postgres (small files, at most a few per class).

use crate::pool::DbError;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// File metadata (the bytes are read only for downloads).
#[derive(Debug, Clone, Serialize)]
pub struct ClassFile {
    /// Id.
    pub id: Uuid,
    /// Original file name.
    pub file_name: String,
    /// MIME type (from the extension).
    pub content_type: String,
    /// Size in bytes.
    pub size: i32,
    /// Upload time.
    pub created_at: DateTime<Utc>,
}

/// New file.
pub struct NewFile<'a> {
    /// File name.
    pub file_name: &'a str,
    /// MIME type.
    pub content_type: &'a str,
    /// Bytes.
    pub data: &'a [u8],
}

/// Files of a class, oldest first.
pub async fn list(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<ClassFile>, DbError> {
    let rows = sqlx::query(
        "SELECT id, file_name, content_type, size, created_at FROM class_files WHERE class_id = $1 ORDER BY created_at",
    )
    .bind(class_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| ClassFile {
            id: r.get("id"),
            file_name: r.get("file_name"),
            content_type: r.get("content_type"),
            size: r.get("size"),
            created_at: r.get("created_at"),
        })
        .collect())
}

/// Store a file; returns its id.
pub async fn insert(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    f: &NewFile<'_>,
) -> Result<Uuid, DbError> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO class_files (id, school_id, class_id, file_name, content_type, size, data) VALUES ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(id)
    .bind(school_id)
    .bind(class_id)
    .bind(f.file_name)
    .bind(f.content_type)
    .bind(i32::try_from(f.data.len()).unwrap_or(i32::MAX))
    .bind(f.data)
    .execute(conn)
    .await?;
    Ok(id)
}

/// Name, type and bytes of one file of the class.
pub async fn get(
    conn: &mut PgConnection,
    class_id: Uuid,
    id: Uuid,
) -> Result<Option<(String, String, Vec<u8>)>, DbError> {
    let row = sqlx::query(
        "SELECT file_name, content_type, data FROM class_files WHERE class_id = $1 AND id = $2",
    )
    .bind(class_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|r| (r.get("file_name"), r.get("content_type"), r.get("data"))))
}

/// Delete one file of the class; false when it does not exist.
pub async fn delete(conn: &mut PgConnection, class_id: Uuid, id: Uuid) -> Result<bool, DbError> {
    let r = sqlx::query("DELETE FROM class_files WHERE class_id = $1 AND id = $2")
        .bind(class_id)
        .bind(id)
        .execute(conn)
        .await?;
    Ok(r.rows_affected() > 0)
}
