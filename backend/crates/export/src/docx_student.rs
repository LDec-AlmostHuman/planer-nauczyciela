//! Pakiet ucznia - schedule, homework, unit summaries, key terms and exercises (no answers).

use crate::docx_util::{base, cell, heading, pack, para};
use crate::{ExportData, ExportError};
use docx_rs::{Table, TableRow};

const W: [usize; 4] = [1300, 1300, 4200, 2700];

/// Build `pakiet-ucznia.docx`.
pub fn student_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let mut doc = base(d, false, "Pakiet ucznia")
        .add_paragraph(heading("Pakiet ucznia", 32))
        .add_paragraph(para(&d.class_line()))
        .add_paragraph(para(&format!(
            "Rok szkolny {} | nauczyciel: {}",
            d.school_year, d.teacher_name
        )))
        .add_paragraph(heading("Harmonogram lekcji", 26));
    let mut rows = vec![TableRow::new(vec![
        cell(d.period_word(), W[0], true),
        cell("Data", W[1], true),
        cell("Temat", W[2], true),
        cell("Praca domowa", W[3], true),
    ])];
    for l in &d.lessons {
        rows.push(TableRow::new(vec![
            cell(&l.period_index.to_string(), W[0], false),
            cell(&l.date_text(), W[1], false),
            cell(&ExportData::hour_topic(l), W[2], false),
            cell(l.homework.as_deref().unwrap_or(""), W[3], false),
        ]));
    }
    doc = doc.add_table(Table::new(rows));
    for (index, title, m) in d.units_with_materials() {
        doc = doc
            .add_paragraph(heading(&format!("Dział {index}: {title}"), 26))
            .add_paragraph(para(&m.summary))
            .add_paragraph(heading("Najważniejsze pojęcia", 22));
        for t in &m.key_terms {
            doc = doc.add_paragraph(para(&format!("{} - {}", t.term, t.definition)));
        }
        doc = doc.add_paragraph(heading("Zadania do samodzielnej pracy", 22));
        for (i, q) in m.exercises.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!("{}. {}", i + 1, q.question)));
        }
        doc = doc.add_paragraph(heading("Wymagania na oceny", 22));
        for (level, items) in crate::docx_plan::levels(&m.requirements) {
            doc = doc.add_paragraph(para(&format!("{level}: {}", items.join("; "))));
        }
    }
    pack(doc)
}

/// Build `klucz-odpowiedzi.docx` (teacher only).
pub fn key_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let mut doc = base(d, false, "Klucz odpowiedzi")
        .add_paragraph(heading("Klucz odpowiedzi (dla nauczyciela)", 32))
        .add_paragraph(para(&d.class_line()));
    for (index, title, m) in d.units_with_materials() {
        doc = doc
            .add_paragraph(heading(&format!("Dział {index}: {title}"), 26))
            .add_paragraph(heading("Zadania z pakietu ucznia", 22));
        for (i, q) in m.exercises.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!(
                "{}. {} - odpowiedź: {}",
                i + 1,
                q.question,
                q.answer
            )));
        }
        doc = doc.add_paragraph(heading("Pytania diagnostyczne (pakiet wsparcia)", 22));
        for (i, q) in m.support.diagnostic.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!(
                "{}. {} - odpowiedź: {}",
                i + 1,
                q.question,
                q.answer
            )));
        }
    }
    pack(doc)
}
