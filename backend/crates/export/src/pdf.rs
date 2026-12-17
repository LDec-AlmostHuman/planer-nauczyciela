//! PDF rendering with Typst. Fonts come from a directory in the runtime image (Debian
//! `fonts-dejavu-core`), so nothing is downloaded at build or run time.

use crate::{AI_NOTICE, ExportData, ExportError, footer_line};
use serde_json::json;
use typst::foundations::{Dict, Value};
use typst_as_lib::TypstEngine;

const TEMPLATE: &str = include_str!("../templates/rozklad.typ");

/// Font files loaded once at startup.
#[derive(Debug, Clone, Default)]
pub struct Fonts(Vec<Vec<u8>>);

impl Fonts {
    /// Load every `.ttf`/`.otf` file from a directory.
    pub fn load(dir: &str) -> Result<Fonts, ExportError> {
        let entries =
            std::fs::read_dir(dir).map_err(|e| ExportError::Fonts(format!("{dir}: {e}")))?;
        let mut fonts = Vec::new();
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "ttf" || x == "otf") {
                fonts.push(std::fs::read(&p).map_err(|e| ExportError::Fonts(e.to_string()))?);
            }
        }
        if fonts.is_empty() {
            return Err(ExportError::Fonts(format!("no fonts in {dir}")));
        }
        Ok(Fonts(fonts))
    }

    /// Font files as byte slices (for Typst engines).
    pub fn files(&self) -> impl Iterator<Item = &[u8]> {
        self.0.iter().map(|f| f.as_slice())
    }
}

fn input(d: &ExportData) -> String {
    let units: Vec<_> = d
        .outline
        .units
        .iter()
        .map(|u| {
            let milestone = u
                .milestone
                .as_ref()
                .map(|m| format!("{} ({})", m.title, catalog::pl::milestone(&m.kind)))
                .unwrap_or_default();
            json!({ "index": u.index, "title": u.title, "lessons": u.lessons, "milestone": milestone })
        })
        .collect();
    let lessons: Vec<_> = d
        .lessons
        .iter()
        .map(|l| {
            json!({
                "seq": l.seq, "period_index": l.period_index, "unit_index": l.unit_index,
                "date": l.date_text(), "topic": ExportData::hour_topic(l),
                "objectives": l.objectives, "homework": l.homework,
                "requirements": l.requirements, "culture_refs": l.culture_refs
            })
        })
        .collect();
    // Phase 22 (C3): without dates the rozkład has one row per topic, with its hours.
    let topics: Vec<_> = d
        .topics()
        .iter()
        .map(|t| {
            json!({
                "unit_index": t.first().unit_index, "number": t.number().trim_end_matches('.'),
                "topic": ExportData::topic_with_reading(t.first()), "hours": t.hours.len(),
                "objectives": t.objectives(), "requirements": t.requirements(),
                "culture_refs": t.culture_refs()
            })
        })
        .collect();
    // Polish typography (Phase 14): no-break spaces in every displayed string.
    let mut data = json!({
        "class_line": d.class_line(), "school_year": d.school_year, "teacher_name": d.teacher_name,
        "licence_id": d.licence_id, "summary": d.outline.summary, "period_word": d.period_word(),
        "ai_notice": AI_NOTICE, "plan_tracking": d.plan_tracking, "footer": footer_line(d), "units": units, "lessons": lessons,
        "topics": topics
    });
    domain::typography::polish_json(&mut data);
    data.to_string()
}

/// Build `rozklad.pdf`.
pub fn rozklad_pdf(d: &ExportData, fonts: &Fonts) -> Result<Vec<u8>, ExportError> {
    let engine = TypstEngine::builder()
        .main_file(TEMPLATE)
        .fonts(fonts.files())
        .build();
    let mut inputs = Dict::new();
    inputs.insert("data".into(), Value::Str(input(d).into()));
    let doc = engine
        .compile_with_input(inputs)
        .output
        .map_err(|e| ExportError::Pdf(format!("{e:?}")))?;
    typst_pdf::pdf(&doc, &Default::default()).map_err(|e| ExportError::Pdf(format!("{e:?}")))
}

const SIMPLE: &str = include_str!("../templates/rozklad_prosty.typ");

/// Build the simple `rozklad.pdf` in the teacher's own layout (Phase 17).
pub fn rozklad_simple_pdf(d: &ExportData, fonts: &Fonts) -> Result<Vec<u8>, ExportError> {
    use crate::docx_rozklad_simple::{NOTE, hours_line, is_checkpoint, subject_line};
    // Phase 22 (C3): one row per topic - "5-6." and "Temat (2 godz.)".
    let lessons: Vec<_> = d
        .topics()
        .iter()
        .map(|t| json!({ "number": t.number(), "topic": t.topic_with_hours(), "checkpoint": is_checkpoint(&t.first().topic) }))
        .collect();
    let mut data = json!({
        "class_line": d.class_line(), "subject": subject_line(d),
        "hours_line": hours_line(d), "school_year": d.school_year, "teacher_name": d.teacher_name,
        "licence_id": d.licence_id, "ai_notice": AI_NOTICE, "footer": footer_line(d), "note": NOTE,
        "lessons": lessons
    });
    domain::typography::polish_json(&mut data);
    let engine = TypstEngine::builder()
        .main_file(SIMPLE)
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
