//! Phase 21 (the user: errors must show during the session, not only when the documents are
//! made): after every change of a material - generated, edited, undone, restored, an item
//! replaced - its documents are built in memory (bytes dropped) the next time the design is
//! viewed, and a failure is kept on the material until the next change. The school's data is not
//! needed for that: placeholders stand in for the footer, teacher and class line.

use crate::error::ApiResult;
use crate::state::AppState;
use chrono::Utc;
use db::studio::designs::Design;
use db::studio::materials::Material;
use domain::studio::kinds::is_generated;
use domain::studio::{AnswerKey, MATERIAL_KINDS, Proposal};
use export::{DocMeta, FileError, StudioExport, StudioFile};
use serde_json::{Value, json};
use uuid::Uuid;

/// The failure as stored on the material.
pub fn error_json(e: &FileError) -> Value {
    json!({ "file": e.file, "detail": e.error.to_string() })
}

/// Kinds of the pack the teacher chose (the default pack when the list is empty).
pub fn scope(p: &Proposal) -> Vec<String> {
    if p.pack_scope.is_empty() {
        MATERIAL_KINDS.iter().map(|k| k.to_string()).collect()
    } else {
        p.pack_scope.clone()
    }
}

/// Phase 21: content of a kind built from the pack's other materials instead of generated (the
/// answer key from the worksheet, the quiz and the test); `None` when there is nothing to build
/// it from. Only materials of the chosen pack count.
pub fn derived(kind: &str, p: &Proposal, materials: &[Material]) -> Option<Value> {
    let wanted = scope(p);
    let pack: Vec<(String, Value)> = materials
        .iter()
        .filter(|m| wanted.contains(&m.kind))
        .map(|m| (m.kind.clone(), m.content.clone()))
        .collect();
    match kind {
        "answer_key" => {
            let key = AnswerKey::from_materials(&pack);
            if key.is_empty() {
                None
            } else {
                serde_json::to_value(key).ok()
            }
        }
        _ => None,
    }
}

/// (kind, content) of every material of the pack: the stored ones, then the derived ones.
pub fn contents(p: &Proposal, pack: &[Material]) -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = pack
        .iter()
        .map(|m| (m.kind.clone(), m.content.clone()))
        .collect();
    for k in scope(p).into_iter().filter(|k| !is_generated(k)) {
        if let Some(c) = derived(&k, p, pack) {
            out.push((k, c));
        }
    }
    out
}

/// Build every file of `kind` off the async runtime (the PDF of a presentation takes a while).
pub async fn build(
    state: &AppState,
    e: StudioExport,
    kind: String,
) -> Result<Vec<StudioFile>, FileError> {
    let fonts = state.fonts.clone();
    let run = move || export::studio_files(&e, &kind, fonts.as_deref());
    match tokio::task::spawn_blocking(run).await {
        Ok(r) => r,
        Err(join) => Err(FileError {
            file: String::new(),
            error: export::ExportError::Docx(join.to_string()),
        }),
    }
}

fn placeholder(design: &Design, proposal: &Proposal, content: Value) -> StudioExport {
    StudioExport {
        meta: DocMeta {
            school_name: "-".into(),
            school_year: "-".into(),
            licence_id: "-".into(),
            generated_at: Utc::now(),
        },
        teacher_name: "-".into(),
        context_line: "-".into(),
        topic: design.input.topic.clone(),
        duration: design.input.duration,
        proposal: proposal.clone(),
        content,
    }
}

/// Build the documents of every material changed since its last check and keep the result.
pub async fn refresh(
    state: &AppState,
    school_id: Uuid,
    design: &Design,
    materials: &mut [Material],
) -> ApiResult<()> {
    let Some(proposal) = &design.proposal else {
        return Ok(());
    };
    for m in materials.iter_mut().filter(|m| m.doc_stale) {
        let e = placeholder(design, proposal, m.content.clone());
        let error = build(state, e, m.kind.clone()).await.err().map(|f| {
            tracing::warn!(kind = %m.kind, file = %f.file, error = %f.error, "studio document check failed");
            error_json(&f)
        });
        let mut tx = db::tenant_tx(&state.db, school_id).await?;
        db::studio::materials::set_doc_check(
            &mut tx,
            design.id,
            &m.kind,
            m.updated_at,
            error.as_ref(),
        )
        .await?;
        tx.commit().await?;
        m.doc_error = error;
        m.doc_stale = false;
    }
    Ok(())
}
