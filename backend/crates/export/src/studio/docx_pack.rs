//! Phase 22 (the pilot teacher's prototype): DOCX of the kinds added to match his pack - the
//! examples with the case study (`przyklady.docx`, the questions with lines; the answers are in
//! the answer key) and the class-wide adapted version (`wersja-dostosowana.docx`, in a larger
//! type: the note in plain language, the steps and the simpler tasks).

use super::StudioExport;
use super::docx_more::{bold_lead, section, spaced};
use crate::ExportError;
use crate::docx_util::{base_meta, cell, heading, pack, para};
use docx_rs::{LineSpacing, Paragraph, Run, Table, TableRow};
use domain::studio::{Adapted, Examples};

/// Width of the case-study table on an A4 page with the studio margins (twips).
const TABLE_WIDTH: usize = 9900;

fn lines(n: usize) -> Vec<Paragraph> {
    (0..n)
        .map(|_| {
            para("______________________________________________________________________________")
                .line_spacing(LineSpacing::new().before(220))
        })
        .collect()
}

/// `przyklady.docx`: the examples, then the case study with its data and questions.
pub fn examples(e: &StudioExport, x: &Examples) -> Result<Vec<u8>, ExportError> {
    let mut doc = base_meta(&e.meta, false, &x.title)
        .add_paragraph(heading(&x.title, 30))
        .add_paragraph(para(&e.context_line));
    for (i, ex) in x.examples.iter().enumerate() {
        doc = doc
            .add_paragraph(spaced(heading(&format!("{}. {}", i + 1, ex.title), 24)))
            .add_paragraph(bold_lead("Sytuacja", &ex.situation))
            .add_paragraph(bold_lead("Analiza", &ex.analysis))
            .add_paragraph(bold_lead("Co pokazuje przykład", &ex.shows));
    }
    let c = &x.case_study;
    doc = doc
        .add_paragraph(
            Paragraph::new()
                .add_run(
                    Run::new()
                        .add_text(format!("Studium przypadku: {}", c.title))
                        .bold()
                        .size(28),
                )
                .page_break_before(true),
        )
        .add_paragraph(para(&c.description));
    if let Some(cols) = c.table.iter().map(Vec::len).max().filter(|n| *n > 0) {
        let width = TABLE_WIDTH / cols;
        let rows = c.table.iter().enumerate().map(|(r, row)| {
            let cells = (0..cols)
                .map(|i| cell(row.get(i).map_or("", String::as_str), width, r == 0))
                .collect();
            TableRow::new(cells)
        });
        doc = doc.add_table(Table::new(rows.collect()));
    }
    doc = doc.add_paragraph(spaced(heading("Pytania do analizy", 24)));
    for (i, q) in c.questions.iter().enumerate() {
        doc = doc.add_paragraph(spaced(para(&format!("{}. {}", i + 1, q.text))));
        for l in lines(3) {
            doc = doc.add_paragraph(l);
        }
    }
    pack(doc)
}

/// `wersja-dostosowana.docx`: the same lesson in simpler words, for the whole class.
pub fn adapted(e: &StudioExport, a: &Adapted) -> Result<Vec<u8>, ExportError> {
    let mut doc = base_meta(&e.meta, false, &a.title)
        .add_paragraph(heading(&a.title, 32))
        .add_paragraph(para(&e.context_line))
        .add_paragraph(para(
            "Imię i nazwisko: ______________________________   Data: ____________",
        ));
    for s in &a.sections {
        doc = section(doc, s);
    }
    if !a.steps.is_empty() {
        doc = doc.add_paragraph(spaced(heading("Jak pracować - krok po kroku", 24)));
        for (i, s) in a.steps.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!("{}. {s}", i + 1)));
        }
    }
    doc = super::docx_sheets::tasks(doc, &a.tasks, false);
    pack(doc)
}
