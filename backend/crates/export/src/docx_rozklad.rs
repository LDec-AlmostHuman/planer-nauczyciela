//! Rozkład materiału - landscape table of all lessons grouped by unit.

use crate::docx_util::{base, cell, cell_lines, heading, pack, para};
use crate::{ExportData, ExportError, Topic};
use docx_rs::{Table, TableRow};

// Phase 16 (the pilot teacher): without plan tracking the rozkład is topics and hours, not days - Nr, Temat,
// Godz., Cele, Wymagania, Nawiązania; with it, the dated layout of Phase 03.
const W: [usize; 6] = [800, 4400, 900, 3800, 3300, 1800];
const W_DATED: [usize; 6] = [1300, 800, 1200, 5200, 4000, 2500];

/// Build `rozklad.docx`.
pub fn rozklad_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let mut doc = base(d, true, "Rozkład materiału")
        .add_paragraph(heading("Rozkład materiału", 32))
        .add_paragraph(para(&d.class_line()))
        .add_paragraph(para(&format!(
            "Rok szkolny {} | nauczyciel: {} | liczba godzin: {}",
            d.school_year,
            d.teacher_name,
            d.lessons.len()
        )));
    if !d.outline.summary.trim().is_empty() {
        doc = doc.add_paragraph(para(&d.outline.summary));
    }
    let mut rows = vec![header_row(d)];
    for u in &d.outline.units {
        let mut title = format!("Dział {}: {} ({} lekcji)", u.index, u.title, u.lessons);
        if let Some(m) = &u.milestone {
            title.push_str(&format!(
                " - kończy się: {} ({})",
                m.title,
                catalog::pl::milestone(&m.kind)
            ));
        }
        rows.push(TableRow::new(vec![
            cell(&title, W.iter().sum(), true).grid_span(6),
        ]));
        if d.plan_tracking {
            for l in d.lessons.iter().filter(|l| l.unit_index == u.index) {
                rows.push(lesson_row(l));
            }
        } else {
            // Phase 22 (C3): one row per topic, with its hours.
            for t in d
                .topics()
                .iter()
                .filter(|t| t.first().unit_index == u.index)
            {
                rows.push(topic_row(t));
            }
        }
    }
    pack(doc.add_table(Table::new(rows)))
}

fn header_row(d: &ExportData) -> TableRow {
    let names: [&str; 6] = if d.plan_tracking {
        [
            d.period_word(),
            "Nr",
            "Data",
            "Temat",
            "Cele",
            "Praca domowa",
        ]
    } else {
        [
            "Nr",
            "Temat",
            "Godz.",
            "Cele",
            "Wymagania podstawy programowej",
            "Nawiązania do kultury",
        ]
    };
    let w = if d.plan_tracking { W_DATED } else { W };
    TableRow::new(names.iter().zip(w).map(|(n, w)| cell(n, w, true)).collect())
}

fn lesson_row(l: &crate::ExportLesson) -> TableRow {
    let w = W_DATED;
    TableRow::new(vec![
        cell(&l.period_index.to_string(), w[0], false),
        cell(&l.seq.to_string(), w[1], false),
        cell(&l.date_text(), w[2], false),
        cell(&ExportData::hour_topic(l), w[3], false),
        cell_lines(&l.objectives, w[4]),
        cell(l.homework.as_deref().unwrap_or(""), w[5], false),
    ])
}

fn topic_row(t: &Topic<'_>) -> TableRow {
    TableRow::new(vec![
        cell(t.number().trim_end_matches('.'), W[0], false),
        cell(&ExportData::topic_with_reading(t.first()), W[1], false),
        cell(&t.hours.len().to_string(), W[2], false),
        cell_lines(&t.objectives(), W[3]),
        cell_lines(&t.requirements(), W[4]),
        cell_lines(&t.culture_refs(), W[5]),
    ])
}
