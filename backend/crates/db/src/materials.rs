//! Unit materials. Teacher-edited materials are never overwritten by regeneration.

use crate::DbError;
use domain::materials::UnitMaterials;
use serde::Serialize;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Stored materials of one unit.
#[derive(Debug, Clone, Serialize)]
pub struct MaterialsItem {
    /// Unit index.
    pub unit_index: i32,
    /// Content.
    pub content: UnitMaterials,
    /// Produced by AI.
    pub ai_generated: bool,
    /// Changed by the teacher.
    pub edited: bool,
}

/// Store AI-generated materials (skipped when the teacher edited this unit).
pub async fn put_generated(
    conn: &mut PgConnection,
    school_id: Uuid,
    programme_id: Uuid,
    unit: i32,
    m: &UnitMaterials,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO unit_materials (id, school_id, programme_id, unit_index, content) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (programme_id, unit_index) DO UPDATE SET content = EXCLUDED.content, ai_generated = true, \
         updated_at = now() WHERE unit_materials.edited = false",
    )
    .bind(Uuid::new_v4())
    .bind(school_id)
    .bind(programme_id)
    .bind(unit)
    .bind(Json(m))
    .execute(conn)
    .await?;
    Ok(())
}

/// Teacher edit.
pub async fn update(
    conn: &mut PgConnection,
    programme_id: Uuid,
    unit: i32,
    m: &UnitMaterials,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE unit_materials SET content = $3, edited = true, updated_at = now() WHERE programme_id = $1 AND unit_index = $2",
    )
    .bind(programme_id)
    .bind(unit)
    .bind(Json(m))
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// All materials of a programme, by unit.
pub async fn list(
    conn: &mut PgConnection,
    programme_id: Uuid,
) -> Result<Vec<MaterialsItem>, DbError> {
    let rows = sqlx::query(
        "SELECT unit_index, content, ai_generated, edited FROM unit_materials WHERE programme_id = $1 ORDER BY unit_index",
    )
    .bind(programme_id)
    .fetch_all(conn)
    .await?;
    rows.iter()
        .map(|r| {
            let Json(content): Json<UnitMaterials> = r
                .try_get("content")
                .map_err(|e| DbError::Corrupt(e.to_string()))?;
            Ok(MaterialsItem {
                unit_index: r.get("unit_index"),
                content,
                ai_generated: r.get("ai_generated"),
                edited: r.get("edited"),
            })
        })
        .collect()
}

/// Remove all materials of a programme (new outline approved).
pub async fn clear(conn: &mut PgConnection, programme_id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM unit_materials WHERE programme_id = $1")
        .bind(programme_id)
        .execute(conn)
        .await?;
    Ok(())
}
