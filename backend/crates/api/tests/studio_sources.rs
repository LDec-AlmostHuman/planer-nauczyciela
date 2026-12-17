//! Studio source library (text, link, file upload) and starting a design from a plan lesson.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_source_library_text_link_upload_and_use_in_design() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("z1").await;
    let text = json!({ "kind": "text", "title": "Notatka o Inwokacji", "content": "Litwo! Ojczyzno moja! ty jesteś jak zdrowie." });
    let (st, s1, _) = e
        .call("POST", "/api/studio/sources", Some(&teacher), Some(text))
        .await;
    assert_eq!(st, StatusCode::OK, "{s1}");
    assert_eq!(
        (s1["kind"].clone(), s1["chars"].clone()),
        (json!("text"), json!(44))
    );
    let link = json!({ "kind": "link", "title": "Wolne Lektury", "url": "https://wolnelektury.pl/katalog/lektura/pan-tadeusz.html" });
    let (_, s2, _) = e
        .call("POST", "/api/studio/sources", Some(&teacher), Some(link))
        .await;
    assert_eq!(s2["kind"], "link");
    let bad = json!({ "kind": "link", "title": "x", "url": "javascript:alert(1)" });
    let (_, err, _) = e
        .call("POST", "/api/studio/sources", Some(&teacher), Some(bad))
        .await;
    assert_eq!(err["error"], "invalid_source");

    let (st, s3) = e
        .upload(
            &teacher,
            "streszczenie.txt",
            "Księga I. Gospodarstwo.\n\nPowrót Tadeusza do Soplicowa.".as_bytes(),
            Some("Streszczenie"),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{s3}");
    assert_eq!(
        (
            s3["kind"].clone(),
            s3["title"].clone(),
            s3["file_name"].clone()
        ),
        (
            json!("file"),
            json!("Streszczenie"),
            json!("streszczenie.txt")
        )
    );
    let (_, err) = e.upload(&teacher, "wirus.exe", b"MZ", None).await;
    assert_eq!(err["error"], "source_unsupported");
    let big = vec![b'a'; 5 * 1024 * 1024 + 10];
    let (st, _) = e.upload(&teacher, "duzy.txt", &big, None).await;
    assert!(
        st == StatusCode::PAYLOAD_TOO_LARGE || st == StatusCode::BAD_REQUEST,
        "{st}"
    );

    let (_, list, _) = e
        .call("GET", "/api/studio/sources", Some(&teacher), None)
        .await;
    assert_eq!(list.as_array().unwrap().len(), 3);
    assert!(list[0].get("content").is_none());

    let ids = json!([s1["id"], s2["id"], s3["id"]]);
    let body = json!({ "class_id": class_id, "topic": "Inwokacja", "duration": 45, "start_mode": "own_idea",
        "knowledge_level": "new", "sources_mode": "only_mine", "source_ids": ids });
    let (st, v, _) = e
        .call(
            "POST",
            "/api/studio/designs",
            Some(&teacher),
            Some(body.clone()),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    e.drain().await;
    let (_, v, _) = e
        .call(
            "GET",
            &format!("/api/studio/designs/{}", v["id"].as_str().unwrap()),
            Some(&teacher),
            None,
        )
        .await;
    assert!(v["proposal"]["title"].is_string(), "{v}");

    let (other, _) = e.polish_class("z2").await;
    let (_, err, _) = e
        .call("POST", "/api/studio/designs", Some(&other), Some(body))
        .await;
    assert_eq!(err["error"], "not_found");
    let (st, _, _) = e
        .call(
            "DELETE",
            &format!("/api/studio/sources/{}", s1["id"].as_str().unwrap()),
            Some(&other),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = e
        .call(
            "DELETE",
            &format!("/api/studio/sources/{}", s1["id"].as_str().unwrap()),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn test_from_lesson_seeds_design_once() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("f1").await;
    let url = format!("/api/classes/{class_id}/programme");
    let (_, p, _) = e
        .call(
            "POST",
            &url,
            Some(&teacher),
            Some(json!({ "prompt": "Matura, romantyzm" })),
        )
        .await;
    e.drain().await;
    let pid = p["id"].as_str().unwrap();
    e.call(
        "POST",
        &format!("/api/programmes/{pid}/approve"),
        Some(&teacher),
        None,
    )
    .await;
    e.drain().await;
    let (_, lessons, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{pid}/lessons"),
            Some(&teacher),
            None,
        )
        .await;
    let lesson = &lessons[0];
    let lid = lesson["id"].as_str().unwrap();
    let (st, v, _) = e
        .call(
            "POST",
            &format!("/api/studio/from-lesson/{lid}"),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(
        (v["lesson_id"].as_str(), v["topic"].clone()),
        (Some(lid), lesson["topic"].clone())
    );
    assert!(v["notes"].as_str().unwrap().contains("Cele z planu"));
    let (_, again, _) = e
        .call(
            "POST",
            &format!("/api/studio/from-lesson/{lid}"),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(again["id"], v["id"]);
    let (other, _) = e.polish_class("f2").await;
    let (st, _, _) = e
        .call(
            "POST",
            &format!("/api/studio/from-lesson/{lid}"),
            Some(&other),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
