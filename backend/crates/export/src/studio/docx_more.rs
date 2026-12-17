//! Phase 21 (the pilot teacher's nine materials): DOCX of the pupils' note, the test (groups A/B on separate
//! pages, the key with the grading scale in points), the exit tickets (several per page, to cut)
//! and the answer key of the whole pack. Phase 22 (the pilot teacher's prototype): the note's paragraphs,
//! the review page after the tickets, and the key's points, case study, adapted version and
//! check question.

use super::StudioExport;
use crate::ExportError;
use crate::docx_util::{base_meta, heading, pack, para};
use docx_rs::{Docx, LineSpacing, Paragraph, Run};
use domain::studio::{AnswerKey, ExitTicket, Note, Quiz, QuizVariant, Test, WorksheetTask};

pub(super) fn bold_lead(label: &str, text: &str) -> Paragraph {
    Paragraph::new()
        .add_run(Run::new().add_text(format!("{label}: ")).bold().size(20))
        .add_run(Run::new().add_text(text).size(20))
}

pub(super) fn spaced(p: Paragraph) -> Paragraph {
    p.line_spacing(LineSpacing::new().before(200))
}

/// `notatka.docx`: sections with points, the terms ("słowniczek") and "Zapamiętaj".
pub fn note(e: &StudioExport, n: &Note) -> Result<Vec<u8>, ExportError> {
    let mut doc = base_meta(&e.meta, false, &n.title)
        .add_paragraph(heading(&n.title, 30))
        .add_paragraph(para(&e.context_line));
    for s in &n.sections {
        doc = section(doc, s);
    }
    if !n.terms.is_empty() {
        doc = doc.add_paragraph(spaced(heading("Słowniczek", 24)));
        for t in &n.terms {
            doc = doc.add_paragraph(bold_lead(&t.term, &t.explanation));
            if let Some(x) = &t.example {
                doc = doc.add_paragraph(
                    Paragraph::new().add_run(
                        Run::new()
                            .add_text(format!("Przykład: {x}"))
                            .italic()
                            .size(20),
                    ),
                );
            }
        }
    }
    if !n.remember.is_empty() {
        doc = doc.add_paragraph(spaced(heading("Zapamiętaj", 24)));
        for r in &n.remember {
            doc = doc.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text(format!("★ {r}")).bold().size(20)),
            );
        }
    }
    pack(doc)
}

/// A note section: heading, paragraphs (Phase 22) and points.
pub(super) fn section(mut doc: Docx, s: &domain::studio::NoteSection) -> Docx {
    doc = doc.add_paragraph(spaced(heading(&s.title, 24)));
    for p in s
        .text
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        doc = doc.add_paragraph(para(p).line_spacing(LineSpacing::new().after(120)));
    }
    for p in &s.points {
        doc = doc.add_paragraph(para(&format!("• {p}")));
    }
    doc
}

fn points(v: &QuizVariant) -> u32 {
    v.questions.iter().map(|q| u32::from(q.points)).sum()
}

