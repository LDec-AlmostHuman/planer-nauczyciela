//! Installation-wide key/value state.

use crate::DbError;
use chrono::NaiveDate;
use sqlx::PgConnection;

/// Key for the licence clock guard.
pub const CLOCK_LAST_SEEN: &str = "licence.clock.last_seen";

/// Read a value.
pub async fn get(conn: &mut PgConnection, key: &str) -> Result<Option<String>, DbError> {
    Ok(
        sqlx::query_scalar("SELECT value FROM system_state WHERE key = $1")
            .bind(key)
            .fetch_optional(conn)
            .await?,
    )
}

/// Write a value.
pub async fn set(conn: &mut PgConnection, key: &str, value: &str) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO system_state (key, value) VALUES ($1, $2) \
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
    )
    .bind(key)
    .bind(value)
    .execute(conn)
    .await?;
    Ok(())
}

/// Read the clock guard date.
pub async fn clock_last_seen(conn: &mut PgConnection) -> Result<Option<NaiveDate>, DbError> {
    Ok(get(conn, CLOCK_LAST_SEEN)
        .await?
        .and_then(|v| v.parse().ok()))
}

/// Delete a value (clock reset via admin CLI).
pub async fn delete(conn: &mut PgConnection, key: &str) -> Result<(), DbError> {
    sqlx::query("DELETE FROM system_state WHERE key = $1")
        .bind(key)
        .execute(conn)
        .await?;
    Ok(())
}
