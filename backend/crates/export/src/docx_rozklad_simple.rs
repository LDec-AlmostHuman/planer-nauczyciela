//! Rozkład materiału in the teacher's own layout (Phase 17, the pilot teacher's ZKR template): the subject,
//! class, hours, a two-column table "Nr lekcji | Temat lekcji" with checkpoint lessons in bold
//! (Ćwiczenia, Utrwalenie, Zaliczenie...) and the usual closing note. The detailed rozkład with
//! goals and requirements is `docx_rozklad`.

use crate::docx_util::{base, heading, pack, para};
use crate::{ExportData, ExportError};
use docx_rs::{Paragraph, Run, Table, TableCell, TableRow, WidthType};

/// Closing note of a teacher's rozkład.
pub const NOTE: &str =
    "Rozkład materiału może być modyfikowany w zależności od warunków i potrzeb.";

/// "Klasa 2HR, 90 godzin / 3 godz. tygodniowo".
pub fn hours_line(d: &ExportData) -> String {
    let mut s = format!("Klasa {}, {} godzin", d.class.name, d.lessons.len());
    if let Some(h) = d.hours_per_week.filter(|h| *h > 0) {
        s.push_str(&format!(" / {h} godz. tygodniowo"));
    }
    // Phase 24 E: the class's school first, as in the other documents' class line.
    match &d.class.school {
        Some(school) => format!("{school} | {s}"),
        None => s,
    }
}

/// Heading subject: the subject, and for vocational classes the qualification as in the pilot teacher's
/// rozkład ("marketing i reklama - PGF.08 Zarządzanie kampanią reklamową").
pub fn subject_line(d: &ExportData) -> String {
    let subject = catalog::pl::class_subject(&d.class.subject, d.class.subject_name.as_deref());
    match d.class.qualification.as_deref() {
        Some(q) => {
            let name = catalog::pl::qualification(q);
            format!("{subject} - {}", name.split(" (").next().unwrap_or(name))
        }
        None => subject.to_string(),
    }
}

/// Checkpoint lessons are printed in bold, as in the teacher's own rozkład.
pub fn is_checkpoint(topic: &str) -> bool {
    domain::rozklad_import::checkpoint(topic).is_some()
}

fn cell(text: &str, width: usize, bold: bool) -> TableCell {
    let mut run = Run::new().add_text(text).size(20);
    if bold {
        run = run.bold();
    }
    TableCell::new()
        .add_paragraph(Paragraph::new().add_run(run))
        .width(width, WidthType::Dxa)
}

/// Build the simple `rozklad.docx`.
pub fn rozklad_simple_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let doc = base(d, false, "Rozkład materiału")
        .add_paragraph(heading(
            &format!("Rozkład materiału: {}", subject_line(d)),
            30,
        ))
        .add_paragraph(para(&hours_line(d)))
        .add_paragraph(para(&format!(
            "Rok szkolny {} | nauczyciel: {}",
            d.school_year, d.teacher_name
        )));
    let mut rows = vec![TableRow::new(vec![
        cell("Nr lekcji", 1300, true),
        cell("Temat lekcji", 8300, true),
    ])];
    // Phase 22 (C3): one row per topic - "5-6." and "Temat (2 godz.)".
    for t in d.topics() {
        let bold = is_checkpoint(&t.first().topic);
        rows.push(TableRow::new(vec![
            cell(&t.number(), 1300, false),
            cell(&t.topic_with_hours(), 8300, bold),
        ]));
    }
    pack(doc.add_table(Table::new(rows)).add_paragraph(para(NOTE)))
}
