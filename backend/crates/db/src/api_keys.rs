//! API keys: only the SHA-256 hash and a short display prefix are stored.

use crate::DbError;
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Key metadata (never the key itself).
#[derive(Debug, Clone, Serialize)]
pub struct ApiKey {
    /// Id.
    pub id: Uuid,
    /// Label given by the admin.
    pub name: String,
    /// First characters, for recognition.
    pub prefix: String,
    /// Created.
    pub created_at: DateTime<Utc>,
    /// Last use.
    pub last_used_at: Option<DateTime<Utc>>,
    /// Revocation time.
    pub revoked_at: Option<DateTime<Utc>>,
}

fn map(r: &PgRow) -> ApiKey {
    ApiKey {
        id: r.get("id"),
        name: r.get("name"),
        prefix: r.get("prefix"),
        created_at: r.get("created_at"),
        last_used_at: r.get("last_used_at"),
        revoked_at: r.get("revoked_at"),
    }
}

/// Store a new key.
pub async fn create(
    conn: &mut PgConnection,
    school_id: Uuid,
    name: &str,
    prefix: &str,
    hash: &[u8],
    by: Uuid,
) -> Result<ApiKey, DbError> {
    let row = sqlx::query(
        "INSERT INTO api_keys (id, school_id, name, prefix, key_hash, created_by) VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, name, prefix, created_at, last_used_at, revoked_at",
    )
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(name)
    .bind(prefix)
    .bind(hash)
    .bind(by)
    .fetch_one(conn)
    .await?;
    Ok(map(&row))
}

/// Keys of a school (newest first).
pub async fn list(conn: &mut PgConnection, school_id: Uuid) -> Result<Vec<ApiKey>, DbError> {
    let rows = sqlx::query(
        "SELECT id, name, prefix, created_at, last_used_at, revoked_at FROM api_keys WHERE school_id = $1 ORDER BY created_at DESC",
    )
    .bind(school_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(map).collect())
}

/// Revoke a key.
pub async fn revoke(conn: &mut PgConnection, id: Uuid) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE api_keys SET revoked_at = now() WHERE id = $1 AND revoked_at IS NULL")
            .bind(id)
            .execute(conn)
            .await?;
    Ok(res.rows_affected() == 1)
}

/// Resolve an active key to (key id, school id) and record its use (system transaction).
pub async fn authenticate(
    conn: &mut PgConnection,
    hash: &[u8],
) -> Result<Option<(Uuid, Uuid)>, DbError> {
    let row = sqlx::query(
        "UPDATE api_keys SET last_used_at = now() WHERE key_hash = $1 AND revoked_at IS NULL RETURNING id, school_id",
    )
    .bind(hash)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|r| (r.get("id"), r.get("school_id"))))
}
