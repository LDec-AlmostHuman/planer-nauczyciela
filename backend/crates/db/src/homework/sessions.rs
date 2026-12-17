//! Phase 23 Stage 2, step H2: a pupil's session after class code + register number + PIN - a
//! random token, stored as its SHA-256, for one day. It names a seat, never a person.

use crate::DbError;
use crate::homework::seats::Seat;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// Start a session for a seat.
pub async fn start(
    conn: &mut PgConnection,
    seat: &Seat,
    token_hash: &[u8],
    expires_at: DateTime<Utc>,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO pupil_sessions (token_hash, school_id, seat_id, expires_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(token_hash)
    .bind(seat.school_id)
    .bind(seat.id)
    .bind(expires_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// The seat of a live session (system transaction: the pupil has no school yet).
pub async fn seat_of(
    conn: &mut PgConnection,
    token_hash: &[u8],
    now: DateTime<Utc>,
) -> Result<Option<Seat>, DbError> {
    let row = sqlx::query(
        "SELECT s.id, s.school_id, s.class_id, s.number, s.pin_hash, s.created_at \
         FROM pupil_sessions p JOIN pupil_seats s ON s.id = p.seat_id \
         WHERE p.token_hash = $1 AND p.expires_at > $2",
    )
    .bind(token_hash)
    .bind(now)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(crate::homework::seats::map))
}

/// End one session.
pub async fn end(conn: &mut PgConnection, token_hash: &[u8]) -> Result<(), DbError> {
    sqlx::query("DELETE FROM pupil_sessions WHERE token_hash = $1")
        .bind(token_hash)
        .execute(conn)
        .await?;
    Ok(())
}

/// End every session of a seat (a new PIN).
pub async fn end_all(conn: &mut PgConnection, seat_id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM pupil_sessions WHERE seat_id = $1")
        .bind(seat_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Remove expired sessions (system transaction, the hourly clean-up).
pub async fn cleanup(conn: &mut PgConnection, now: DateTime<Utc>) -> Result<u64, DbError> {
    Ok(
        sqlx::query("DELETE FROM pupil_sessions WHERE expires_at <= $1")
            .bind(now)
            .execute(conn)
            .await?
            .rows_affected(),
    )
}
