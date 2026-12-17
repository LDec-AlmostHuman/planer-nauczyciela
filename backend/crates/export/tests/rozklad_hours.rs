//! Phase 16 (the pilot teacher): without plan tracking the rozkład is topics and hours, not days - no dates
//! or weeks, with the podstawa requirements and the culture references instead.

mod common;

use common::{FONT_DIR, docx_text, sample};
use export::Fonts;

#[test]
fn test_rozklad_without_plan_tracking_lists_topics_and_hours() {
    let mut d = sample();
    d.plan_tracking = false;
    let doc = docx_text(&export::rozklad_docx(&d).unwrap(), "word/document.xml");
    for want in [
        "Godz.",
        "Wymagania podstawy programowej",
        "Nawiązania do kultury",
        "Batman",
        "liczba godzin: 6",
    ] {
        assert!(doc.contains(want), "missing {want}");
    }
    assert!(
        !doc.contains(">Data<") && !doc.contains("01.09.2026"),
        "no dates without plan tracking"
    );
    let konspekty = docx_text(&export::konspekty_docx(&d).unwrap(), "word/document.xml");
    assert!(konspekty.contains("Nawiązania do kultury") && !konspekty.contains("Data: "));
}

#[test]
fn test_rozklad_pdf_renders_both_layouts() {
    let fonts = Fonts::load(FONT_DIR).expect("install fonts-dejavu-core");
    for tracking in [true, false] {
        let mut d = sample();
        d.plan_tracking = tracking;
        let pdf = export::rozklad_pdf(&d, &fonts).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }
}

#[test]
fn test_simple_rozklad_in_the_teachers_layout() {
    let mut d = sample();
    d.lessons[2].topic = "Zaliczenie".into();
    let doc = docx_text(
        &export::rozklad_simple_docx(&d).unwrap(),
        "word/document.xml",
    );
    for want in [
        "Rozkład materiału: marketing i\u{a0}reklama\u{a0}- PGF.08\u{a0}Zarządzanie kampanią reklamową",
        "6\u{a0}godzin / 3\u{a0}godz.\u{a0}tygodniowo",
        "Nr\u{a0}lekcji",
        "Temat lekcji",
        "może być modyfikowany",
    ] {
        assert!(doc.contains(want), "missing {want:?}");
    }
    assert!(
        doc.contains("<w:b />") || doc.contains("<w:b/>"),
        "checkpoint rows in bold"
    );
    let fonts = Fonts::load(FONT_DIR).expect("install fonts-dejavu-core");
    assert!(
        export::rozklad_simple_pdf(&d, &fonts)
            .unwrap()
            .starts_with(b"%PDF")
    );
}

#[test]
fn test_a_topic_of_two_hours_is_one_row() {
    // Phase 22 (C3): lessons 2-3 are one topic of two hours.
    let mut d = sample();
    d.lessons[2].cont = true;
    d.lessons[2].topic = d.lessons[1].topic.clone();
    d.lessons[2].objectives = vec!["Uczeń ćwiczy".into()];
    d.plan_tracking = false;
    // Polish typography puts no-break spaces in; the checks read plain spaces.
    let text = |b: Vec<u8>| docx_text(&b, "word/document.xml").replace('\u{a0}', " ");
    let doc = text(export::rozklad_docx(&d).unwrap());
    assert!(doc.contains(">2-3<"), "the topic's lesson numbers");
    assert!(doc.contains("Uczeń ćwiczy") && doc.contains("liczba godzin: 6"));
    assert_eq!(doc.matches("gęś 2").count(), 1, "one row for both hours");
    let simple = text(export::rozklad_simple_docx(&d).unwrap());
    assert!(simple.contains("2-3.") && simple.contains("gęś 2 (2 godz.)"));
    let fonts = Fonts::load(FONT_DIR).unwrap();
    for pdf in [
        export::rozklad_pdf(&d, &fonts).unwrap(),
        export::rozklad_simple_pdf(&d, &fonts).unwrap(),
    ] {
        assert!(pdf.starts_with(b"%PDF"));
    }
    // With dates each hour keeps its row; the second is marked as the topic continued.
    d.plan_tracking = true;
    let dated = text(export::rozklad_docx(&d).unwrap());
    assert!(dated.contains("gęś 2 (cd.)"));
    let k = text(export::konspekty_docx(&d).unwrap());
    assert!(k.contains("Lekcja 3: ") && k.contains("(cd.)"));
}

/// Phase 24 E: the class's school opens the rozkład's class line, and the shared class line.
#[test]
fn test_the_classs_school_opens_the_class_lines() {
    let mut d = sample();
    let text = |d: &export::ExportData| {
        let bytes = export::rozklad_simple_docx(d).unwrap();
        docx_text(&bytes, "word/document.xml").replace('\u{a0}', " ")
    };
    assert!(text(&d).contains(">Klasa 4TR, "), "no school, as before");
    assert!(d.class_line().starts_with("Klasa 4TR ("));
    d.class.school = Some("Zespół Szkół nr 1".into());
    assert!(text(&d).contains(">Zespół Szkół nr 1 | Klasa 4TR, "));
    assert!(
        d.class_line()
            .starts_with("Zespół Szkół nr 1 | Klasa 4TR (")
    );
}
