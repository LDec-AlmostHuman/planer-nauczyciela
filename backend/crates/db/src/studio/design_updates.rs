//! Design field updates added in later phases: impacts and AI review (Phase 09), the request with
//! the students' summary (Phase 11), the time of the final documents (Phase 21).

use crate::DbError;
use domain::studio::{DesignInput, Impact};
use sqlx::PgConnection;
use sqlx::types::Json;
use uuid::Uuid;

/// Replace the impacts left by the last edit.
pub async fn set_impacts(
    conn: &mut PgConnection,
    id: Uuid,
    impacts: &[Impact],
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET impacts = $2 WHERE id = $1")
        .bind(id)
        .bind(Json(impacts))
        .execute(conn)
        .await?;
    Ok(())
}

/// Store the AI review of the pack.
pub async fn set_review(
    conn: &mut PgConnection,
    id: Uuid,
    review: &serde_json::Value,
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET review = $2 WHERE id = $1")
        .bind(id)
        .bind(Json(review))
        .execute(conn)
        .await?;
    Ok(())
}

/// Replace the request (Phase 11: the students' summary is added before the proposal).
pub async fn set_input(
    conn: &mut PgConnection,
    id: Uuid,
    input: &DesignInput,
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET input = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(Json(input))
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 21: "Generuj dokumenty końcowe" built the whole pack now.
pub async fn set_final(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET final_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 27: the proposal's pack with a material added later ("w formie oddzielnego pliku") -
/// the approved proposal itself is otherwise unchanged, so no version of it is kept.
pub async fn set_pack_scope(
    conn: &mut PgConnection,
    id: Uuid,
    scope: &[String],
) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET proposal = jsonb_set(proposal, '{pack_scope}', $2), updated_at = now() WHERE id = $1 AND proposal IS NOT NULL")
        .bind(id)
        .bind(Json(scope))
        .execute(conn)
        .await?;
    Ok(())
}
