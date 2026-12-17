//! Phase 21 (the pilot teacher's nine materials): the test (sprawdzian), the exit ticket, the spreadsheet,
//! the pupils' note and the answer key - made, checked and downloaded like the others; the
//! answer key built from the worksheet, quiz and test, the spreadsheet as two XLSX files.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;
use std::io::Read;

fn part(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

#[tokio::test]
async fn test_new_kinds_are_made_checked_and_downloaded() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("k1").await;
    let pack = ["test", "exit_ticket", "spreadsheet", "answer_key", "note"];
    let body = json!({ "class_id": class_id, "topic": "Procenty w praktyce", "duration": 45,
        "start_mode": "own_idea", "knowledge_level": "new", "sources_mode": "suggest",
        "settings": { "pack_scope": pack } });
    let (st, v, _) = e
        .call("POST", "/api/studio/designs", Some(&t), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    let (_, v, _) = e
        .call("POST", &format!("{url}/approve"), Some(&t), None)
        .await;
    // In the pilot teacher's order of the materials, whatever order they were chosen in.
    let ordered = json!(["answer_key", "note", "test", "spreadsheet", "exit_ticket"]);
    assert_eq!(v["proposal"]["pack_scope"], ordered);
    // Four jobs: the answer key is not made by the assistant.
    let jobs = v["jobs"].as_array().unwrap();
    assert_eq!(jobs.iter().filter(|j| j["stage"] == "material").count(), 4);
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "materials_ready", "{v}");
    for m in v["materials"].as_array().unwrap() {
        assert!(m["doc_error"].is_null(), "{m}");
    }
    let codes: Vec<&str> = v["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["code"].as_str())
        .collect();
    assert!(!codes.contains(&"material_missing"), "{codes:?}");
    assert!(!codes.contains(&"requirement_unchecked"), "{codes:?}");

    for name in [
        "sprawdzian.docx",
        "sprawdzian-klucz.docx",
        "bilet-wyjscia.docx",
        "notatka.docx",
        "klucz-odpowiedzi.docx",
    ] {
        let (st, ct, b) = e.bytes(&t, &format!("{url}/export/{name}")).await;
        assert_eq!(st, StatusCode::OK, "{name}");
        assert!(ct.contains("wordprocessingml"), "{name}: {ct}");
        let xml = part(&b, "word/document.xml");
        if name == "sprawdzian-klucz.docx" || name == "klucz-odpowiedzi.docx" {
            assert!(xml.contains("dopuszczający"), "{name}: the grading scale");
        }
    }
    let (st, ct, pupils) = e
        .bytes(&t, &format!("{url}/export/arkusz-kalkulacyjny.xlsx"))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert!(ct.contains("spreadsheetml"), "{ct}");
    let (st, _, key) = e
        .bytes(&t, &format!("{url}/export/arkusz-kalkulacyjny-klucz.xlsx"))
        .await;
    assert_eq!(st, StatusCode::OK);
    // The pupils fill in the formulas; the teacher's copy has them.
    assert!(!part(&pupils, "xl/worksheets/sheet2.xml").contains("<f>"));
    assert!(part(&key, "xl/worksheets/sheet2.xml").contains("<f>A2*B2</f>"));
    for bad in [
        "bilet-wyjscia-klucz.docx",
        "arkusz-kalkulacyjny.docx",
        "notatka.xlsx",
    ] {
        let (st, _, _) = e.bytes(&t, &format!("{url}/export/{bad}")).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{bad}");
    }

    // A Polish function name or separator is caught before anything is downloaded.
    let mut sheet = e.material(&t, &url, "spreadsheet").await["content"].clone();
    sheet["sheets"][0]["rows"][1][2] = json!("=SUMA(A2;B2)");
    let (st, v, _) = e
        .call(
            "PUT",
            &format!("{url}/materials/spreadsheet"),
            Some(&t),
            Some(json!({ "content": sheet })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let v = e.get_json(&t, &url).await;
    let codes: Vec<&str> = v["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["code"].as_str())
        .collect();
    assert!(codes.contains(&"formula_function"), "{codes:?}");
    assert!(codes.contains(&"formula_separator"), "{codes:?}");
}

#[tokio::test]
async fn test_the_wzor_is_kept_and_remembered_per_teacher() {
    // Phase 21 (the pilot teacher: "wybierz wzór"; "Jak ma wyglądać karta pracy?").
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("k2").await;
    let body = |styles: serde_json::Value| {
        json!({ "class_id": class_id, "topic": "Procenty", "duration": 45, "start_mode": "own_idea",
            "knowledge_level": "new", "sources_mode": "suggest",
            "settings": { "pack_scope": ["worksheet", "quiz"], "styles": styles } })
    };
    let styles = json!({
        "worksheet": { "preset": "levels", "note": "Zadania o budżecie klasy." },
        "quiz": { "preset": "standard", "note": "" }
    });
    let (st, v, _) = e
        .call("POST", "/api/studio/designs", Some(&t), Some(body(styles)))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    // The lesson keeps its wzór; the usual layout with no words is not kept.
    assert_eq!(v["settings"]["styles"]["worksheet"]["preset"], "levels");
    assert!(v["settings"]["styles"].get("quiz").is_none(), "{v}");
    let me = e.get_json(&t, "/api/auth/me").await;
    assert_eq!(
        me["user"]["material_styles"],
        json!({ "worksheet": { "preset": "levels", "note": "Zadania o budżecie klasy." } })
    );
    // Back to the usual worksheet next time: the saved wzór goes.
    let (st, _, _) = e
        .call(
            "POST",
            "/api/studio/designs",
            Some(&t),
            Some(body(json!({}))),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let me = e.get_json(&t, "/api/auth/me").await;
    assert_eq!(me["user"]["material_styles"], json!({}));
    for bad in [
        json!({ "worksheet": { "preset": "visual" } }),
        json!({ "answer_key": { "note": "x" } }),
        json!({ "quiz": { "note": "a".repeat(601) } }),
    ] {
        let (st, v, _) = e
            .call(
                "POST",
                "/api/studio/designs",
                Some(&t),
                Some(body(bad.clone())),
            )
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad}: {v}");
    }
}