/// The grading scale of each group, in percent and points.
fn scale_text(t: &Test) -> String {
    t.variants
        .iter()
        .map(|v| {
            let total = points(v);
            let steps: Vec<String> = t
                .scale
                .iter()
                .zip(t.thresholds(total))
                .map(|(s, (grade, from))| format!("{grade}: od {}% ({from} pkt)", s.from_percent))
                .collect();
            format!("Grupa {} ({total} pkt): {}", v.name, steps.join("; "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `sprawdzian.docx` (groups A and B), or (`key`) the answers and the grading scale.
pub fn test(e: &StudioExport, t: &Test, key: bool) -> Result<Vec<u8>, ExportError> {
    let as_quiz = Quiz {
        title: t.title.clone(),
        minutes: t.minutes,
        variants: t.variants.clone(),
        grading: scale_text(t),
    };
    super::docx_sheets::quiz(e, &as_quiz, key)
}

/// Tickets on one page: more when they are short.
fn per_page(t: &ExitTicket) -> usize {
    if t.prompts.len() <= 2 { 4 } else { 3 }
}

/// `bilet-wyjscia.docx`: one page of identical tickets, separated by cut lines.
pub fn exit_ticket(e: &StudioExport, t: &ExitTicket) -> Result<Vec<u8>, ExportError> {
    let mut doc: Docx = base_meta(&e.meta, false, &t.title);
    let cut =
        "✂ - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -";
    for i in 0..per_page(t) {
        if i > 0 {
            doc = doc.add_paragraph(spaced(para(cut)));
        }
        doc = doc
            .add_paragraph(heading(&format!("{} - {}", t.title, e.topic), 22))
            .add_paragraph(para("Imię i nazwisko: ______________________________"));
        for (n, p) in t.prompts.iter().enumerate() {
            doc = doc.add_paragraph(spaced(para(&format!("{}. {}", n + 1, p.text))));
            doc = match p.kind.as_str() {
                "scale" | "choice" if !p.options.is_empty() => {
                    let row: Vec<String> = p.options.iter().map(|o| format!("☐ {o}")).collect();
                    doc.add_paragraph(para(&format!("    {}", row.join("     "))))
                }
                _ => doc.add_paragraph(para(
                    "______________________________________________________________________________",
                )),
            };
        }
    }
    pack(review(doc, e, t))
}

/// Phase 22 (the pilot teacher's "Powtórka"): a page after the tickets with the self-check list and the
/// check question - its answer is in the answer key. A page of its own, so it names the class.
fn review(mut doc: Docx, e: &StudioExport, t: &ExitTicket) -> Docx {
    if t.checklist.is_empty() && t.check.is_none() {
        return doc;
    }
    doc = doc.add_paragraph(
        Paragraph::new()
            .add_run(Run::new().add_text("Powtórka").bold().size(30))
            .page_break_before(true),
    );
    doc = doc.add_paragraph(para(&format!("{} | {}", e.context_line, e.topic)));
    if !t.checklist.is_empty() {
        doc = doc.add_paragraph(spaced(heading("Lista kontrolna", 24)));
        for c in &t.checklist {
            doc = doc.add_paragraph(para(&format!("☐ {c}")));
        }
    }
    if let Some(q) = &t.check {
        doc = doc
            .add_paragraph(spaced(heading("Pytanie sprawdzające", 24)))
            .add_paragraph(para(&q.text));
        for (i, o) in q.options.iter().enumerate() {
            let letter = char::from(b'a' + (i as u8 % 26));
            doc = doc.add_paragraph(para(&format!("    {letter}) {o}")));
        }
        if !q.hint.is_empty() {
            doc = doc.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("Podpowiedź: {}", q.hint))
                        .italic()
                        .size(20),
                ),
            );
        }
    }
    doc
}

fn answer(doc: Docx, label: &str, text: &str) -> Docx {
    doc.add_paragraph(bold_lead(label, text))
}

/// Answers of a worksheet's (or the adapted version's) tasks with their points and the total.
fn task_answers(mut doc: Docx, title: &str, tasks: &[WorksheetTask]) -> Docx {
    doc = doc.add_paragraph(spaced(heading(title, 24)));
    for (i, t) in tasks.iter().enumerate() {
        let label = match t.points {
            0 => format!("Zadanie {}", i + 1),
            p => format!("Zadanie {} ({p} pkt)", i + 1),
        };
        doc = answer(doc, &label, &t.answer);
    }
    match super::docx_sheets::total_points(tasks) {
        0 => doc,
        total => answer(doc, "Razem", &format!("{total} pkt")),
    }
}

/// `klucz-odpowiedzi.docx`: every answer of the pack in one place, for the teacher.
pub fn answer_key(e: &StudioExport, k: &AnswerKey) -> Result<Vec<u8>, ExportError> {
    let title = format!("Klucz odpowiedzi: {}", e.topic);
    let mut doc = base_meta(&e.meta, false, &title)
        .add_paragraph(heading(&title, 30))
        .add_paragraph(para(&e.context_line));
    if let Some(w) = &k.worksheet {
        doc = task_answers(doc, &format!("Karta pracy: {}", w.title), &w.tasks);
    }
    if let Some(x) = &k.examples {
        let c = &x.case_study;
        doc = doc.add_paragraph(spaced(heading(
            &format!("Studium przypadku: {}", c.title),
            24,
        )));
        for (i, q) in c.questions.iter().enumerate() {
            doc = answer(doc, &format!("{}. {}", i + 1, q.text), &q.answer);
        }
    }
    if let Some(a) = &k.adapted {
        doc = task_answers(doc, &format!("Wersja dostosowana: {}", a.title), &a.tasks);
    }
    if let Some(q) = &k.check {
        let correct = q
            .correct()
            .and_then(|i| q.options.get(i).map(|o| (i, o)))
            .map_or(q.answer.clone(), |(i, o)| {
                format!("{}) {o}", char::from(b'a' + (i as u8 % 26)))
            });
        doc = doc
            .add_paragraph(spaced(heading("Powtórka: pytanie sprawdzające", 24)))
            .add_paragraph(para(&q.text));
        doc = answer(doc, "Odpowiedź", &correct);
        if !q.feedback.is_empty() {
            doc = answer(doc, "Informacja zwrotna", &q.feedback);
        }
    }
    let groups = |mut doc: Docx, name: &str, variants: &[QuizVariant]| {
        for v in variants {
            doc = doc.add_paragraph(spaced(heading(&format!("{name} - grupa {}", v.name), 24)));
            for (i, q) in v.questions.iter().enumerate() {
                doc = answer(doc, &format!("{}. ({} pkt)", i + 1, q.points), &q.answer);
            }
        }
        doc
    };
    if let Some(q) = &k.quiz {
        doc = groups(doc, &format!("Kartkówka: {}", q.title), &q.variants);
        if !q.grading.is_empty() {
            doc = answer(doc, "Ocenianie", &q.grading);
        }
    }
    if let Some(t) = &k.test {
        doc = groups(doc, &format!("Sprawdzian: {}", t.title), &t.variants);
        doc = doc
            .add_paragraph(spaced(heading("Skala ocen sprawdzianu", 22)))
            .add_paragraph(para(&scale_text(t)));
    }
    pack(doc)
}
