//! Append-only audit log.

use crate::DbError;
use sqlx::PgConnection;
use uuid::Uuid;

/// Record an action.
pub async fn record(
    conn: &mut PgConnection,
    school_id: Option<Uuid>,
    user_id: Option<Uuid>,
    action: &str,
    detail: serde_json::Value,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO audit_log (school_id, user_id, action, detail) VALUES ($1, $2, $3, $4)",
    )
    .bind(school_id)
    .bind(user_id)
    .bind(action)
    .bind(detail)
    .execute(conn)
    .await?;
    Ok(())
}

/// Export a school's audit log as JSON rows (data exit).
pub async fn export(
    conn: &mut PgConnection,
    school_id: Uuid,
) -> Result<Vec<serde_json::Value>, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT jsonb_build_object('action', action, 'detail', detail, 'at', at, 'user_id', user_id) \
         FROM audit_log WHERE school_id = $1 ORDER BY at",
    )
    .bind(school_id)
    .fetch_all(conn)
    .await?)
}
