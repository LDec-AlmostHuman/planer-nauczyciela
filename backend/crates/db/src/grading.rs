//! Grading storage (Phase 12, COMPLIANCE-REVIEW: CR-02): the school's scale and the assessments
//! of a class. Entries are in `grading_entries`.

use crate::DbError;
use domain::grading::Scale;
use domain::grading::entry::AssessmentInput;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// The school's scale (`None` until the admin saved one).
pub async fn scale(conn: &mut PgConnection, school_id: Uuid) -> Result<Option<Scale>, DbError> {
    let row =
        sqlx::query("SELECT name, rounding, thresholds FROM grading_scales WHERE school_id = $1")
            .bind(school_id)
            .fetch_optional(conn)
            .await?;
    Ok(row.map(|r| Scale {
        name: r.get("name"),
        rounding: r.get("rounding"),
        thresholds: r.get::<Json<_>, _>("thresholds").0,
    }))
}

/// Save the school's scale.
pub async fn set_scale(conn: &mut PgConnection, school_id: Uuid, s: &Scale) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO grading_scales (school_id, name, rounding, thresholds) VALUES ($1,$2,$3,$4) \
         ON CONFLICT (school_id) DO UPDATE SET name = EXCLUDED.name, rounding = EXCLUDED.rounding, \
         thresholds = EXCLUDED.thresholds, updated_at = now()",
    )
    .bind(school_id)
    .bind(&s.name)
    .bind(&s.rounding)
    .bind(Json(&s.thresholds))
    .execute(conn)
    .await?;
    Ok(())
}

/// A stored assessment.
#[derive(Debug, Clone, Serialize)]
pub struct Assessment {
    /// Id.
    pub id: Uuid,
    /// Class.
    pub class_id: Uuid,
    /// Definition.
    #[serde(flatten)]
    pub input: AssessmentInput,
    /// Studio design it came from.
    pub design_id: Option<Uuid>,
}

const COLS: &str =
    "id, class_id, title, date, category, area, kind, max_points, levels, weight, design_id";

fn map(r: &PgRow) -> Assessment {
    Assessment {
        id: r.get("id"),
        class_id: r.get("class_id"),
        input: AssessmentInput {
            title: r.get("title"),
            date: r.get("date"),
            category: r.get("category"),
            area: r.get("area"),
            kind: r.get("kind"),
            max_points: r.get("max_points"),
            levels: r.get::<Json<Vec<String>>, _>("levels").0,
            weight: r.get("weight"),
        },
        design_id: r.get("design_id"),
    }
}

/// Assessments of a class by date.
pub async fn list(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<Assessment>, DbError> {
    let rows = sqlx::query(&format!(
        "SELECT {COLS} FROM assessments WHERE class_id = $1 ORDER BY date, created_at"
    ))
    .bind(class_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(map).collect())
}

/// One assessment.
pub async fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<Assessment>, DbError> {
    let row = sqlx::query(&format!("SELECT {COLS} FROM assessments WHERE id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(map))
}

/// Create an assessment.
pub async fn create(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    a: &AssessmentInput,
    design_id: Option<Uuid>,
) -> Result<Uuid, DbError> {
    let id = Uuid::new_v4();
    sqlx::query(&format!("INSERT INTO assessments ({COLS}, school_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)"))
        .bind(id)
        .bind(class_id)
        .bind(a.title.trim())
        .bind(a.date)
        .bind(&a.category)
        .bind(&a.area)
        .bind(&a.kind)
        .bind(a.max_points)
        .bind(Json(&a.levels))
        .bind(a.weight)
        .bind(design_id)
        .bind(school_id)
        .execute(conn)
        .await?;
    Ok(id)
}

/// Change an assessment (kind and its scale stay - entries depend on them).
pub async fn update(conn: &mut PgConnection, id: Uuid, a: &AssessmentInput) -> Result<(), DbError> {
    sqlx::query("UPDATE assessments SET title = $2, date = $3, category = $4, area = $5, max_points = $6, levels = $7, weight = $8 WHERE id = $1")
        .bind(id)
        .bind(a.title.trim())
        .bind(a.date)
        .bind(&a.category)
        .bind(&a.area)
        .bind(a.max_points)
        .bind(Json(&a.levels))
        .bind(a.weight)
        .execute(conn)
        .await?;
    Ok(())
}

/// Delete an assessment with its entries.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM assessments WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}
