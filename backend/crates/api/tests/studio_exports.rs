//! Studio downloads: DOCX per material with answer keys, PPTX with notes, 16:9 PDF.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use std::io::Read;

fn zip_text(bytes: &[u8], part: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(part).unwrap().read_to_string(&mut s).unwrap();
    s
}

#[tokio::test]
async fn test_studio_exports_docx_keys_pptx_pdf() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("x1").await;
    let url = e.ready_design(&teacher, &class_id).await;
    let (_, v, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(v["status"], "materials_ready", "{v}");

    for name in [
        "scenariusz.docx",
        "prezentacja.docx",
        "karta-pracy.docx",
        "karta-pracy-klucz.docx",
        // Phase 21: the pilot teacher's default pack - the pupils' note and the answer key (built from
        // the worksheet and the quiz) instead of the vademecum.
        "notatka.docx",
        "klucz-odpowiedzi.docx",
        "kartkowka.docx",
        "kartkowka-klucz.docx",
        // Phase 22: the pilot teacher's "Pakiet lekcji" - the examples, the exit ticket with the review
        // and the adapted version.
        "przyklady.docx",
        "bilet-wyjscia.docx",
        "wersja-dostosowana.docx",
    ] {
        let (st, ct, body) = e.bytes(&teacher, &format!("{url}/export/{name}")).await;
        assert_eq!(st, StatusCode::OK, "{name}");
        assert!(ct.contains("wordprocessingml"), "{name}: {ct}");
        let xml = zip_text(&body, "word/document.xml");
        assert!(
            zip_text(&body, "word/footer1.xml").contains("sztucznej inteligencji"),
            "{name}"
        );
        assert!(xml.contains("Klasa 4A"), "{name}");
        if name.contains("-klucz") {
            assert!(xml.contains("Odpowiedź:"), "{name}");
        }
        if name == "klucz-odpowiedzi.docx" {
            assert!(
                xml.contains("Karta pracy") && xml.contains("grupa A"),
                "{name}"
            );
            // Phase 22: points with the total, the case study, the adapted version's tasks and
            // the check question with its correct option.
            // (Polish typography: a no-break space between the number and "pkt".)
            // Phase 22 E3: the mock's correct answer is placed by `fit` (third of three).
            for want in [
                "pkt)",
                "Razem",
                "Studium przypadku",
                "Wersja dostosowana",
                "pytanie sprawdzające",
                "c) Drugie",
            ] {
                assert!(xml.contains(want), "{name}: {want}");
            }
        }
        if name == "karta-pracy.docx" {
            assert!(
                xml.contains("Część A") && xml.contains("Część C") && xml.contains("pkt)"),
                "{name}"
            );
        }
        if name == "bilet-wyjscia.docx" {
            assert!(
                xml.contains("Powtórka") && xml.contains("Lista kontrolna"),
                "{name}"
            );
            assert!(
                !xml.contains("Informacja zwrotna"),
                "the feedback is in the key"
            );
        }
        if name == "przyklady.docx" {
            assert!(
                xml.contains("Studium przypadku") && xml.contains("Miesiąc"),
                "{name}"
            );
            assert!(
                !xml.contains("Wartość wzrosła"),
                "the answers are in the key"
            );
        }
        // Phase 17: the scenario in the standard Polish layout.
        if name == "scenariusz.docx" {
            for want in [
                "Metody pracy",
                "Formy pracy",
                "Środki dydaktyczne",
                "Faza realizacyjna",
            ] {
                assert!(xml.contains(want), "scenario: {want}");
            }
        }
    }
    for bad in [
        "scenariusz-klucz.docx",
        "vademecum.pptx",
        "kartkowka.pdf",
        "nic.docx",
        "scenariusz.exe",
    ] {
        let (st, _, _) = e.bytes(&teacher, &format!("{url}/export/{bad}")).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{bad}");
    }

    if let Ok(dir) = std::env::var("STUDIO_EXPORT_DIR") {
        for name in [
            "scenariusz.docx",
            "karta-pracy.docx",
            "kartkowka-klucz.docx",
            "prezentacja.pptx",
            "prezentacja.pdf",
        ] {
            let (_, _, body) = e.bytes(&teacher, &format!("{url}/export/{name}")).await;
            std::fs::write(format!("{dir}/{name}"), body).unwrap();
        }
    }
    let (st, ct, _) = e
        .bytes(&teacher, &format!("{url}/export/worksheet-klucz.docx"))
        .await;
    assert_eq!(st, StatusCode::OK, "API kind names are accepted too: {ct}");
    let (st, ct, pptx) = e
        .bytes(&teacher, &format!("{url}/export/prezentacja.pptx"))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert!(ct.contains("presentationml"));
    let slide = zip_text(&pptx, "ppt/slides/slide1.xml");
    assert!(slide.contains("sztucznej inteligencji") && slide.contains("licencja"));
    assert!(zip_text(&pptx, "ppt/presentation.xml").contains("sldId"));
    assert!(zip_text(&pptx, "docProps/custom.xml").contains("ai_generated"));
    zip_text(&pptx, "ppt/notesSlides/notesSlide1.xml");

    if e.state.fonts.is_some() {
        let (st, ct, pdf) = e
            .bytes(&teacher, &format!("{url}/export/prezentacja.pdf"))
            .await;
        assert_eq!((st, ct.as_str()), (StatusCode::OK, "application/pdf"));
        assert!(pdf.starts_with(b"%PDF"));
    }
    let (other, _) = e.polish_class("x2").await;
    let (st, _, _) = e
        .bytes(&other, &format!("{url}/export/scenariusz.docx"))
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
