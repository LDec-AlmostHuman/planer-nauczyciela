//! Konspekty - one lesson plan per lesson (portrait).

use crate::docx_util::{base, heading, pack, para};
use crate::{ExportData, ExportError};
use docx_rs::{BreakType, Paragraph, Run};

/// Build `konspekty.docx`.
pub fn konspekty_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let mut doc = base(d, false, "Konspekty lekcji")
        .add_paragraph(heading("Konspekty lekcji", 32))
        .add_paragraph(para(&d.class_line()))
        .add_paragraph(para(&format!(
            "Rok szkolny {} | nauczyciel: {}",
            d.school_year, d.teacher_name
        )));
    for (i, l) in d.lessons.iter().enumerate() {
        if i > 0 {
            doc =
                doc.add_paragraph(Paragraph::new().add_run(Run::new().add_break(BreakType::Page)));
        }
        doc = doc
            .add_paragraph(heading(
                &format!("Lekcja {}: {}", l.seq, ExportData::hour_topic(l)),
                26,
            ))
            .add_paragraph(para(&if d.plan_tracking {
                format!(
                    "Data: {} | {} {} | Dział {}: {}",
                    l.date_text(),
                    d.period_word(),
                    l.period_index,
                    l.unit_index,
                    d.unit_title(l.unit_index)
                )
            } else {
                format!("Dział {}: {}", l.unit_index, d.unit_title(l.unit_index))
            }))
            .add_paragraph(heading("Cele lekcji", 22));
        for o in &l.objectives {
            doc = doc.add_paragraph(para(&format!("- {o}")));
        }
        doc = doc
            .add_paragraph(heading("Przebieg lekcji", 22))
            .add_paragraph(para(&l.activities));
        // Phase 16 (the pilot teacher): references to culture and pop culture.
        if !l.culture_refs.is_empty() {
            doc = doc.add_paragraph(heading("Nawiązania do kultury", 22));
            for r in &l.culture_refs {
                doc = doc.add_paragraph(para(&format!("- {r}")));
            }
        }
        if let Some(h) = &l.homework {
            doc = doc
                .add_paragraph(heading("Praca domowa", 22))
                .add_paragraph(para(h));
        }
    }
    pack(doc)
}
