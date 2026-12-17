//! Phase 25 B3 (2026-12-12): the podstawa's reading lists - loaded in place into a document loaded
//! before them (the official text did not change, so no class is told of an update), served with
//! the document, kept by a lesson by their codes and printed in the rozkład by their text.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};
use std::io::Read;

fn file(readings: Value) -> String {
    json!({ "subject": "polski", "school_type": "lo", "version": "2024-09",
        "title": "Podstawa (test) - polski", "source_url": "https://example.org/polski",
        "published": "2024-07-01",
        "requirements": [
            { "code": "I.1.1", "text": "rozumie podstawowe pojęcia;" },
            { "code": "ZR I.1.1", "text": "rozumie pojęcia rozszerzone;" }
        ],
        "readings": readings })
    .to_string()
}

fn lists() -> Value {
    json!([
        { "code": "L1", "list": "Lektura obowiązkowa", "title": "1. Utwory literackie poznawane w całości",
          "obligatory": true, "items": [
            { "code": "L1.1", "text": "Jan Parandowski, Mitologia, część I: Grecja;" },
            { "code": "L1.2", "text": "Bolesław Prus, Lalka;", "catalog": "lalka" }
        ] },
        { "code": "ZR L1", "list": "Lektura obowiązkowa", "title": "1. Utwory literackie poznawane w całości",
          "obligatory": true, "note": "Utwory określone dla zakresu podstawowego, a ponadto:", "items": [
            { "code": "ZR L1.1", "text": "Juliusz Słowacki, Kordian;", "catalog": "kordian" }
        ] }
    ])
}

fn docx_text(bytes: &[u8]) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = String::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        if f.name().starts_with("word/") && f.name().ends_with(".xml") {
            f.read_to_string(&mut out).unwrap();
        }
    }
    out
}

#[tokio::test]
async fn test_reading_lists_load_in_place_and_a_lesson_keeps_one_of_its_class() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("lek1").await;
    // Loaded first without lists, then with them: in place, nobody told of an update.
    assert_eq!(
        api::podstawa::import(&e.owner, &file(json!([])))
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        api::podstawa::import(&e.owner, &file(lists()))
            .await
            .unwrap(),
        0
    );
    assert_eq!(e.get_json(&t, "/api/curriculum/updates").await, json!([]));
    let doc = e.get_json(&t, "/api/curriculum/polski/lo").await;
    assert_eq!(doc["readings"], lists());
    // Loading it again changes nothing; a link to no catalogue reading and a broken list are refused.
    assert_eq!(
        api::podstawa::import(&e.owner, &file(lists()))
            .await
            .unwrap(),
        0
    );
    let mut odd = lists();
    odd[0]["items"][0]["catalog"] = json!("mitologia");
    assert!(api::podstawa::import(&e.owner, &file(odd)).await.is_err());
    let mut broken = lists();
    broken[0]["items"][1]["code"] = json!("L2.1");
    assert!(
        api::podstawa::import(&e.owner, &file(broken))
            .await
            .is_err()
    );

    // A lesson keeps a catalogue reading or an item of its class's lists - the class is in
    // zakres podstawowy, so not the zakres rozszerzony's.
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let ls = e.plan(&t, &pid).await["lessons"]
        .as_array()
        .unwrap()
        .clone();
    let first = ls[0]["id"].as_str().unwrap();
    let url = format!("/api/lessons/{first}");
    let edit = |reading: &str| json!({ "topic": "Mity greckie", "objectives": ls[0]["objectives"], "activities": ls[0]["activities"], "reading": reading });
    for (code, ok) in [
        ("L1.1", true),
        ("lalka", true),
        ("pan_tadeusz", true),
        ("ZR L1.1", false),
        ("L9.9", false),
    ] {
        let (st, v, _) = e.call("PUT", &url, Some(&t), Some(edit(code))).await;
        assert_eq!(st == StatusCode::OK, ok, "{code}: {v}");
    }
    let (st, v, _) = e.call("PUT", &url, Some(&t), Some(edit("L1.1"))).await;
    assert_eq!((st, &v["reading"]), (StatusCode::OK, &json!("L1.1")));
    // The rozkład names it by the act's text.
    let (st, _, bytes) = e
        .bytes(&t, &format!("/api/programmes/{pid}/export/rozklad.docx"))
        .await;
    assert_eq!(st, StatusCode::OK);
    let text = docx_text(&bytes);
    assert!(
        text.contains("Mity greckie (lektura: Jan Parandowski, Mitologia, część I: Grecja)"),
        "the rozkład's topic"
    );
}
