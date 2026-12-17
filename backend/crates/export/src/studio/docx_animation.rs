//! `animacja.docx` (Phase 12, COMPLIANCE-REVIEW: CR-03): the starter animation as a script with
//! timings - narration, what is shown, on-screen text - for the teacher.

use super::StudioExport;
use crate::ExportError;
use crate::docx_util::{base_meta, heading, pack, para};
use docx_rs::{Paragraph, Run};
use domain::studio::animation::Animation;

/// Build the script document.
pub fn script(e: &StudioExport, a: &Animation) -> Result<Vec<u8>, ExportError> {
    let total: u32 = a.scenes.iter().map(|s| u32::from(s.seconds)).sum();
    let mut doc = base_meta(&e.meta, false, "Animacja - scenariusz")
        .add_paragraph(heading(&a.title, 30))
        .add_paragraph(para(&format!("{} | {} scen, razem {} s", e.context_line, a.scenes.len(), total)))
        .add_paragraph(Paragraph::new().add_run(
            Run::new().add_text("Animacja przygotowana z pomocą AI; w portalu odtwarzana z syntetycznym głosem przeglądarki.").italic().size(18),
        ));
    let mut at = 0u32;
    for (i, s) in a.scenes.iter().enumerate() {
        let end = at + u32::from(s.seconds);
        doc = doc
            .add_paragraph(heading(&format!("Scena {} ({}-{} s)", i + 1, at, end), 22))
            .add_paragraph(para(&format!("Lektor: {}", s.narration)));
        if !s.visual.is_empty() {
            doc = doc.add_paragraph(para(&format!("Obraz: {}", s.visual)));
        }
        if !s.on_screen_text.is_empty() {
            doc = doc.add_paragraph(para(&format!("Napis: {}", s.on_screen_text)));
        }
        at = end;
    }
    pack(doc)
}
