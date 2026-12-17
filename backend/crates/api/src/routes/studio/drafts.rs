//! Phase 21 (the user: approve / modify / regenerate "until 'generate the final documents'"):
//! every material is a draft until the teacher approves it ("Zatwierdź"); "Popraw" asks for the
//! next version with the teacher's note (`materials::regenerate`). "Generuj dokumenty końcowe"
//! builds every file of the pack once, with the school's data, when each chosen material is
//! approved and its documents build; the pack is then one ZIP. A later change makes that
//! material a draft again, and the package waits until it is approved again.

use super::access::{DesignView, load, load_idle, view};
use super::doc_check::{build, contents, error_json, refresh, scope};
use super::exports::export_for;
use super::materials::known;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use db::studio::designs::Design;
use db::studio::materials::Material;
use domain::studio::kinds::is_generated;
use serde::Deserialize;
use serde_json::json;
use std::io::Write;
use uuid::Uuid;

/// Approve or make a draft again.
#[derive(Deserialize)]
pub struct ApproveReq {
    approved: bool,
}

/// Approve a material (refused while its documents do not build or it is being made again),
/// or make it a draft again.
pub async fn approve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, kind)): Path<(Uuid, String)>,
    Json(req): Json<ApproveReq>,
) -> ApiResult<Json<DesignView>> {
    known(&kind)?;
    let (school_id, design) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let jobs = db::studio::jobs::list(&mut tx, id).await?;
    let mut materials = db::studio::materials::list(&mut tx, id).await?;
    tx.commit().await?;
    let working = jobs.iter().any(|j| {
        j.kind.as_deref() == Some(kind.as_str())
            && matches!(j.status.as_str(), "queued" | "running")
    });
    if working {
        return Err(ApiError::bad("studio_busy"));
    }
    let m = materials
        .iter_mut()
        .find(|m| m.kind == kind)
        .ok_or(ApiError::NOT_FOUND)?;
    if req.approved {
        refresh(&state, school_id, &design, std::slice::from_mut(m)).await?;
        if m.doc_error.is_some() {
            return Err(ApiError::bad("material_doc_error"));
        }
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::materials::set_approved(&mut tx, id, &kind, req.approved).await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// The chosen materials in pack order, when every one is there and approved.
pub(crate) fn approved_pack(design: &Design, materials: Vec<Material>) -> ApiResult<Vec<Material>> {
    let proposal = design
        .proposal
        .as_ref()
        .ok_or(ApiError::bad("proposal_missing"))?;
    // The answer key is built from the others (Phase 21): nothing of its own to approve.
    let wanted: Vec<String> = scope(proposal)
        .into_iter()
        .filter(|k| is_generated(k))
        .collect();
    let pack: Vec<Material> = materials
        .into_iter()
        .filter(|m| wanted.contains(&m.kind))
        .collect();
    if pack.len() != wanted.len() || pack.iter().any(|m| !m.approved) {
        return Err(ApiError::bad("final_not_ready"));
    }
    Ok(pack)
}

/// "Generuj dokumenty końcowe": build every file of the approved pack with the school's data.
/// A file that fails is kept as the material's error and the step is refused.
pub async fn finalize(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, design) = load_idle(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let mut materials = db::studio::materials::list(&mut tx, id).await?;
    tx.commit().await?;
    refresh(&state, school_id, &design, &mut materials).await?;
    let pack = approved_pack(&design, materials)?;
    if pack.iter().any(|m| m.doc_error.is_some()) {
        return Err(ApiError::bad("final_not_ready"));
    }
    let mut files = 0;
    let proposal = design
        .proposal
        .as_ref()
        .ok_or(ApiError::bad("proposal_missing"))?;
    for (kind, content) in contents(proposal, &pack) {
        let e = export_for(&state, &cu, school_id, &design, content).await?;
        match build(&state, e, kind.clone()).await {
            Ok(built) => files += built.len(),
            Err(f) => {
                tracing::error!(kind = %kind, file = %f.file, error = %f.error, "final document failed");
                // A derived material (the answer key) has no row to keep the error on; its
                // sources were checked on their own.
                if let Some(m) = pack.iter().find(|m| m.kind == kind) {
                    let mut tx = db::tenant_tx(&state.db, school_id).await?;
                    let error = error_json(&f);
                    db::studio::materials::set_doc_check(
                        &mut tx,
                        id,
                        &m.kind,
                        m.updated_at,
                        Some(&error),
                    )
                    .await?;
                    tx.commit().await?;
                }
                return Err(ApiError::bad("final_failed"));
            }
        }
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::designs::set_final(&mut tx, id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_final",
        json!({ "design_id": id, "files": files }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

/// ASCII file name from the topic ("Kampania reklamowa" -> "Kampania-reklamowa").
fn file_name(topic: &str) -> String {
    let plain: String = topic
        .chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            'Ą' => 'A',
            'Ć' => 'C',
            'Ę' => 'E',
            'Ł' => 'L',
            'Ń' => 'N',
            'Ó' => 'O',
            'Ś' => 'S',
            'Ź' | 'Ż' => 'Z',
            c if c.is_ascii_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    let name: Vec<&str> = plain.split_whitespace().collect();
    let name: String = name.join("-").chars().take(60).collect();
    let name = name.trim_matches('-');
    if name.is_empty() {
        "lekcja".into()
    } else {
        name.to_string()
    }
}

/// The final package: every file of the approved pack in one ZIP (after "Generuj dokumenty
/// końcowe", while nothing has changed since).
pub async fn package(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let (school_id, design) = load(&state, &cu, id).await?;
    if design.final_at.is_none() {
        return Err(ApiError::bad("final_not_ready"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let materials = db::studio::materials::list(&mut tx, id).await?;
    tx.commit().await?;
    let pack = approved_pack(&design, materials)?;
    let failed = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "studio package failed");
        ApiError::INTERNAL
    };
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let proposal = design
        .proposal
        .as_ref()
        .ok_or(ApiError::bad("proposal_missing"))?;
    for (kind, content) in contents(proposal, &pack) {
        let e = export_for(&state, &cu, school_id, &design, content).await?;
        let files = build(&state, e, kind).await.map_err(|f| failed(&f.error))?;
        for f in files {
            zip.start_file(f.name, options).map_err(|e| failed(&e))?;
            zip.write_all(&f.bytes).map_err(|e| failed(&e))?;
        }
    }
    let bytes = zip.finish().map_err(|e| failed(&e))?.into_inner();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_export",
        json!({ "design_id": id, "file": "pakiet.zip" }),
    )
    .await?;
    tx.commit().await?;
    let disposition = format!(
        "attachment; filename=\"{}.zip\"",
        file_name(&design.input.topic)
    );
    Ok((
        [
            (CONTENT_TYPE, "application/zip".to_string()),
            (CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_file_name_from_the_topic() {
        assert_eq!(super::file_name("Kampania reklamowa"), "Kampania-reklamowa");
        assert_eq!(
            super::file_name("Inwokacja „Pana Tadeusza”"),
            "Inwokacja-Pana-Tadeusza"
        );
        assert_eq!(super::file_name("Źródła światła"), "Zrodla-swiatla");
        assert_eq!(super::file_name("???"), "lekcja");
    }
}
