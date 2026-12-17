//! Lesson-studio exports: one document per material (DOCX), answer keys for the worksheet and
//! the quiz, and the presentation as PPTX and 16:9 PDF. All carry the AI notice and footer.

mod docx_animation;
mod docx_lesson;
mod docx_more;
mod docx_pack;
mod docx_sheets;
mod files;
mod pdf;
mod pptx;
mod pptx_parts;
mod pptx_shapes;
mod xlsx;

pub use files::{FileError, StudioFile, parts as file_parts, studio_files};
pub use pdf::studio_pdf;
pub use pptx::studio_pptx;
pub use xlsx::studio_xlsx;

use crate::{DocMeta, ExportError};
use domain::studio::{
    Adapted, AnswerKey, Examples, ExitTicket, Note, Presentation, Proposal, Quiz, Scenario, Test,
    Vademecum, Worksheet,
};
use serde::de::DeserializeOwned;

/// Everything a studio export needs (assembled by the API).
#[derive(Debug, Clone)]
pub struct StudioExport {
    /// Tracing data.
    pub meta: DocMeta,
    /// Teacher's name.
    pub teacher_name: String,
    /// Class / subject line for headers.
    pub context_line: String,
    /// Lesson topic.
    pub topic: String,
    /// Lesson length in minutes.
    pub duration: u16,
    /// Approved proposal.
    pub proposal: Proposal,
    /// Material content (shape depends on the kind).
    pub content: serde_json::Value,
}

impl StudioExport {
    /// Typed material content.
    pub fn typed<T: DeserializeOwned>(&self) -> Result<T, ExportError> {
        serde_json::from_value(self.content.clone())
            .map_err(|e| ExportError::Docx(format!("material shape: {e}")))
    }
}

/// Polish file stem of a material kind.
pub fn file_stem(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "scenario" => "scenariusz",
        "presentation" => "prezentacja",
        "worksheet" => "karta-pracy",
        "vademecum" => "vademecum",
        "quiz" => "kartkowka",
        "animation" => "animacja",
        // Phase 21 (the pilot teacher's nine materials).
        "answer_key" => "klucz-odpowiedzi",
        "note" => "notatka",
        "test" => "sprawdzian",
        "exit_ticket" => "bilet-wyjscia",
        "spreadsheet" => "arkusz-kalkulacyjny",
        // Phase 22 (the pilot teacher's prototype).
        "examples" => "przyklady",
        "adapted" => "wersja-dostosowana",
        _ => return None,
    })
}

/// DOCX of a material; `key` builds the teacher's answer key (worksheet, quiz and test). The
/// spreadsheet has XLSX files instead (`studio_xlsx`).
pub fn studio_docx(e: &StudioExport, kind: &str, key: bool) -> Result<Vec<u8>, ExportError> {
    match (kind, key) {
        ("scenario", false) => docx_lesson::scenario(e, &e.typed::<Scenario>()?),
        ("vademecum", false) => docx_lesson::vademecum(e, &e.typed::<Vademecum>()?),
        ("presentation", false) => docx_lesson::handout(e, &e.typed::<Presentation>()?),
        ("worksheet", k) => docx_sheets::worksheet(e, &e.typed::<Worksheet>()?, k),
        ("quiz", k) => docx_sheets::quiz(e, &e.typed::<Quiz>()?, k),
        ("animation", false) => {
            docx_animation::script(e, &e.typed::<domain::studio::animation::Animation>()?)
        }
        ("note", false) => docx_more::note(e, &e.typed::<Note>()?),
        ("test", k) => docx_more::test(e, &e.typed::<Test>()?, k),
        ("exit_ticket", false) => docx_more::exit_ticket(e, &e.typed::<ExitTicket>()?),
        ("answer_key", false) => docx_more::answer_key(e, &e.typed::<AnswerKey>()?),
        ("examples", false) => docx_pack::examples(e, &e.typed::<Examples>()?),
        ("adapted", false) => docx_pack::adapted(e, &e.typed::<Adapted>()?),
        _ => Err(ExportError::Docx(format!("no document for {kind}"))),
    }
}
