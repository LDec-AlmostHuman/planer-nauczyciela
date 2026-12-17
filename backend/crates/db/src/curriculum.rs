//! Podstawa programowa reference data (global, versioned) - Phase 10. Update notifications per
//! programme are in `curriculum_updates`.

use crate::DbError;
use chrono::NaiveDate;
use domain::plan::curriculum::{CurriculumFile, OfficialRequirement, Section};
use domain::plan::readings::ReadingGroup;
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// A stored document (without requirements).
#[derive(Debug, Clone, Serialize)]
pub struct Document {
    /// Id.
    pub id: Uuid,
    /// Subject code.
    pub subject: String,
    /// School type code.
    pub school_type: String,
    /// Version label.
    pub version: String,
    /// Title.
    pub title: String,
    /// Source URL.
    pub source_url: String,
    /// Publication date.
    pub published: NaiveDate,
    /// Official headings (Phase 25); empty for a document converted before them.
    pub sections: Vec<Section>,
    /// The zakres rozszerzony stands alone (Phase 25, `CurriculumFile::extended_standalone`).
    pub extended_standalone: bool,
    /// The reading lists (Phase 25 B3); empty for a subject without, or a document loaded before.
    pub readings: Vec<ReadingGroup>,
}

pub(crate) const DOC: &str = "id, subject, school_type, version, title, source_url, published, sections, extended_standalone, readings";

pub(crate) fn doc(r: &PgRow) -> Document {
    Document {
        id: r.get("id"),
        subject: r.get("subject"),
        school_type: r.get("school_type"),
        version: r.get("version"),
        title: r.get("title"),
        source_url: r.get("source_url"),
        published: r.get("published"),
        // A query that lists its columns without `sections` gets none (no panic).
        sections: r
            .try_get::<Option<serde_json::Value>, _>("sections")
            .ok()
            .flatten()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default(),
        extended_standalone: r
            .try_get::<Option<bool>, _>("extended_standalone")
            .ok()
            .flatten()
            .unwrap_or(false),
        readings: r
            .try_get::<Option<serde_json::Value>, _>("readings")
            .ok()
            .flatten()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default(),
    }
}

/// Store a document with its requirements (system transaction). Fails on a duplicate version.
pub async fn import(conn: &mut PgConnection, f: &CurriculumFile) -> Result<Uuid, DbError> {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO curriculum_documents (id, subject, school_type, version, title, source_url, published, sections, extended_standalone, readings) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)")
        .bind(id)
        .bind(&f.subject)
        .bind(&f.school_type)
        .bind(&f.version)
        .bind(&f.title)
        .bind(&f.source_url)
        .bind(f.published)
        .bind(serde_json::to_value(&f.sections).unwrap_or_default())
        .bind(f.extended_standalone)
        .bind(serde_json::to_value(&f.readings).unwrap_or_default())
        .execute(&mut *conn)
        .await?;
    for r in &f.requirements {
        sqlx::query(
            "INSERT INTO curriculum_requirements (document_id, code, text, optional) VALUES ($1,$2,$3,$4)",
        )
        .bind(id)
        .bind(&r.code)
        .bind(&r.text)
        .bind(&r.optional)
        .execute(&mut *conn)
        .await?;
    }
    Ok(id)
}

/// Set a loaded document's official headings and whether its zakres rozszerzony stands alone
/// (Phase 25: a document loaded before they were converted gets them when its file is imported
/// again; the requirements are untouched).
pub async fn set_sections(
    conn: &mut PgConnection,
    document_id: Uuid,
    sections: &[Section],
    extended_standalone: bool,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE curriculum_documents SET sections = $2, extended_standalone = $3 WHERE id = $1",
    )
    .bind(document_id)
    .bind(serde_json::to_value(sections).unwrap_or_default())
    .bind(extended_standalone)
    .execute(conn)
    .await?;
    Ok(())
}

/// Set a loaded document's reading lists (Phase 25 B3, 2026-12-12: the documents loaded before
/// they were read get them when their file is imported again; the requirements are untouched).
pub async fn set_readings(
    conn: &mut PgConnection,
    document_id: Uuid,
    readings: &[ReadingGroup],
) -> Result<(), DbError> {
    sqlx::query("UPDATE curriculum_documents SET readings = $2 WHERE id = $1")
        .bind(document_id)
        .bind(serde_json::to_value(readings).unwrap_or_default())
        .execute(conn)
        .await?;
    Ok(())
}

