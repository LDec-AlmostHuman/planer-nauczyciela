//! Installed licences. The signed code is stored and re-verified on load, so a row edited
//! directly in the database does not grant access.

use crate::DbError;
use licence::{KeyRing, LicencePayload, decode_and_verify};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Store a verified licence. Re-installing the same licence id is a no-op.
pub async fn install(
    conn: &mut PgConnection,
    p: &LicencePayload,
    code: &str,
    installed_by: Option<Uuid>,
) -> Result<bool, DbError> {
    let kind = serde_json::to_value(p.kind).map_err(|e| DbError::Corrupt(e.to_string()))?;
    let res = sqlx::query(
        "INSERT INTO licences (id, school_id, kind, valid_from, valid_to, max_teachers, code, installed_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT (id) DO NOTHING",
    )
    .bind(p.licence_id)
    .bind(p.school_id)
    .bind(kind.as_str().unwrap_or_default())
    .bind(p.valid_from)
    .bind(p.valid_to)
    .bind(i32::try_from(p.max_teachers).unwrap_or(i32::MAX))
    .bind(code)
    .bind(installed_by)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// Load and re-verify all licences of a school. Rows that fail verification are skipped.
pub async fn load_verified(
    conn: &mut PgConnection,
    school_id: Uuid,
    ring: &KeyRing,
) -> Result<Vec<LicencePayload>, DbError> {
    let rows = sqlx::query("SELECT code FROM licences WHERE school_id = $1 ORDER BY valid_from")
        .bind(school_id)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .iter()
        .filter_map(|r| decode_and_verify(r.get::<String, _>("code").as_str(), ring).ok())
        .filter(|p| p.school_id == school_id)
        .collect())
}

/// Signed code of a licence covering `today` (sent to the gateway), if any.
pub async fn covering_code(
    conn: &mut PgConnection,
    school_id: Uuid,
    ring: &KeyRing,
    today: chrono::NaiveDate,
) -> Result<Option<String>, DbError> {
    let rows = sqlx::query(
        "SELECT code FROM licences WHERE school_id = $1 AND valid_from <= $2 AND valid_to >= $2",
    )
    .bind(school_id)
    .bind(today)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(|r| r.get::<String, _>("code")).find(|c| {
        decode_and_verify(c, ring).is_ok_and(|p| p.school_id == school_id && p.covers(today))
    }))
}
