//! Teacher-pack exports: rozkład materiału (DOCX, PDF), konspekty (DOCX), calendar (ICS), and
//! lesson-studio materials (DOCX, PPTX, PDF).
//! Every document carries the AI marking (AI Act Art. 50) and a tracing footer
//! (school, school year, licence id, export date) - visibly and in metadata.

mod docx_konspekty;
mod docx_plan;
mod docx_rozklad;
mod docx_rozklad_simple;
mod docx_student;
mod docx_support;
mod docx_typography;
mod docx_util;
mod ical;
mod model;
mod pdf;
mod studio;
mod topics;

pub use docx_konspekty::konspekty_docx;
pub use docx_plan::plan_docx;
pub use docx_rozklad::rozklad_docx;
pub use docx_rozklad_simple::rozklad_simple_docx;
pub use docx_student::{key_docx, student_docx};
pub use docx_support::support_docx;
pub use ical::lessons_ics;
pub use model::{ExportClass, ExportData, ExportLesson};
pub use pdf::{Fonts, rozklad_pdf, rozklad_simple_pdf};
pub use studio::{
    FileError, StudioExport, StudioFile, file_parts as studio_file_parts,
    file_stem as studio_file_stem, studio_docx, studio_files, studio_pdf, studio_pptx, studio_xlsx,
};
pub use topics::Topic;

use thiserror::Error;

/// Visible AI notice (Polish documents).
pub const AI_NOTICE: &str = "Materiał przygotowany z pomocą sztucznej inteligencji (AI). Za ostateczną treść odpowiada nauczyciel.";

/// Export errors.
#[derive(Debug, Error)]
pub enum ExportError {
    /// DOCX writer failed.
    #[error("docx: {0}")]
    Docx(String),
    /// PDF rendering failed.
    #[error("pdf: {0}")]
    Pdf(String),
    /// Fonts missing.
    #[error("fonts: {0}")]
    Fonts(String),
}

/// Tracing data shared by every document (footer and metadata).
#[derive(Debug, Clone)]
pub struct DocMeta {
    /// School name (from the licence).
    pub school_name: String,
    /// School year id.
    pub school_year: String,
    /// Licence id.
    pub licence_id: String,
    /// Export time.
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

impl DocMeta {
    /// Tracing footer line.
    pub fn footer(&self) -> String {
        format!(
            "{} | rok szkolny {} | licencja {} | wygenerowano {}",
            self.school_name,
            self.school_year,
            self.licence_id,
            self.generated_at.format("%d.%m.%Y")
        )
    }
}

impl ExportData {
    /// Tracing data of this export.
    pub fn meta(&self) -> DocMeta {
        DocMeta {
            school_name: self.school_name.clone(),
            school_year: self.school_year.clone(),
            licence_id: self.licence_id.clone(),
            generated_at: self.generated_at,
        }
    }
}

/// Tracing footer line.
pub fn footer_line(d: &ExportData) -> String {
    d.meta().footer()
}
