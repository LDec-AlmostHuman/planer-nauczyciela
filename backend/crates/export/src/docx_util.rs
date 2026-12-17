//! Shared DOCX building blocks: page setup, AI/tracing footer, metadata, table cells.

use crate::{AI_NOTICE, DocMeta, ExportData, ExportError};
use docx_rs::{
    BreakType, Docx, Footer, PageMargin, PageOrientationType, Paragraph, Run, Shading, ShdType,
    TableCell, WidthType,
};

/// A4 in twips.
const A4_SHORT: u32 = 11_906;
const A4_LONG: u32 = 16_838;

/// New document with page setup, footer and AI metadata.
pub fn base(d: &ExportData, landscape: bool, title: &str) -> Docx {
    base_meta(&d.meta(), landscape, title)
}

/// New document from tracing data (studio materials use this directly).
pub fn base_meta(m: &DocMeta, landscape: bool, title: &str) -> Docx {
    let footer = Footer::new()
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text(AI_NOTICE).size(14).italic()))
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text(m.footer()).size(14)));
    let doc = if landscape {
        Docx::new()
            .page_size(A4_LONG, A4_SHORT)
            .page_orient(PageOrientationType::Landscape)
    } else {
        Docx::new().page_size(A4_SHORT, A4_LONG)
    };
    doc.page_margin(PageMargin::new().top(900).bottom(900).left(900).right(900))
        .footer(footer)
        .created_at(&m.generated_at.to_rfc3339())
        .custom_property("ai_generated", "true")
        .custom_property("ai_notice", AI_NOTICE)
        .custom_property("generator", "Planer nauczyciela")
        .custom_property("school", m.school_name.clone())
        .custom_property("school_year", m.school_year.clone())
        .custom_property("licence_id", m.licence_id.clone())
        .custom_property("title", title)
}

/// Heading paragraph.
pub fn heading(text: &str, size: usize) -> Paragraph {
    Paragraph::new().add_run(Run::new().add_text(text).bold().size(size))
}

/// Plain paragraph.
pub fn para(text: &str) -> Paragraph {
    // 2026-11-10: a lesson's course is one line per timed step - keep the lines.
    let mut run = Run::new().size(20);
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            run = run.add_break(BreakType::TextWrapping);
        }
        run = run.add_text(line);
    }
    Paragraph::new().add_run(run)
}

/// Table cell with text; `header` makes it bold and shaded.
pub fn cell(text: &str, width: usize, header: bool) -> TableCell {
    let mut run = Run::new().add_text(text).size(18);
    if header {
        run = run.bold();
    }
    let c = TableCell::new()
        .add_paragraph(Paragraph::new().add_run(run))
        .width(width, WidthType::Dxa);
    if header {
        c.shading(Shading::new().shd_type(ShdType::Clear).fill("E4EFE9"))
    } else {
        c
    }
}

/// Cell with several lines (one paragraph each).
pub fn cell_lines(lines: &[String], width: usize) -> TableCell {
    let mut c = TableCell::new().width(width, WidthType::Dxa);
    if lines.is_empty() {
        return c.add_paragraph(Paragraph::new());
    }
    for l in lines {
        c = c.add_paragraph(Paragraph::new().add_run(Run::new().add_text(l).size(18)));
    }
    c
}

/// Pack a document into bytes.
pub fn pack(doc: Docx) -> Result<Vec<u8>, ExportError> {
    let mut buf = std::io::Cursor::new(Vec::new());
    // Polish typography (Phase 14): no-break spaces in the text runs of the body and footers.
    let mut xml = doc.build();
    xml.document = crate::docx_typography::polish_part(&xml.document);
    for f in xml.footers.iter_mut() {
        *f = crate::docx_typography::polish_part(f);
    }
    xml.pack(&mut buf)
        .map_err(|e| ExportError::Docx(e.to_string()))?;
    Ok(buf.into_inner())
}