/// Add requirements to a loaded document (Phase 25 stage 3a, 2026-12-11: one the first reading
/// of the same official version missed).
pub async fn add_requirements(
    conn: &mut PgConnection,
    document_id: Uuid,
    requirements: &[OfficialRequirement],
) -> Result<(), DbError> {
    for r in requirements {
        sqlx::query(
            "INSERT INTO curriculum_requirements (document_id, code, text, optional) VALUES ($1,$2,$3,$4)",
        )
        .bind(document_id)
        .bind(&r.code)
        .bind(&r.text)
        .bind(&r.optional)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Correct the texts of a loaded document's requirements, code by code (Phase 25, 2026-12-11:
/// the same official version read better - matematyka's formulas, chemia's CaCO₃).
pub async fn set_texts(
    conn: &mut PgConnection,
    document_id: Uuid,
    texts: &[(String, String)],
) -> Result<(), DbError> {
    for (code, text) in texts {
        sqlx::query(
            "UPDATE curriculum_requirements SET text = $3 WHERE document_id = $1 AND code = $2",
        )
        .bind(document_id)
        .bind(code)
        .bind(text)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Set which requirements of a loaded document are optional, code by code (Phase 25 B2,
/// 2026-12-12: marked after the document was loaded; the texts are untouched).
pub async fn set_optional(
    conn: &mut PgConnection,
    document_id: Uuid,
    marks: &[(String, Option<String>)],
) -> Result<(), DbError> {
    for (code, optional) in marks {
        sqlx::query(
            "UPDATE curriculum_requirements SET optional = $3 WHERE document_id = $1 AND code = $2",
        )
        .bind(document_id)
        .bind(code)
        .bind(optional)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Newest document for a subject and school type, optionally the one before a given document.
/// An official text always ranks above an invented demo version (Phase 25: the demo's polski
/// versions are dated 2025-2026, the official 2024 annex must still be the one new classes get).
pub async fn latest(
    conn: &mut PgConnection,
    subject: &str,
    school_type: &str,
    before: Option<Uuid>,
) -> Result<Option<Document>, DbError> {
    let row = sqlx::query(&format!(
        "SELECT {DOC} FROM curriculum_documents WHERE subject = $1 AND school_type = $2 \
         AND ($3::uuid IS NULL OR (id <> $3 AND published <= (SELECT published FROM curriculum_documents WHERE id = $3))) \
         ORDER BY (lower(title) LIKE '%demonstracyjn%'), published DESC, imported_at DESC LIMIT 1"
    ))
    .bind(subject)
    .bind(school_type)
    .bind(before)
    .fetch_optional(conn)
    .await?;
    Ok(row.as_ref().map(doc))
}

/// Phase 25 stage 3d (2026-12-11): every subject key and school type with a podstawa loaded, for
/// the class form to offer those subjects first.
pub async fn loaded(conn: &mut PgConnection) -> Result<Vec<(String, String)>, DbError> {
    let rows = sqlx::query(
        "SELECT DISTINCT subject, school_type FROM curriculum_documents ORDER BY school_type, subject",
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("subject"), r.get("school_type")))
        .collect())
}

/// Requirements of a document in code order as stored.
pub async fn requirements(
    conn: &mut PgConnection,
    document_id: Uuid,
) -> Result<Vec<OfficialRequirement>, DbError> {
    let rows = sqlx::query(
        "SELECT code, text, optional FROM curriculum_requirements WHERE document_id = $1 ORDER BY code",
    )
    .bind(document_id)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| OfficialRequirement {
            code: r.get("code"),
            text: r.get("text"),
            optional: r.get("optional"),
        })
        .collect())
}

/// Document of a given version.
pub async fn by_version(
    conn: &mut PgConnection,
    subject: &str,
    school_type: &str,
    version: &str,
) -> Result<Option<Document>, DbError> {
    let row = sqlx::query(&format!("SELECT {DOC} FROM curriculum_documents WHERE subject = $1 AND school_type = $2 AND version = $3"))
        .bind(subject)
        .bind(school_type)
        .bind(version)
        .fetch_optional(conn)
        .await?;
    Ok(row.as_ref().map(doc))
}

/// A class programme a new podstawa version may concern.
pub struct Following {
    /// Programme.
    pub programme_id: Uuid,
    /// Its school.
    pub school_id: Uuid,
    /// The class's subject.
    pub subject: String,
    /// The class's podstawa variant (Phase 25 stage 3b).
    pub variant: Option<String>,
    /// Phase 25 stage 4a: the class's school type, grade and school year - in szkoła podstawowa
    /// they decide its text and class band (`catalog::primary`).
    pub school_type: String,
    /// Grade.
    pub grade: u8,
    /// School year id.
    pub school_year: String,
}

/// Programmes of every class with one of these subjects and this school type (system
/// transaction); the caller keeps those whose variant leads to the document.
pub async fn programmes_for(
    conn: &mut PgConnection,
    subjects: &[&str],
    school_types: &[&str],
) -> Result<Vec<Following>, DbError> {
    let rows = sqlx::query("SELECT p.id, p.school_id, c.subject, c.variant, c.school_type, c.grade, c.school_year FROM programmes p JOIN classes c ON c.id = p.class_id WHERE c.subject = ANY($1) AND c.school_type = ANY($2)")
        .bind(subjects)
        .bind(school_types)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .iter()
        .map(|r| Following {
            programme_id: r.get("id"),
            school_id: r.get("school_id"),
            subject: r.get("subject"),
            variant: r.get("variant"),
            school_type: r.get("school_type"),
            grade: u8::try_from(r.get::<i16, _>("grade")).unwrap_or(0),
            school_year: r.get("school_year"),
        })
        .collect())
}

/// Record the podstawa version a class follows.
pub async fn set_class_version(
    conn: &mut PgConnection,
    class_id: Uuid,
    version: &str,
) -> Result<(), DbError> {
    sqlx::query("UPDATE classes SET curriculum_version = $2, updated_at = now() WHERE id = $1")
        .bind(class_id)
        .bind(version)
        .execute(conn)
        .await?;
    Ok(())
}
