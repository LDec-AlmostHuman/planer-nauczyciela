//! Lesson designs: request, status, proposal and alternatives. Field updates added in later
//! phases (impacts, review, request) are in `design_updates` (re-exported here).

pub use super::design_updates::*;

use super::versions::snapshot_proposal;
use crate::DbError;
use chrono::{DateTime, Utc};
use domain::studio::{DesignInput, Impact, Proposal};
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Stored design.
#[derive(Debug, Clone, Serialize)]
pub struct Design {
    /// Id.
    pub id: Uuid,
    /// School.
    #[serde(skip)]
    pub school_id: Uuid,
    /// Owner.
    pub teacher_id: Uuid,
    /// Request.
    #[serde(flatten)]
    pub input: DesignInput,
    /// draft | proposed | approved | materials_ready
    pub status: String,
    /// Chosen proposal.
    pub proposal: Option<Proposal>,
    /// Alternatives to choose from.
    pub variants: Vec<Proposal>,
    /// Places to check after the last material edit (Phase 09).
    pub impacts: Vec<Impact>,
    /// Last AI review of the pack (`{created_at, issues}`).
    pub review: Option<serde_json::Value>,
    /// Phase 21: when "Generuj dokumenty końcowe" last built the whole pack.
    pub final_at: Option<DateTime<Utc>>,
    /// Phase 22: prepared in the teacher's own ChatGPT or Claude chat (`studio::chat`).
    pub via_chat: bool,
    /// Created.
    pub created_at: DateTime<Utc>,
    /// Updated.
    pub updated_at: DateTime<Utc>,
}

const COLS: &str = "id, school_id, teacher_id, input, status, proposal, variants, impacts, review, final_at, via_chat, created_at, updated_at";

fn map(r: &PgRow) -> Result<Design, DbError> {
    let c = |e: sqlx::Error| DbError::Corrupt(e.to_string());
    let Json(mut input): Json<DesignInput> = r.try_get("input").map_err(c)?;
    // Phase 24 A: lessons saved before the one "Dostosuj" taxonomy read in its terms.
    domain::studio::taxonomy::normalize(&mut input);
    let proposal: Option<Json<Proposal>> = r.try_get("proposal").map_err(c)?;
    let Json(variants): Json<Vec<Proposal>> = r.try_get("variants").map_err(c)?;
    let Json(impacts): Json<Vec<Impact>> = r.try_get("impacts").map_err(c)?;
    let review: Option<Json<serde_json::Value>> = r.try_get("review").map_err(c)?;
    Ok(Design {
        id: r.get("id"),
        school_id: r.get("school_id"),
        teacher_id: r.get("teacher_id"),
        input,
        status: r.get("status"),
        proposal: proposal.map(|j| j.0),
        variants,
        impacts,
        review: review.map(|j| j.0),
        final_at: r.get("final_at"),
        via_chat: r.get("via_chat"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    })
}

/// Create a design (status draft).
pub async fn create(
    conn: &mut PgConnection,
    school_id: Uuid,
    teacher_id: Uuid,
    input: &DesignInput,
) -> Result<Uuid, DbError> {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO lesson_designs (id, school_id, teacher_id, class_id, lesson_id, input, status) VALUES ($1,$2,$3,$4,$5,$6,'draft')")
        .bind(id)
        .bind(school_id)
        .bind(teacher_id)
        .bind(input.class_id)
        .bind(input.lesson_id)
        .bind(Json(input))
        .execute(conn)
        .await?;
    Ok(id)
}

/// One design.
pub async fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<Design>, DbError> {
    let row = sqlx::query(&format!("SELECT {COLS} FROM lesson_designs WHERE id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?;
    row.as_ref().map(map).transpose()
}

/// A teacher's designs, newest first.
pub async fn list(conn: &mut PgConnection, teacher_id: Uuid) -> Result<Vec<Design>, DbError> {
    let rows = sqlx::query(&format!(
        "SELECT {COLS} FROM lesson_designs WHERE teacher_id = $1 ORDER BY created_at DESC"
    ))
    .bind(teacher_id)
    .fetch_all(conn)
    .await?;
    rows.iter().map(map).collect()
}

/// Store proposals: one -> chosen proposal; several -> alternatives (proposal cleared).
pub async fn set_proposals(
    conn: &mut PgConnection,
    id: Uuid,
    proposals: &[Proposal],
) -> Result<(), DbError> {
    let (proposal, variants): (Option<&Proposal>, &[Proposal]) = if proposals.len() == 1 {
        (proposals.first(), &[])
    } else {
        (None, proposals)
    };
    snapshot_proposal(conn, id).await?;
    sqlx::query("UPDATE lesson_designs SET proposal = $2, variants = $3, proposal_edited = false, status = 'proposed', updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(proposal.map(Json))
        .bind(Json(variants))
        .execute(conn)
        .await?;
    Ok(())
}

/// Replace the proposal (teacher edit, restore or chosen alternative); alternatives are cleared
/// and the previous proposal goes to the history.
pub async fn set_proposal(
    conn: &mut PgConnection,
    id: Uuid,
    p: &Proposal,
    teacher: bool,
) -> Result<(), DbError> {
    snapshot_proposal(conn, id).await?;
    sqlx::query("UPDATE lesson_designs SET proposal = $2, variants = '[]', proposal_edited = $3, status = 'proposed', updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(Json(p))
        .bind(teacher)
        .execute(conn)
        .await?;
    Ok(())
}

/// Change the status.
pub async fn set_status(conn: &mut PgConnection, id: Uuid, status: &str) -> Result<(), DbError> {
    sqlx::query("UPDATE lesson_designs SET status = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(status)
        .execute(conn)
        .await?;
    Ok(())
}

/// Delete a design (materials and jobs cascade).
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM lesson_designs WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Designs prepared from a year-plan lesson.
pub async fn for_lesson(conn: &mut PgConnection, lesson_id: Uuid) -> Result<Option<Uuid>, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM lesson_designs WHERE lesson_id = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(lesson_id)
    .fetch_optional(conn)
    .await?)
}

/// Phase 22 (C5): the teacher's designs on the lessons of a year plan, newest first, as
/// (lesson, design).
pub async fn of_programme(
    conn: &mut PgConnection,
    teacher_id: Uuid,
    programme_id: Uuid,
) -> Result<Vec<(Uuid, Uuid)>, DbError> {
    let rows = sqlx::query(
        "SELECT d.lesson_id, d.id FROM lesson_designs d JOIN lessons l ON l.id = d.lesson_id \
         WHERE l.programme_id = $1 AND d.teacher_id = $2 ORDER BY d.created_at DESC",
    )
    .bind(programme_id)
    .bind(teacher_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.iter().map(|r| (r.get(0), r.get(1))).collect())
}
