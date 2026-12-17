//! Presentation as a 16:9 PDF (for projecting without PowerPoint), rendered with Typst.

use super::StudioExport;
use crate::{AI_NOTICE, ExportError, Fonts};
use domain::studio::Presentation;
use serde_json::json;
use typst::foundations::{Dict, Value};
use typst_as_lib::TypstEngine;

const TEMPLATE: &str = include_str!("../../templates/slides.typ");

/// Build `prezentacja.pdf`.
pub fn studio_pdf(e: &StudioExport, fonts: &Fonts) -> Result<Vec<u8>, ExportError> {
    let p: Presentation = e.typed()?;
    let slides: Vec<_> = p
        .slides
        .iter()
        .map(|s| json!({ "title": s.title, "bullets": s.bullets, "example": s.example }))
        .collect();
    let mut data = json!({
        "title": e.proposal.title, "teacher_name": e.teacher_name, "school_year": e.meta.school_year,
        "licence_id": e.meta.licence_id, "ai_notice": AI_NOTICE, "footer": e.meta.footer(), "slides": slides
    });
    // Polish typography (Phase 14): no-break spaces in every displayed string.
    domain::typography::polish_json(&mut data);
    let engine = TypstEngine::builder()
        .main_file(TEMPLATE)
        .fonts(fonts.files())
        .build();
    let mut inputs = Dict::new();
    inputs.insert("data".into(), Value::Str(data.to_string().into()));
    let doc = engine
        .compile_with_input(inputs)
        .output
        .map_err(|e| ExportError::Pdf(format!("{e:?}")))?;
    typst_pdf::pdf(&doc, &Default::default()).map_err(|e| ExportError::Pdf(format!("{e:?}")))
}
