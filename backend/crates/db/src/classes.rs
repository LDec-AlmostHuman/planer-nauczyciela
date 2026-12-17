//! Classes. The calendar input is stored as JSON; the schedule is computed on read.

use crate::DbError;
use domain::{ClassData, ClassInput};
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

const SELECT: &str = "SELECT c.id, c.teacher_id, u.full_name AS teacher_name, c.name, c.subject, c.subject_name, \
    c.school_type, c.study_form, c.grade, c.profile, c.qualification, c.voivodeship, c.school_year, \
    c.cohort, c.graduating, c.curriculum_version, c.calendar, c.created_at, c.updated_at, c.demo_roster, c.studio_profile, \
    c.moved_to, c.moved_notice_hidden, c.archived_at, n.school_year AS next_school_year, c.school_name, c.variant, c.dzialy \
    FROM classes c JOIN users u ON u.id = c.teacher_id LEFT JOIN classes n ON n.id = c.moved_to";

fn map(r: &PgRow) -> Result<ClassData, DbError> {
    let cohort: String = r.get("cohort");
    let cohort = serde_json::from_value(serde_json::Value::String(cohort))
        .map_err(|e| DbError::Corrupt(e.to_string()))?;
    let Json(calendar) = r
        .try_get("calendar")
        .map_err(|e| DbError::Corrupt(e.to_string()))?;
    let grade: i16 = r.get("grade");
    Ok(ClassData {
        id: r.get("id"),
        teacher_id: r.get("teacher_id"),
        teacher_name: r.get("teacher_name"),
        input: ClassInput {
            name: r.get("name"),
            subject: r.get("subject"),
            subject_name: r.get("subject_name"),
            school_type: r.get("school_type"),
            study_form: r.get("study_form"),
            grade: u8::try_from(grade).unwrap_or(0),
            profile: r.get("profile"),
            qualification: r.get("qualification"),
            variant: r.get("variant"),
            voivodeship: r.get("voivodeship"),
            school_year: r.get("school_year"),
            cohort,
            graduating: r.get("graduating"),
            curriculum_version: r.get("curriculum_version"),
            calendar,
            school_name: r.get("school_name"),
        },
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
        demo_roster: r
            .try_get::<Option<Json<Vec<String>>>, _>("demo_roster")
            .map_err(|e| DbError::Corrupt(e.to_string()))?
            .map(|j| j.0),
        studio_profile: r
            .try_get::<Option<Json<domain::studio::ClassProfile>>, _>("studio_profile")
            .map_err(|e| DbError::Corrupt(e.to_string()))?
            .map(|j| j.0),
        // Phase 24 D: the copy for the next school year, and the archive.
        next_year: r
            .get::<Option<Uuid>, _>("moved_to")
            .map(|id| domain::class::NextYear {
                id,
                school_year: r
                    .get::<Option<String>, _>("next_school_year")
                    .unwrap_or_default(),
                notice: !r.get::<bool, _>("moved_notice_hidden"),
            }),
        archived: r
            .get::<Option<chrono::DateTime<chrono::Utc>>, _>("archived_at")
            .is_some(),
        // Phase 25 B4: "Działy w tym roku".
        dzialy: r
            .try_get::<Option<Json<domain::plan::dzialy::ChosenDzialy>>, _>("dzialy")
            .map_err(|e| DbError::Corrupt(e.to_string()))?
            .map(|j| j.0),
    })
}

fn cohort_str(c: &ClassInput) -> &'static str {
    match c.cohort {
        calendar::defaults::Cohort::Sep => "sep",
        calendar::defaults::Cohort::Feb => "feb",
    }
}

