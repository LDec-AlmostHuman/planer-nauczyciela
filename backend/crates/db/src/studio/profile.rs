//! Anonymous class profile used by the lesson studio (no student names - CR-01).

use crate::DbError;
use domain::studio::ClassProfile;
use sqlx::PgConnection;
use sqlx::types::Json;
use uuid::Uuid;

/// Save a class's studio profile.
pub async fn set(
    conn: &mut PgConnection,
    class_id: Uuid,
    profile: &ClassProfile,
) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE classes SET studio_profile = $2, updated_at = now() WHERE id = $1")
            .bind(class_id)
            .bind(Json(profile))
            .execute(conn)
            .await?;
    Ok(res.rows_affected() == 1)
}
