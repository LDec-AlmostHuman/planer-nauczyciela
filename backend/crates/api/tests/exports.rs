//! Exports and unit regeneration through the API (mock generation).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{d, env};
use domain::Role;
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

async fn ready(e: &common::Env) -> (String, String) {
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let t = e
        .login(
            "anna@t1.pl",
            &e.user(school, "anna@t1.pl", Role::Teacher).await,
        )
        .await;
    let req = json!({ "school_year": "2026/2027", "voivodeship": "slaskie", "cohort": "sep", "graduating": false });
    let (_, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(&t), Some(req))
        .await;
    let body = json!({
        "name": "2TR", "subject": "marketing_reklama", "school_type": "technikum", "study_form": "dzienna",
        "grade": 2, "qualification": "pgf07", "voivodeship": "slaskie", "school_year": "2026/2027",
        "cohort": "sep", "graduating": false,
        "calendar": { "start": def["start"], "end": "2026-10-30", "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [0, 2, 0, 0, 1, 0, 0] } }
    });
    let (_, class, _) = e.call("POST", "/api/classes", Some(&t), Some(body)).await;
    let url = format!("/api/classes/{}/programme", class["id"].as_str().unwrap());
    let (_, p, _) = e
        .call(
            "POST",
            &url,
            Some(&t),
            Some(json!({ "prompt": "Podstawy reklamy" })),
        )
        .await;
    let id = p["id"].as_str().unwrap().to_string();
    let (_, err, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/export/rozklad.docx"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(err["error"], "lessons_missing");
    while api::generation::worker::process_one(&e.state)
        .await
        .unwrap()
    {}
    e.call(
        "POST",
        &format!("/api/programmes/{id}/approve"),
        Some(&t),
        None,
    )
    .await;
    while api::generation::worker::process_one(&e.state)
        .await
        .unwrap()
    {}
    (t, id)
}

async fn raw(e: &common::Env, cookie: &str, uri: &str) -> (StatusCode, String, Vec<u8>) {
    let req = Request::builder()
        .uri(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let res = e.router.clone().oneshot(req).await.unwrap();
    let st = res.status();
    let ct = res
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    (
        st,
        ct,
        res.into_body().collect().await.unwrap().to_bytes().to_vec(),
    )
}

#[tokio::test]
async fn test_all_export_formats_download() {
    let e = env(d(2026, 10, 1)).await;
    let (t, id) = ready(&e).await;
    let (st, ct, b) = raw(&e, &t, &format!("/api/programmes/{id}/export/rozklad.docx")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(ct.contains("wordprocessingml") && b.starts_with(b"PK"));
    let (st, _, b) = raw(
        &e,
        &t,
        &format!("/api/programmes/{id}/export/konspekty.docx"),
    )
    .await;
    assert!(st == StatusCode::OK && b.starts_with(b"PK"));
    let (st, ct, b) = raw(&e, &t, &format!("/api/programmes/{id}/export/rozklad.pdf")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(ct == "application/pdf" && b.starts_with(b"%PDF"));
    // Phase 17: the detailed rozkład next to the teacher's simple one.
    for (name, magic) in [
        ("rozklad-szczegolowy.docx", b"PK".as_slice()),
        ("rozklad-szczegolowy.pdf", b"%PDF"),
    ] {
        let (st, _, b) = raw(&e, &t, &format!("/api/programmes/{id}/export/{name}")).await;
        assert!(st == StatusCode::OK && b.starts_with(magic), "{name}");
    }
    let (_, _, b) = raw(&e, &t, &format!("/api/programmes/{id}/export/lekcje.ics")).await;
    assert!(String::from_utf8(b).unwrap().contains("BEGIN:VEVENT"));
    let (st, _, _) = raw(&e, &t, &format!("/api/programmes/{id}/export/other.txt")).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    *e.today.lock().unwrap() = d(2027, 6, 26);
    let (st, _, _) = raw(&e, &t, &format!("/api/programmes/{id}/export/rozklad.pdf")).await;
    assert_eq!(st, StatusCode::LOCKED);
}

#[tokio::test]
async fn test_unit_regeneration_keeps_teacher_edits() {
    let e = env(d(2026, 10, 1)).await;
    let (t, id) = ready(&e).await;
    let (_, lessons, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/lessons"),
            Some(&t),
            None,
        )
        .await;
    let first = lessons[0]["id"].as_str().unwrap().to_string();
    let upd =
        json!({ "topic": "Moja lekcja", "objectives": [], "activities": "", "homework": null });
    e.call("PUT", &format!("/api/lessons/{first}"), Some(&t), Some(upd))
        .await;
    let (st, p, _) = e
        .call(
            "POST",
            &format!("/api/programmes/{id}/units/1/regenerate"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{p}");
    while api::generation::worker::process_one(&e.state)
        .await
        .unwrap()
    {}
    let (_, after, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/lessons"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(after[0]["topic"], "Moja lekcja");
    assert_eq!(after[0]["edited"], true);
    assert_eq!(
        after.as_array().unwrap().len(),
        lessons.as_array().unwrap().len()
    );
    let (_, p, _) = e
        .call(
            "GET",
            &format!("/api/classes/{}/programme", p["class_id"].as_str().unwrap()),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(p["status"], "lessons_ready");
}
