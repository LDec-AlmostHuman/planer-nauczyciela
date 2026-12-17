//! End-to-end generation with the mock provider through an in-process gateway.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use domain::Role;
use serde_json::{Value, json};

async fn drain(e: &common::Env) {
    while api::generation::worker::process_one(&e.state)
        .await
        .unwrap()
    {}
}

async fn setup(e: &common::Env) -> (String, String) {
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let teacher = e
        .login(
            "anna@t1.pl",
            &e.user(school, "anna@t1.pl", Role::Teacher).await,
        )
        .await;
    let req = json!({ "school_year": "2026/2027", "voivodeship": "mazowieckie", "cohort": "sep", "graduating": true });
    let (_, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(&teacher), Some(req))
        .await;
    let body = json!({
        "name": "4TR", "subject": "marketing_reklama", "school_type": "technikum", "study_form": "dzienna",
        "grade": 4, "qualification": "pgf08", "voivodeship": "mazowieckie", "school_year": "2026/2027",
        "cohort": "sep", "graduating": true,
        "calendar": { "start": def["start"], "end": def["end"], "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [1, 1, 0, 1, 1, 0, 0] } }
    });
    let (_, class, _) = e
        .call("POST", "/api/classes", Some(&teacher), Some(body))
        .await;
    (teacher, class["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn test_prompt_outline_approve_lessons_end_to_end() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = setup(&e).await;
    let url = format!("/api/classes/{class_id}/programme");
    let (_, none, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(none, Value::Null);

    let prompt = json!({ "prompt": "Przygotuj do egzaminu PGF.08. Kontakt: anna@t1.pl" });
    let (st, p, _) = e.call("POST", &url, Some(&teacher), Some(prompt)).await;
    assert_eq!(st, StatusCode::OK, "{p}");
    assert_eq!(p["jobs"][0]["status"], "queued");
    drain(&e).await;
    let (_, p, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(p["status"], "outline_ready", "{p}");
    let units = p["outline"]["units"].as_array().unwrap().clone();
    assert_eq!(
        units
            .iter()
            .map(|u| u["lessons"].as_u64().unwrap())
            .sum::<u64>(),
        121
    );
    let id = p["id"].as_str().unwrap().to_string();

    let mut edited = units.clone();
    edited[0]["lessons"] = json!(edited[0]["lessons"].as_u64().unwrap() + 1);
    let (_, err, _) = e
        .call(
            "PUT",
            &format!("/api/programmes/{id}/outline"),
            Some(&teacher),
            Some(json!({ "units": edited })),
        )
        .await;
    assert_eq!(err["error"], "outline_sum_mismatch");
    let mut edited = units.clone();
    edited[0]["title"] = json!("Wprowadzenie do reklamy");
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("/api/programmes/{id}/outline"),
            Some(&teacher),
            Some(json!({ "units": edited })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);

    let (st, p, _) = e
        .call(
            "POST",
            &format!("/api/programmes/{id}/approve"),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p["jobs"].as_array().unwrap().len(), units.len());
    drain(&e).await;
    let (_, p, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(p["status"], "lessons_ready");
    let (_, lessons, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/lessons"),
            Some(&teacher),
            None,
        )
        .await;
    let lessons = lessons.as_array().unwrap();
    assert_eq!(lessons.len(), 121);
    assert_eq!(lessons[0]["date"], "2026-09-01");
    assert!(
        lessons[0]["topic"]
            .as_str()
            .unwrap()
            .starts_with("Wprowadzenie do reklamy")
    );

    let lid = lessons[0]["id"].as_str().unwrap();
    let upd = json!({ "topic": "Czym jest reklama?", "objectives": ["Uczeń definiuje reklamę"], "activities": "Dyskusja", "homework": "" });
    let (st, l, _) = e
        .call(
            "PUT",
            &format!("/api/lessons/{lid}"),
            Some(&teacher),
            Some(upd),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        (l["edited"].clone(), l["homework"].clone()),
        (json!(true), Value::Null)
    );
}

#[tokio::test]
async fn test_expired_licence_fails_job_at_gateway_and_busy_guard() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = setup(&e).await;
    let url = format!("/api/classes/{class_id}/programme");
    e.call(
        "POST",
        &url,
        Some(&teacher),
        Some(json!({ "prompt": "Plan" })),
    )
    .await;
    let (_, err, _) = e
        .call(
            "POST",
            &url,
            Some(&teacher),
            Some(json!({ "prompt": "Plan 2" })),
        )
        .await;
    assert_eq!(err["error"], "programme_busy");
    *e.today.lock().unwrap() = d(2027, 7, 1);
    drain(&e).await;
    *e.today.lock().unwrap() = d(2026, 10, 2);
    let (_, p, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(p["jobs"][0]["status"], "failed");
    assert_eq!(p["jobs"][0]["error"], "gateway_licence_rejected");
}
