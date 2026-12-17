//! Phase 17: the teacher's own rozkład (the pilot teacher's real ZKR list, 90 lessons, OCR of his scan)
//! becomes the plan; the AI fills the lessons and keeps his topics.

mod common;

use axum::http::StatusCode;
use common::plan::lessons;
use common::{d, env};
use serde_json::{Value, json};
use std::io::Write;

const OCR: &str = include_str!("../../../../data/import-fixtures/zkr-ocr.txt");

#[tokio::test]
async fn test_import_of_pilot_rozklad_then_ai_fill_keeps_topics() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("r17a").await;
    let parsed = e
        .post_json(&t, "/api/rozklad/parse", Some(json!({ "text": OCR })))
        .await;
    let topics: Vec<Value> = parsed["topics"].as_array().unwrap().clone();
    assert_eq!(topics.len(), 90, "{parsed}");
    let names: Vec<Value> = topics.iter().map(|x| x["topic"].clone()).collect();
    let url = format!("/api/classes/{class_id}/programme/import");
    let body = json!({ "topics": names, "source": "ZKR 2HR.pdf" });
    let p = e.post_json(&t, &url, Some(body.clone())).await;
    assert_eq!(p["status"], "lessons_ready", "{p}");
    assert_eq!(p["outline"]["units"].as_array().unwrap().len(), 10);
    let pid = p["id"].as_str().unwrap().to_string();
    let before = lessons(&e.plan(&t, &pid).await);
    assert_eq!(before.len(), 90);
    assert_eq!(before[2]["topic"], "Źródła pochodzenia danych");
    assert_eq!(before[0]["ai_generated"], false);
    // A second import must not silently replace the plan.
    let (st, v, _) = e.call("POST", &url, Some(&t), Some(body)).await;
    assert_eq!(
        (st, v["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("programme_exists"))
    );
    // AI fill: goals and course for every lesson, the teacher's topics unchanged.
    e.post_json(&t, &format!("/api/programmes/{pid}/fill"), None)
        .await;
    e.drain().await;
    let after = lessons(&e.plan(&t, &pid).await);
    assert_eq!(after.len(), 90);
    for (b, a) in before.iter().zip(&after) {
        assert_eq!(b["topic"], a["topic"]);
    }
    assert!(
        after
            .iter()
            .all(|l| l["objectives"].as_array().is_some_and(|o| !o.is_empty()))
    );
}

#[tokio::test]
async fn test_word_file_text_and_limits() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("r17b").await;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file(
        "word/document.xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    let rows = ["1.", "Czym są dane?", "2.", "Zaliczenie"];
    let body: String = rows
        .iter()
        .map(|r| format!("<w:p><w:r><w:t>{r}</w:t></w:r></w:p>"))
        .collect();
    zip.write_all(format!("<w:document><w:body>{body}</w:body></w:document>").as_bytes())
        .unwrap();
    let docx = zip.finish().unwrap().into_inner();
    let files = format!("/api/classes/{class_id}/files");
    let (st, list) = e.upload_to(&t, &files, "rozkład.docx", &docx, None).await;
    assert_eq!(st, StatusCode::OK, "{list}");
    let fid = list[0]["id"].as_str().unwrap();
    let text = e.get_json(&t, &format!("{files}/{fid}/text")).await;
    let parsed = e
        .post_json(
            &t,
            "/api/rozklad/parse",
            Some(json!({ "text": text["text"] })),
        )
        .await;
    assert_eq!(parsed["topics"][1]["topic"], "Zaliczenie", "{parsed}");
    assert_eq!(parsed["topics"][1]["checkpoint"], "test");
    let too_long = json!({ "topics": vec!["Temat"; 300] });
    let (st, v, _) = e
        .call(
            "POST",
            &format!("/api/classes/{class_id}/programme/import"),
            Some(&t),
            Some(too_long),
        )
        .await;
    assert_eq!(
        (st, v["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("rozklad_too_long"))
    );
}

#[tokio::test]
async fn test_excel_csv_and_markdown_rozklad() {
    // User 2026-11-10: text formats read best, Excel is a must. The .xlsx was made by LibreOffice
    // Calc from the pilot teacher's 90 topics (columns Lp., Dział, Temat lekcji, Liczba godzin).
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("r17c").await;
    let files = format!("/api/classes/{class_id}/files");
    let md = "# Rozkład materiału\n\n1. Czym są dane?\n2. Dane pierwotne\n3. Zaliczenie\n";
    let cases: [(&str, &[u8], usize); 3] = [
        (
            "zkr.xlsx",
            include_bytes!("../../../../data/import-fixtures/zkr.xlsx"),
            90,
        ),
        (
            "zkr.csv",
            include_bytes!("../../../../data/import-fixtures/zkr.csv"),
            90,
        ),
        ("rozkład.md", md.as_bytes(), 3),
    ];
    for (name, bytes, want) in cases {
        let (st, list) = e.upload_to(&t, &files, name, bytes, None).await;
        assert_eq!(st, StatusCode::OK, "{name}: {list}");
        let fid = list.as_array().unwrap().last().unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let text = e.get_json(&t, &format!("{files}/{fid}/text")).await;
        let parsed = e
            .post_json(
                &t,
                "/api/rozklad/parse",
                Some(json!({ "text": text["text"] })),
            )
            .await;
        let topics = parsed["topics"].as_array().unwrap();
        assert_eq!(topics.len(), want, "{name}: {parsed}");
        assert_eq!(parsed["numbering"], 1.0, "{name}: clean numbering");
        if want == 90 {
            assert_eq!(
                topics[0]["topic"],
                "Zapoznanie się z podstawą programową nauczania i przedmiotowym systemem oceniania"
            );
            assert_eq!(topics[12]["checkpoint"], "test");
            assert_eq!(topics[89]["topic"], "Podsumowanie całorocznej pracy");
        }
    }
}

#[tokio::test]
async fn test_a_table_pasted_from_excel() {
    // Phase 22 (C4, the pilot teacher's prototype: "wklej tabelę" - "Temat lekcji · Godziny" from Excel).
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("r22p").await;
    let parsed = e
        .post_json(
            &t,
            "/api/rozklad/parse",
            Some(json!({ "text": "Temat lekcji\tGodziny\nCzym są dane, informacje?\t2\nAnkieta\t1\nSprawdzian\t1 godz.\n" })),
        )
        .await;
    let got: Vec<(String, u64)> = parsed["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["topic"].as_str().unwrap().to_string(),
                x["hours"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("Czym są dane, informacje?".to_string(), 2),
            ("Ankieta".to_string(), 1),
            ("Sprawdzian".to_string(), 1)
        ],
        "{parsed}"
    );
    // The check list's lines, as the teacher approves them; a pasted table has no file name.
    let body = json!({ "topics": ["Czym są dane, informacje? (2 godz.)", "Ankieta", "Sprawdzian"], "source": "" });
    let p = e
        .post_json(
            &t,
            &format!("/api/classes/{class_id}/programme/import"),
            Some(body),
        )
        .await;
    assert_eq!(
        p["prompt"], "Rozkład materiału nauczyciela wklejony jako tabela.",
        "{p}"
    );
    assert_eq!(
        lessons(&e.plan(&t, p["id"].as_str().unwrap()).await).len(),
        4
    );
}
