//! Student sheets: worksheet (worked, guided, independent tasks) and the two-group quiz, each
//! with a separate teacher key. Phase 22 (the pilot teacher's worksheet): tasks under the headings of their
//! parts A, B and C, with minutes and points; the key adds the points and their total.

use super::StudioExport;
use crate::ExportError;
use crate::docx_util::{base_meta, heading, pack, para};
use docx_rs::{Docx, LineSpacing, Paragraph, Run};
use domain::studio::{Quiz, Worksheet, WorksheetTask};

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "worked" => "Przykład rozwiązany",
        "guided" => "Zadanie z podpowiedzią",
        _ => "Zadanie samodzielne",
    }
}

fn answer_lines(mut doc: Docx, n: u8) -> Docx {
    for _ in 0..n.clamp(1, 12) {
        let line =
            para("______________________________________________________________________________");
        doc = doc.add_paragraph(line.line_spacing(LineSpacing::new().before(220)));
    }
    doc
}

/// Heading of a worksheet part (Phase 22).
pub(super) fn part_label(part: &str) -> Option<&'static str> {
    Some(match part {
        "A" => "Część A - podstawy",
        "B" => "Część B - zastosowanie",
        "C" => "Część C - rozszerzenie lub praca domowa",
        _ => return None,
    })
}

/// "(5 min, 2 pkt)" after a task's heading; empty when neither is given.
pub(super) fn time_points(t: &WorksheetTask) -> String {
    let mut bits = Vec::new();
    if t.minutes > 0 {
        bits.push(format!("{} min", t.minutes));
    }
    if t.points > 0 {
        bits.push(format!("{} pkt", t.points));
    }
    if bits.is_empty() {
        String::new()
    } else {
        format!(" ({})", bits.join(", "))
    }
}

/// Total points of the tasks.
pub(super) fn total_points(tasks: &[WorksheetTask]) -> u32 {
    tasks.iter().map(|t| u32::from(t.points)).sum()
}

fn name_line(doc: Docx) -> Docx {
    doc.add_paragraph(para(
        "Imię i nazwisko: ______________________________   Data: ____________",
    ))
}

/// Worksheet for students, or (`key`) the teacher's answer key.
pub fn worksheet(e: &StudioExport, w: &Worksheet, key: bool) -> Result<Vec<u8>, ExportError> {
    let title = if key {
        format!("{} - klucz", w.title)
    } else {
        w.title.clone()
    };
    let mut doc = base_meta(&e.meta, false, &title)
        .add_paragraph(heading(&title, 30))
        .add_paragraph(para(&e.context_line));
    if !key {
        doc = name_line(doc);
    }
    doc = tasks(doc, &w.tasks, key);
    pack(doc)
}

/// The tasks of a worksheet (or of the adapted version), with their part headings and the
/// total of the points; `key` adds the answers.
pub(super) fn tasks(mut doc: Docx, list: &[WorksheetTask], key: bool) -> Docx {
    let mut part = "";
    for (i, t) in list.iter().enumerate() {
        if t.part != part {
            part = &t.part;
            if let Some(label) = part_label(part) {
                doc = doc
                    .add_paragraph(heading(label, 26).line_spacing(LineSpacing::new().before(320)));
            }
        }
        doc = doc
            .add_paragraph(
                heading(
                    &format!("{}. {}{}", i + 1, kind_label(&t.kind), time_points(t)),
                    22,
                )
                .line_spacing(LineSpacing::new().before(240)),
            )
            .add_paragraph(para(&t.instruction));
        let show_steps = key || t.kind != "independent";
        if show_steps {
            for (n, s) in t.steps.iter().enumerate() {
                doc = doc.add_paragraph(para(&format!("Krok {}: {s}", n + 1)));
            }
        }
        if !t.hints.is_empty() && t.kind != "worked" {
            doc = doc.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("Wskazówka: {}", t.hints.join("; ")))
                        .italic()
                        .size(20),
                ),
            );
        }
        doc = if key {
            doc.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("Odpowiedź: {}", t.answer))
                        .bold()
                        .size(20),
                ),
            )
        } else if t.kind == "worked" {
            doc
        } else {
            answer_lines(doc, t.lines.max(3))
        };
    }
    let total = total_points(list);
    if total > 0 {
        doc = doc.add_paragraph(
            heading(&format!("Razem: {total} pkt"), 22)
                .line_spacing(LineSpacing::new().before(320)),
        );
    }
    doc
}

/// Quiz (group A and B on separate pages), or (`key`) answers and grading.
pub fn quiz(e: &StudioExport, q: &Quiz, key: bool) -> Result<Vec<u8>, ExportError> {
    let title = if key {
        format!("{} - klucz", q.title)
    } else {
        q.title.clone()
    };
    let mut doc = base_meta(&e.meta, false, &title);
    for (vi, v) in q.variants.iter().enumerate() {
        let total: u32 = v.questions.iter().map(|x| u32::from(x.points)).sum();
        let mut h = Paragraph::new().add_run(
            Run::new()
                .add_text(format!("{title} - grupa {}", v.name))
                .bold()
                .size(30),
        );
        if vi > 0 {
            h = h.page_break_before(true);
        }
        doc = doc.add_paragraph(h).add_paragraph(para(&format!(
            "{} | czas: {} min | punkty: {total}",
            e.context_line, q.minutes
        )));
        if !key {
            doc = name_line(doc);
        }
        for (i, x) in v.questions.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!("{}. {} ({} pkt)", i + 1, x.text, x.points)));
            for (oi, o) in x.options.iter().enumerate() {
                let letter = char::from(b'a' + (oi as u8 % 26));
                doc = doc.add_paragraph(para(&format!("    {letter}) {o}")));
            }
            doc = if key {
                doc.add_paragraph(
                    Paragraph::new().add_run(
                        Run::new()
                            .add_text(format!("Odpowiedź: {}", x.answer))
                            .bold()
                            .size(20),
                    ),
                )
            } else if x.kind == "choice" {
                doc
            } else {
                answer_lines(doc, 3)
            };
        }
    }
    if key && !q.grading.is_empty() {
        doc = doc
            .add_paragraph(heading("Ocenianie", 22))
            .add_paragraph(para(&q.grading));
    }
    pack(doc)
}