/// Insert a class and return its id.
pub async fn create(
    conn: &mut PgConnection,
    school_id: Uuid,
    teacher_id: Uuid,
    c: &ClassInput,
) -> Result<Uuid, DbError> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO classes (id, school_id, teacher_id, name, subject, school_type, study_form, grade, \
         profile, qualification, voivodeship, school_year, cohort, graduating, curriculum_version, calendar, \
         subject_name, school_name, variant) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19)",
    )
    .bind(id)
    .bind(school_id)
    .bind(teacher_id)
    .bind(&c.name)
    .bind(&c.subject)
    .bind(&c.school_type)
    .bind(&c.study_form)
    .bind(i16::from(c.grade))
    .bind(&c.profile)
    .bind(&c.qualification)
    .bind(&c.voivodeship)
    .bind(&c.school_year)
    .bind(cohort_str(c))
    .bind(c.graduating)
    .bind(&c.curriculum_version)
    .bind(Json(&c.calendar))
    .bind(&c.subject_name)
    .bind(&c.school_name)
    .bind(&c.variant)
    .execute(conn)
    .await?;
    Ok(id)
}

/// Replace the editable fields of a class.
pub async fn update(conn: &mut PgConnection, id: Uuid, c: &ClassInput) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE classes SET name=$2, subject=$3, school_type=$4, study_form=$5, grade=$6, profile=$7, \
         qualification=$8, voivodeship=$9, school_year=$10, cohort=$11, graduating=$12, \
         curriculum_version=$13, calendar=$14, subject_name=$15, school_name=$16, variant=$17, updated_at=now() WHERE id=$1",
    )
    .bind(id)
    .bind(&c.name)
    .bind(&c.subject)
    .bind(&c.school_type)
    .bind(&c.study_form)
    .bind(i16::from(c.grade))
    .bind(&c.profile)
    .bind(&c.qualification)
    .bind(&c.voivodeship)
    .bind(&c.school_year)
    .bind(cohort_str(c))
    .bind(c.graduating)
    .bind(&c.curriculum_version)
    .bind(Json(&c.calendar))
    .bind(&c.subject_name)
    .bind(&c.school_name)
    .bind(&c.variant)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// Fetch one class (tenant scope applies).
pub async fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<ClassData>, DbError> {
    let row = sqlx::query(&format!("{SELECT} WHERE c.id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?;
    row.as_ref().map(map).transpose()
}

/// List classes of a school, optionally only one teacher's.
pub async fn list(
    conn: &mut PgConnection,
    school_id: Uuid,
    teacher: Option<Uuid>,
) -> Result<Vec<ClassData>, DbError> {
    let rows = sqlx::query(&format!(
        "{SELECT} WHERE c.school_id = $1 AND ($2::uuid IS NULL OR c.teacher_id = $2) ORDER BY c.school_year DESC, c.name"
    ))
    .bind(school_id)
    .bind(teacher)
    .fetch_all(conn)
    .await?;
    rows.iter().map(map).collect()
}

/// Delete a class.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM classes WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// Demo only: store the fictional roster of the showcase class (`portalctl seed-demo`).
/// Phase 25 B4 (2026-12-12): the działy the class covers this school year (none: every dział).
pub async fn set_dzialy(
    conn: &mut PgConnection,
    id: Uuid,
    dzialy: Option<&domain::plan::dzialy::ChosenDzialy>,
) -> Result<(), DbError> {
    sqlx::query("UPDATE classes SET dzialy = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(dzialy.map(Json))
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn set_demo_roster(
    conn: &mut PgConnection,
    id: Uuid,
    names: &[String],
) -> Result<(), DbError> {
    sqlx::query("UPDATE classes SET demo_roster = $2 WHERE id = $1")
        .bind(id)
        .bind(Json(names))
        .execute(conn)
        .await?;
    Ok(())
}

/// Demo only: ids of a teacher's classes with a given name (re-seeding replaces them).
pub async fn ids_by_name(
    conn: &mut PgConnection,
    teacher_id: Uuid,
    name: &str,
) -> Result<Vec<Uuid>, DbError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM classes WHERE teacher_id = $1 AND name = $2")
            .bind(teacher_id)
            .bind(name)
            .fetch_all(conn)
            .await?,
    )
}
