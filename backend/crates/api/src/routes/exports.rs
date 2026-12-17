//! Teacher-pack downloads (gated: locked mode blocks them) and unit regeneration.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::export_data::build;
use crate::routes::programme_access::{ProgrammeView, owned, view};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use export::ExportData;
use serde_json::json;
use uuid::Uuid;

async fn data(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<ExportData> {
    let (p, class) = crate::routes::programme_access::readable(state, cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "export",
        json!({ "programme_id": id }),
    )
    .await?;
    tx.commit().await?;
    build(state, &p, &class).await
}

fn file(bytes: Vec<u8>, mime: &'static str, name: String) -> Response {
    let disposition = format!("attachment; filename=\"{name}\"");
    (
        [
            (CONTENT_TYPE, mime.to_string()),
            (CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response()
}

fn export_failed(e: export::ExportError) -> ApiError {
    tracing::error!(error = %e, "export failed");
    ApiError::INTERNAL
}

/// Build a materials document; `materials_missing` until materials were generated.
fn material(
    d: &ExportData,
    f: fn(&ExportData) -> Result<Vec<u8>, export::ExportError>,
) -> ApiResult<Vec<u8>> {
    if d.materials.is_empty() {
        return Err(ApiError::bad("materials_missing"));
    }
    f(d).map_err(export_failed)
}

/// Download one export file.
pub async fn download(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, name)): Path<(Uuid, String)>,
) -> ApiResult<Response> {
    let d = data(&state, &cu, id).await?;
    let base = format!("{}-{}", d.class.name, d.school_year.replace('/', "-"));
    const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    match name.as_str() {
        // Phase 17: the teacher's own layout (the pilot teacher's template); the detailed one has goals,
        // requirements and culture references.
        "rozklad.docx" => Ok(file(
            export::rozklad_simple_docx(&d).map_err(export_failed)?,
            DOCX,
            format!("rozklad-{base}.docx"),
        )),
        "rozklad-szczegolowy.docx" => Ok(file(
            export::rozklad_docx(&d).map_err(export_failed)?,
            DOCX,
            format!("rozklad-szczegolowy-{base}.docx"),
        )),
        "konspekty.docx" => Ok(file(
            export::konspekty_docx(&d).map_err(export_failed)?,
            DOCX,
            format!("konspekty-{base}.docx"),
        )),
        "rozklad.pdf" => {
            let fonts = state.fonts.as_ref().ok_or(ApiError::INTERNAL)?;
            Ok(file(
                export::rozklad_simple_pdf(&d, fonts).map_err(export_failed)?,
                "application/pdf",
                format!("rozklad-{base}.pdf"),
            ))
        }
        "rozklad-szczegolowy.pdf" => {
            let fonts = state.fonts.as_ref().ok_or(ApiError::INTERNAL)?;
            Ok(file(
                export::rozklad_pdf(&d, fonts).map_err(export_failed)?,
                "application/pdf",
                format!("rozklad-szczegolowy-{base}.pdf"),
            ))
        }
        "pakiet-ucznia.docx" => Ok(file(
            material(&d, export::student_docx)?,
            DOCX,
            format!("pakiet-ucznia-{base}.docx"),
        )),
        "korepetycje.docx" => Ok(file(
            material(&d, export::support_docx)?,
            DOCX,
            format!("korepetycje-{base}.docx"),
        )),
        "klucz-odpowiedzi.docx" => Ok(file(
            material(&d, export::key_docx)?,
            DOCX,
            format!("klucz-odpowiedzi-{base}.docx"),
        )),
        "plan-wynikowy.docx" => Ok(file(
            material(&d, export::plan_docx)?,
            DOCX,
            format!("plan-wynikowy-{base}.docx"),
        )),
        "lekcje.ics" => Ok(file(
            export::lessons_ics(&d),
            "text/calendar; charset=utf-8",
            format!("lekcje-{base}.ics"),
        )),
        _ => Err(ApiError::NOT_FOUND),
    }
}

/// Regenerate the lessons of one unit; lessons the teacher edited are kept.
pub async fn regenerate_unit(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, index)): Path<(Uuid, u32)>,
) -> ApiResult<Json<ProgrammeView>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let outline = p.outline.clone().ok_or(ApiError::bad("outline_missing"))?;
    if !outline.units.iter().any(|u| u.index == index) {
        return Err(ApiError::NOT_FOUND);
    }
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    if p.status != "lessons_ready" || db::jobs::busy(&mut tx, id).await? {
        return Err(ApiError::bad("programme_busy"));
    }
    db::jobs::enqueue(&mut tx, p.school_id, id, "lessons", Some(index as i32)).await?;
    let detail = json!({ "programme_id": id, "unit": index });
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "unit_regenerate",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, p, &class).await?))
}
