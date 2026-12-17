//! Phase 21 (the user: errors must show during the session, not only when the documents are
//! made): every file of one material, built in memory - checked after each change (the dry run,
//! bytes dropped) and packed together by "Generuj dokumenty końcowe".

use super::{StudioExport, file_stem, studio_docx};
use crate::{ExportError, Fonts};

/// DOCX media type.
const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
/// PPTX media type.
const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
/// XLSX media type.
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// One built file.
#[derive(Debug, Clone)]
pub struct StudioFile {
    /// File name, e.g. `karta-pracy-klucz.docx`.
    pub name: String,
    /// Media type.
    pub mime: &'static str,
    /// Content.
    pub bytes: Vec<u8>,
}

/// The file that could not be built, and why.
#[derive(Debug)]
pub struct FileError {
    /// File name.
    pub file: String,
    /// Error.
    pub error: ExportError,
}

/// (name suffix and extension, answer key) of each file of a kind; the PDF of the presentation
/// is added when fonts are given (`studio_files`) and is downloaded on its own.
pub fn parts(kind: &str) -> Vec<(&'static str, bool)> {
    match kind {
        "presentation" => vec![(".pptx", false), (".docx", false)],
        "worksheet" | "quiz" | "test" => vec![(".docx", false), ("-klucz.docx", true)],
        "spreadsheet" => vec![(".xlsx", false), ("-klucz.xlsx", true)],
        _ => vec![(".docx", false)],
    }
}

/// Every file of a material, in download order. Without `fonts` the presentation PDF is left out.
pub fn studio_files(
    e: &StudioExport,
    kind: &str,
    fonts: Option<&Fonts>,
) -> Result<Vec<StudioFile>, FileError> {
    let stem = file_stem(kind).ok_or_else(|| FileError {
        file: kind.to_string(),
        error: ExportError::Docx(format!("no document for {kind}")),
    })?;
    let mut out = Vec::new();
    for (suffix, key) in parts(kind) {
        let name = format!("{stem}{suffix}");
        let built = if suffix == ".pptx" {
            super::studio_pptx(e).map(|b| (b, PPTX))
        } else if suffix.ends_with(".xlsx") {
            super::studio_xlsx(e, key).map(|b| (b, XLSX))
        } else {
            studio_docx(e, kind, key).map(|b| (b, DOCX))
        };
        let (bytes, mime) = built.map_err(|error| FileError {
            file: name.clone(),
            error,
        })?;
        out.push(StudioFile { name, mime, bytes });
    }
    if let (Some(f), "presentation") = (fonts, kind) {
        let name = format!("{stem}.pdf");
        let bytes = super::studio_pdf(e, f).map_err(|error| FileError {
            file: name.clone(),
            error,
        })?;
        out.push(StudioFile {
            name,
            mime: "application/pdf",
            bytes,
        });
    }
    Ok(out)
}
