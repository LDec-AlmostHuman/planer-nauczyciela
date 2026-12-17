//! Teacher-facing studio documents: scenario (with the proposal summary), vademecum and the
//! presentation handout.

use super::StudioExport;
use crate::ExportError;
use crate::docx_util::{base_meta, heading, pack, para};
use docx_rs::{Docx, Paragraph, Run};
use domain::studio::{Presentation, Scenario, Vademecum};

fn header(e: &StudioExport, title: &str) -> Docx {
    base_meta(&e.meta, false, title)
        .add_paragraph(heading(&format!("{title}: {}", e.proposal.title), 30))
        .add_paragraph(para(&format!(
            "{} | {} min | nauczyciel: {}",
            e.context_line, e.duration, e.teacher_name
        )))
}

fn bullets(mut doc: Docx, items: &[String]) -> Docx {
    for i in items {
        doc = doc.add_paragraph(para(&format!("• {i}")));
    }
    doc
}

fn lead(label: &str, text: &str) -> Paragraph {
    Paragraph::new()
        .add_run(Run::new().add_text(format!("{label}: ")).bold().size(20))
        .add_run(Run::new().add_text(text).size(20))
}

/// `scenariusz.docx`: goal, success criteria, requirements, adaptations, then timed steps.
pub fn scenario(e: &StudioExport, s: &Scenario) -> Result<Vec<u8>, ExportError> {
    let p = &e.proposal;
    let mut doc = header(e, "Scenariusz lekcji").add_paragraph(lead("Cel lekcji", &p.goal));
    // Phase 20 (the pilot teacher chose "odwrócona klasa" and saw it nowhere): the lesson form, as a label.
    if !p.form.trim().is_empty() {
        doc = doc.add_paragraph(lead(
            "Forma lekcji",
            catalog::pl::lesson_form(p.form.trim()),
        ));
    }
    doc = doc.add_paragraph(heading("Kryteria sukcesu", 22));
    doc = bullets(doc, &p.success_criteria);
    if !p.requirements.is_empty() {
        doc = doc.add_paragraph(heading("Wymagania podstawy programowej", 22));
        let reqs: Vec<String> = p
            .requirements
            .iter()
            .map(|r| {
                r.code
                    .as_ref()
                    .map_or(r.text.clone(), |c| format!("{c} {}", r.text))
            })
            .collect();
        doc = bullets(doc, &reqs);
    }
    // Phase 25 B3 (2026-12-12): the texts of the podstawa's reading lists, the obligatory marked.
    if !p.readings.is_empty() {
        doc = doc.add_paragraph(heading("Lektury z podstawy programowej", 22));
        let texts: Vec<String> = p
            .readings
            .iter()
            .map(|r| {
                let text = r.text.trim_end_matches([';', '.', ',']);
                if r.obligatory {
                    format!("{text} (lektura obowiązkowa)")
                } else {
                    text.to_string()
                }
            })
            .collect();
        doc = bullets(doc, &texts);
    }
    doc = doc.add_paragraph(heading("Cele lekcji - uczeń:", 22));
    doc = bullets(doc, &s.objectives);
    // Phase 17: the standard Polish scenario (the pilot teacher's sample) - goals in the pupils' words,
    // methods, forms of work and teaching aids.
    for (label, items) in [
        ("Cele w języku ucznia", &s.student_goals),
        ("Metody pracy", &s.methods),
        ("Formy pracy", &s.forms),
        ("Środki dydaktyczne", &s.aids),
    ] {
        if !items.is_empty() {
            doc = doc.add_paragraph(heading(label, 22));
            // Phase 20: older scenarios list equipment codes ("computers") - shown as labels.
            let plain: Vec<String> = items
                .iter()
                .map(|x| catalog::pl::plain_equipment(x))
                .collect();
            doc = bullets(doc, &plain);
        }
    }
    if !s.prior_knowledge.is_empty() {
        doc = doc.add_paragraph(lead("Potrzebna wiedza", &s.prior_knowledge));
    }
    if !p.adaptations.is_empty() {
        doc = doc.add_paragraph(heading("Dostosowania", 22));
        let a: Vec<String> = p
            .adaptations
            .iter()
            .map(|a| format!("{} - {}", a.need, a.reaction))
            .collect();
        doc = bullets(doc, &a);
    }
    doc = doc.add_paragraph(heading("Przebieg lekcji", 26));
    let mut phase = "";
    for (i, st) in s.steps.iter().enumerate() {
        if st.phase != phase {
            phase = st.phase.as_str();
            if let Some(name) = phase_name(phase) {
                doc = doc.add_paragraph(heading(name, 24));
            }
        }
        doc = doc
            .add_paragraph(heading(
                &format!("{}. {} ({} min)", i + 1, st.title, st.minutes),
                22,
            ))
            .add_paragraph(lead("Nauczyciel", &st.teacher));
        if !st.explanation.is_empty() {
            doc = doc.add_paragraph(lead("Wyjaśnienie", &st.explanation));
        }
        for (label, items) in [
            ("Oczekiwane odpowiedzi", &st.expected_answers),
            ("Typowe błędy", &st.typical_mistakes),
            ("Jak pomóc", &st.help),
        ] {
            if !items.is_empty() {
                doc = doc.add_paragraph(lead(label, &items.join("; ")));
            }
        }
    }
    if !s.closure.is_empty() {
        doc = doc
            .add_paragraph(heading("Podsumowanie", 22))
            .add_paragraph(para(&s.closure));
    }
    if !p.warnings.is_empty() {
        doc = doc.add_paragraph(heading("Uwagi do sprawdzenia", 22));
        doc = bullets(doc, &p.warnings);
    }
    pack(doc)
}

/// `vademecum.docx`: short reference for students.
pub fn vademecum(e: &StudioExport, v: &Vademecum) -> Result<Vec<u8>, ExportError> {
    let mut doc = base_meta(&e.meta, false, "Vademecum")
        .add_paragraph(heading(&v.title, 30))
        .add_paragraph(para(&e.context_line));
    for s in &v.sections {
        doc = doc.add_paragraph(heading(&s.title, 24));
        for it in &s.items {
            doc = doc.add_paragraph(lead(&it.term, &it.explanation));
            if let Some(x) = &it.example {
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
    pack(doc)
}

/// `prezentacja.docx`: slide texts with speaker notes (handout for the teacher).
pub fn handout(e: &StudioExport, p: &Presentation) -> Result<Vec<u8>, ExportError> {
    let mut doc = header(e, "Prezentacja - konspekt slajdów");
    for (i, s) in p.slides.iter().enumerate() {
        doc = doc.add_paragraph(heading(&format!("Slajd {}: {}", i + 1, s.title), 22));
        doc = bullets(doc, &s.bullets);
        if let Some(x) = &s.example {
            doc = doc.add_paragraph(lead("Przykład", x));
        }
        if let Some(n) = &s.notes {
            doc = doc.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text(format!("Notatki: {n}"))
                        .italic()
                        .size(18),
                ),
            );
        }
    }
    pack(doc)
}

/// Heading of a lesson phase in the standard Polish scenario.
fn phase_name(code: &str) -> Option<&'static str> {
    match code {
        "intro" => Some("Faza wprowadzająca"),
        "main" => Some("Faza realizacyjna"),
        "summary" => Some("Faza podsumowująca"),
        _ => None,
    }
}
