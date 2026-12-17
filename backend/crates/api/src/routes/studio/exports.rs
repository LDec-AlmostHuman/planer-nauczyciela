//! Studio downloads: `{stem}.docx` per material, `karta-pracy-klucz.docx` / `kartkowka-klucz.docx`,
//! `prezentacja.pptx` and `prezentacja.pdf`. Gated (locked mode blocks them) and audited.

use super::access::load;
use super::doc_check::derived;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use chrono::{Datelike, NaiveDate, Utc};
use domain::studio::ALL_KINDS;
use domain::studio::kinds::is_generated;
use export::{DocMeta, StudioExport, studio_file_parts, studio_file_stem};
use serde_json::json;
use uuid::Uuid;

const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// Parse `scenariusz.docx` / `scenario.docx`, `kartkowka-klucz.docx`, `prezentacja.pptx` ...
/// into (kind, key, ext). Polish stems and the API kind names are both accepted. Phase 21: the
/// files of a kind come from the export crate's list, so a new kind needs no change here.
fn parse(name: &str) -> Option<(&'static str, bool, &str)> {
    let (stem, ext) = name.rsplit_once('.')?;
    let (stem, key) = stem
        .strip_suffix("-klucz")
        .map_or((stem, false), |s| (s, true));
    let kind = ALL_KINDS
        .iter()
        .copied()
        .find(|k| *k == stem || studio_file_stem(k) == Some(stem))?;
    let suffix = format!("{}.{ext}", if key { "-klucz" } else { "" });
    let ok = studio_file_parts(kind).iter().any(|(s, _)| *s == suffix)
        || (kind == "presentation" && suffix == ".pdf");
    ok.then_some((kind, key, ext))
}

/// School year containing `day` (September starts a new one), e.g. "2026/2027".
fn school_year(day: NaiveDate) -> String {
    let start = if day.month() >= 9 {
        day.year()
    } else {
        day.year() - 1
    };
    format!("{start}/{}", start + 1)
}

/// ("Klasa 4A - język polski", class school year) or the quick-lesson line and current year;
/// Phase 24 E: and the class's school, when set.
async fn context(
    state: &AppState,
    school_id: Uuid,
    d: &db::studio::designs::Design,
    today: NaiveDate,
) -> ApiResult<(String, String, Option<String>)> {
    let i = &d.input;
    if let Some(class_id) = i.class_id {
        let mut tx = db::tenant_tx(&state.db, school_id).await?;
        let class = db::classes::get(&mut tx, class_id).await?;
        tx.commit().await?;
        if let Some(c) = class {
            return Ok((
                format!(
                    "Klasa {} - {}",
                    c.input.name,
                    catalog::pl::class_subject(&c.input.subject, c.input.subject_name.as_deref())
                ),
                c.input.school_year,
                c.input.school_name,
            ));
        }
    }
    let subject = i.subject.as_deref().map_or("", catalog::pl::subject);
    let school = i
        .school_type
        .as_deref()
        .map_or("", catalog::pl::school_type);
    Ok((
        format!(
            "{subject} - {school}, klasa {}",
            i.grade.unwrap_or_default()
        ),
        school_year(today),
        None,
    ))
}

/// A material as a document export with the school's data: licence (footer), teacher, class
/// line and school year. Phase 21: shared by the downloads and the final package.
pub(super) async fn export_for(
    state: &AppState,
    cu: &CurrentUser,
    school_id: Uuid,
    design: &db::studio::designs::Design,
    content: serde_json::Value,
) -> ApiResult<StudioExport> {
    let proposal = design
        .proposal
        .clone()
        .ok_or(ApiError::bad("materials_missing"))?;
    let today = (state.today)();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let licences = db::licences::load_verified(&mut tx, school_id, &state.keys).await?;
    tx.commit().await?;
    let lic = licences
        .iter()
        .find(|l| l.covers(today))
        .ok_or(ApiError::LOCKED)?;
    let (context_line, year, school) = context(state, school_id, design, today).await?;
    Ok(StudioExport {
        meta: DocMeta {
            // Phase 24 E: the class's school in place of the licence's name.
            school_name: school.unwrap_or_else(|| lic.school_name.clone()),
            school_year: year,
            licence_id: lic.licence_id.to_string(),
            generated_at: Utc::now(),
        },
        teacher_name: cu.user.full_name.clone(),
        context_line,
        topic: design.input.topic.clone(),
        duration: design.input.duration,
        proposal,
        content,
    })
}

/// Download one studio file.
pub async fn download(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, name)): Path<(Uuid, String)>,
) -> ApiResult<Response> {
    let (kind, key, ext) = parse(&name).ok_or(ApiError::NOT_FOUND)?;
    let (school_id, design) = load(&state, &cu, id).await?;
    if design.proposal.is_none() {
        return Err(ApiError::bad("materials_missing"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let materials = db::studio::materials::list(&mut tx, id).await?;
    // Phase 21: the answer key is built from the pack's worksheet, quiz and test.
    let content = if is_generated(kind) {
        materials
            .into_iter()
            .find(|m| m.kind == kind)
            .map(|m| m.content)
    } else {
        design
            .proposal
            .as_ref()
            .and_then(|p| derived(kind, p, &materials))
    }
    .ok_or(ApiError::bad("materials_missing"))?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_export",
        json!({ "design_id": id, "file": name }),
    )
    .await?;
    tx.commit().await?;
    let e = export_for(&state, &cu, school_id, &design, content).await?;
    let failed = |err: export::ExportError| {
        tracing::error!(error = %err, "studio export failed");
        ApiError::INTERNAL
    };
    let (bytes, mime) = match ext {
        "pptx" => (export::studio_pptx(&e).map_err(failed)?, PPTX),
        "pdf" => (
            export::studio_pdf(&e, state.fonts.as_ref().ok_or(ApiError::INTERNAL)?)
                .map_err(failed)?,
            "application/pdf",
        ),
        "xlsx" => (export::studio_xlsx(&e, key).map_err(failed)?, XLSX),
        _ => (export::studio_docx(&e, kind, key).map_err(failed)?, DOCX),
    };
    let stem = studio_file_stem(kind).unwrap_or(kind);
    let suffix = if key { "-klucz" } else { "" };
    let disposition = format!("attachment; filename=\"{stem}{suffix}.{ext}\"");
    Ok((
        [
            (CONTENT_TYPE, mime.to_string()),
            (CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response())
}
