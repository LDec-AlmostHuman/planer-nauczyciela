//! Fixtures: the pilot teacher's real rozkład (ZKR, class II HR, 90 lessons) as the pdf.js text layer of his
//! scan and as Tesseract OCR (Polish, page mode 4) of the same scan at 300 dpi.

use super::{checkpoint, parse};

const TEXT_LAYER: &str = include_str!("../../../../../data/import-fixtures/zkr-textlayer.txt");
const OCR: &str = include_str!("../../../../../data/import-fixtures/zkr-ocr.txt");
/// The same scan read by tesseract.js in Chromium (pdf.js render) - noisier number tokens.
const BROWSER: &str = include_str!("../../../../../data/import-fixtures/zkr-ocr-browser.txt");

#[test]
fn test_ocr_of_the_scan_gives_all_90_lessons_in_order() {
    let r = parse(OCR);
    assert_eq!(
        r.topics.len(),
        90,
        "{:#?}",
        r.topics.iter().map(|t| &t.topic).collect::<Vec<_>>()
    );
    let t = |n: usize| r.topics[n - 1].topic.as_str();
    assert_eq!(
        t(1),
        "Zapoznanie się z podstawą programową nauczania i przedmiotowym systemem oceniania"
    );
    assert_eq!(t(3), "Źródła pochodzenia danych");
    assert_eq!(t(23), "Metody i techniki badawcze");
    assert_eq!(t(57), "Plan kampanii reklamowej");
    assert_eq!(t(73), "Badania internetu");
    assert_eq!(t(90), "Podsumowanie całorocznej pracy");
    assert_eq!(r.topics[12].checkpoint, Some("test"));
    assert_eq!(r.topics[66].checkpoint, Some("review_test"));
    assert!(r.numbering < 1.0, "OCR numbers are noisy");
}

#[test]
fn test_browser_ocr_gives_all_90_lessons() {
    let r = parse(BROWSER);
    let topics: Vec<&str> = r.topics.iter().map(|t| t.topic.as_str()).collect();
    assert_eq!(topics.len(), 90, "{topics:#?}");
    assert_eq!(
        topics[0],
        "Zapoznanie się z podstawą programową nauczania i przedmiotowym systemem oceniania"
    );
    assert_eq!(topics[1], "Czym są dane?");
    assert_eq!(topics[89], "Podsumowanie całorocznej pracy");
}

#[test]
fn test_scanner_text_layer_also_gives_90_lessons() {
    let r = parse(TEXT_LAYER);
    assert_eq!(
        r.topics.len(),
        90,
        "{:#?}",
        r.topics.iter().map(|t| &t.topic).collect::<Vec<_>>()
    );
    assert_eq!(r.topics[12].topic, "zaliczenie");
    assert_eq!(r.topics[18].topic, "Zaliczenie", "Za|iczenie cleaned");
}

#[test]
fn test_clean_word_list_numbering_is_exact() {
    let r = parse(
        "Rozkład materiału\nNr lekcji Temat lekcji\n1. Czym są dane?\n2. Dane pierwotne\n3. Zaliczenie\n",
    );
    assert_eq!(r.topics.len(), 3);
    assert!((r.numbering - 1.0).abs() < f32::EPSILON);
    assert_eq!(r.topics[2].checkpoint, Some("test"));
}

#[test]
fn test_word_table_cells_on_separate_lines() {
    let r = parse("Nr lekcji\nTemat lekcji\n1.\nCzym są dane?\n2.\nZaliczenie\n");
    let topics: Vec<&str> = r.topics.iter().map(|t| t.topic.as_str()).collect();
    assert_eq!(topics, ["Czym są dane?", "Zaliczenie"]);
    assert!((r.numbering - 1.0).abs() < f32::EPSILON);
}

#[test]
fn test_checkpoint_kinds() {
    assert_eq!(checkpoint("Cwiczenia"), Some("practice"));
    assert_eq!(checkpoint("Utrwalenie wiadomości"), Some("revision"));
    assert_eq!(checkpoint("Powtórzenie wiadomości"), Some("revision"));
    assert_eq!(checkpoint("Podsumowanie wiadomości"), Some("summary"));
    assert_eq!(checkpoint("Omówienie zaliczenia"), Some("review_test"));
    assert_eq!(checkpoint("Badania radia"), None);
    assert_eq!(
        checkpoint("Test chińskiego portretu"),
        None,
        "a research method, not an exam"
    );
}

#[test]
fn test_hours_in_a_word_table_and_after_the_topic() {
    // Phase 22 (C3): "Nr | Temat lekcji | Godziny" - the hours cell as a number or "2 godz.".
    let r = parse(
        "Nr\nTemat lekcji\nGodziny\n1.\nCzym są dane?\n2\n2.\nDane pierwotne\n1\n3.\nProjekt\n3 godz.\n\
         4. Badania radia (2 godz.)\n5. Sprawdzian - 2 h\n6. Lekcja 2\n",
    );
    let got: Vec<(&str, u32)> = r
        .topics
        .iter()
        .map(|t| (t.topic.as_str(), t.hours))
        .collect();
    assert_eq!(
        got,
        [
            ("Czym są dane?", 2),
            ("Dane pierwotne", 1),
            ("Projekt", 3),
            ("Badania radia", 2),
            ("Sprawdzian", 2),
            ("Lekcja 2", 1)
        ]
    );
    assert_eq!(r.topics[4].checkpoint, Some("test"));
}

#[test]
fn test_pilot_rozklad_has_one_hour_per_topic() {
    for text in [TEXT_LAYER, OCR, BROWSER] {
        assert!(parse(text).topics.iter().all(|t| t.hours == 1));
    }
}
