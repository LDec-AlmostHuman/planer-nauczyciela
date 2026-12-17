//! Export smoke tests with a small sample programme (fonts from the Debian package).

mod common;

use common::{FONT_DIR, docx_text, sample};
use export::Fonts;
use std::io::Read;

#[test]
fn test_rozklad_docx_has_lessons_ai_footer_and_metadata() {
    let b = export::rozklad_docx(&sample()).unwrap();
    let doc = docx_text(&b, "word/document.xml");
    // Phase 14: Polish typography - no-break spaces before dashes and after single-letter words.
    assert!(doc.contains("Źródła reklamy\u{a0}- żółć i\u{a0}gęś 6"));
    assert!(doc.contains("Dział 2: Kampanie"));
    assert!(doc.contains("lektura: Pan Tadeusz\u{a0}- Adam Mickiewicz"));
    let custom = docx_text(&b, "docProps/custom.xml");
    assert!(custom.contains("ai_generated") && custom.contains("lic-123"));
    let footers: String = (1..=3)
        .filter_map(|i| {
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(&b)).ok()?;
            let mut s = String::new();
            z.by_name(&format!("word/footer{i}.xml"))
                .ok()?
                .read_to_string(&mut s)
                .ok()?;
            Some(s)
        })
        .collect();
    assert!(footers.contains("sztucznej inteligencji"));
}

#[test]
fn test_konspekty_docx_has_every_lesson() {
    let b = export::konspekty_docx(&sample()).unwrap();
    let doc = docx_text(&b, "word/document.xml");
    assert_eq!(doc.matches("Cele lekcji").count(), 6);
}

#[test]
fn test_timed_steps_stay_on_their_own_lines() {
    // 2026-11-10: the course is one line per timed step.
    let mut d = sample();
    d.lessons[0].activities =
        "10 min - Wprowadzenie\n25 min - Praca w parach\n10 min - Podsumowanie".into();
    let doc = docx_text(&export::konspekty_docx(&d).unwrap(), "word/document.xml");
    assert!(doc.contains("Podsumowanie"));
    assert!(
        doc.matches(r#"<w:br w:type="textWrapping""#).count() >= 2,
        "line breaks kept"
    );
}

#[test]
fn test_ics_has_one_event_per_lesson() {
    let s = String::from_utf8(export::lessons_ics(&sample())).unwrap();
    assert_eq!(s.matches("BEGIN:VEVENT").count(), 6);
    assert!(s.contains("DTSTART;VALUE=DATE:20260901"));
}

#[test]
fn test_pdf_renders_with_polish_font() {
    let fonts = Fonts::load(FONT_DIR).expect("install fonts-dejavu-core");
    let b = export::rozklad_pdf(&sample(), &fonts).unwrap();
    assert!(b.starts_with(b"%PDF"));
    assert!(b.len() > 5_000);
    let raw = String::from_utf8_lossy(&b);
    assert!(raw.contains("AI-generated"), "keywords in PDF metadata");
}

#[test]
fn test_student_pack_has_no_answers_but_key_does() {
    let d = sample();
    let student = docx_text(&export::student_docx(&d).unwrap(), "word/document.xml");
    assert!(
        student.contains("Co to jest kampania?") && student.contains("Konieczne (dopuszczający)")
    );
    assert!(!student.contains("odp. Co to jest kampania?"));
    let key = docx_text(&export::key_docx(&d).unwrap(), "word/document.xml");
    assert!(
        key.contains("odp. Co to jest kampania?") && key.contains("odp. Pytanie diagnostyczne")
    );
}

#[test]
fn test_support_and_plan_documents() {
    let d = sample();
    let support = docx_text(&export::support_docx(&d).unwrap(), "word/document.xml");
    assert!(support.contains("Rozwiązanie łatwe") && support.contains("Plan nadrobienia"));
    let plan = docx_text(&export::plan_docx(&d).unwrap(), "word/document.xml");
    assert!(plan.contains("Zna pojęcie kampanii") && plan.contains("Wykraczające (celujący)"));
}
