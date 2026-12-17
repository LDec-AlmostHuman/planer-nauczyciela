//! Pakiet wsparcia ("korepetycje") - per unit: explanation, worked example, diagnostic quiz,
//! graded exercises with hints, catch-up plan, and solutions at the end of the unit.

use crate::docx_util::{base, heading, pack, para};
use crate::{ExportData, ExportError};

/// Build `korepetycje.docx`.
pub fn support_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let mut doc = base(d, false, "Pakiet wsparcia")
        .add_paragraph(heading("Pakiet wsparcia - materiały wyrównawcze", 32))
        .add_paragraph(para(&d.class_line()))
        .add_paragraph(para(
            "Dla uczniów, którzy potrzebują dodatkowej pomocy. Najpierw sprawdź się pytaniami \
diagnostycznymi, potem przeczytaj wyjaśnienie i rozwiąż zadania - od najłatwiejszych.",
        ));
    for (index, title, m) in d.units_with_materials() {
        let s = &m.support;
        doc = doc
            .add_paragraph(heading(&format!("Dział {index}: {title}"), 26))
            .add_paragraph(heading("Sprawdź, co już umiesz", 22));
        for (i, q) in s.diagnostic.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!("{}. {}", i + 1, q.question)));
        }
        doc = doc
            .add_paragraph(heading("Wyjaśnienie", 22))
            .add_paragraph(para(&s.explanation))
            .add_paragraph(heading("Przykład krok po kroku", 22))
            .add_paragraph(para(&s.worked_example))
            .add_paragraph(heading("Zadania", 22));
        let mut ex = s.exercises.clone();
        ex.sort_by_key(|e| e.level);
        for (i, e) in ex.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!(
                "{}. (poziom {}) {} Wskazówka: {}",
                i + 1,
                e.level,
                e.question,
                e.hint
            )));
        }
        doc = doc
            .add_paragraph(heading("Plan nadrobienia zaległości", 22))
            .add_paragraph(para(&s.catch_up));
        doc = doc.add_paragraph(heading("Rozwiązania", 22));
        for (i, q) in s.diagnostic.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!("Pytanie {}: {}", i + 1, q.answer)));
        }
        for (i, e) in ex.iter().enumerate() {
            doc = doc.add_paragraph(para(&format!("Zadanie {}: {}", i + 1, e.answer)));
        }
    }
    pack(doc)
}
