//! Classes: defaults, preview, CRUD, ownership, tenancy and locked mode.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use domain::Role;
use serde_json::{Value, json};

async fn class_body(e: &common::Env, cookie: &str) -> Value {
    let req = json!({ "school_year": "2026/2027", "voivodeship": "mazowieckie", "cohort": "sep", "graduating": true });
    let (st, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(cookie), Some(req))
        .await;
    assert_eq!(st, StatusCode::OK);
    json!({
        "name": "4TR", "subject": "marketing_reklama", "school_type": "technikum",
        "study_form": "dzienna", "grade": 4, "qualification": "pgf08", "voivodeship": "mazowieckie",
        "school_year": "2026/2027", "cohort": "sep", "graduating": true,
        "calendar": { "start": def["start"], "end": def["end"], "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [1, 1, 0, 1, 1, 0, 0] } }
    })
}

#[tokio::test]
async fn test_teacher_creates_class_and_gets_client_example_schedule() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let tpw = e.user(school, "anna@t1.pl", Role::Teacher).await;
    let teacher = e.login("anna@t1.pl", &tpw).await;

    let body = class_body(&e, &teacher).await;
    let (st, preview, _) = e
        .call(
            "POST",
            "/api/calendar/preview",
            Some(&teacher),
            Some(body["calendar"].clone()),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(preview["total_slots"], 121);
    assert_eq!(preview["teaching_periods"], 32);

    let (st, class, _) = e
        .call("POST", "/api/classes", Some(&teacher), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{class}");
    let id = class["id"].as_str().unwrap().to_string();
    let (_, sched, _) = e
        .call(
            "GET",
            &format!("/api/classes/{id}/schedule"),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(sched["total_slots"], 121);
    let (_, list, _) = e.call("GET", "/api/classes", Some(&teacher), None).await;
    assert_eq!(list[0]["total_slots"], 121);
    let (_, dash, _) = e.call("GET", "/api/dashboard", Some(&teacher), None).await;
    assert_eq!(dash["items"][0]["title"], "4TR");
    assert_eq!(dash["items"][0]["subject"], "marketing_reklama");
}

#[tokio::test]
async fn test_ownership_admin_reads_other_teacher_gets_404() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let a = e
        .login(
            "anna@t1.pl",
            &e.user(school, "anna@t1.pl", Role::Teacher).await,
        )
        .await;
    let b = e
        .login(
            "jan@t1.pl",
            &e.user(school, "jan@t1.pl", Role::Teacher).await,
        )
        .await;
    let body = class_body(&e, &a).await;
    let (_, class, _) = e
        .call("POST", "/api/classes", Some(&a), Some(body.clone()))
        .await;
    let url = format!("/api/classes/{}", class["id"].as_str().unwrap());

    let (st, _, _) = e.call("GET", &url, Some(&b), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = e.call("GET", &url, Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _, _) = e.call("PUT", &url, Some(&admin), Some(body.clone())).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _, _) = e.call("DELETE", &url, Some(&b), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = e.call("DELETE", &url, Some(&a), None).await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn test_other_school_cannot_see_class() {
    let e = env(d(2026, 10, 1)).await;
    let (s1, pw1) = e.school("Technikum 1", "admin@t1.pl").await;
    let (s2, pw2) = e.school("Liceum 2", "admin@l2.pl").await;
    let a1 = e.login("admin@t1.pl", &pw1).await;
    let a2 = e.login("admin@l2.pl", &pw2).await;
    e.licence(s1, &a1).await;
    e.licence(s2, &a2).await;
    let body = class_body(&e, &a1).await;
    let (_, class, _) = e.call("POST", "/api/classes", Some(&a1), Some(body)).await;
    let url = format!("/api/classes/{}", class["id"].as_str().unwrap());
    let (st, _, _) = e.call("GET", &url, Some(&a2), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_validation_errors() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let mut body = class_body(&e, &admin).await;
    body["subject"] = json!("astrology");
    let (_, err, _) = e
        .call("POST", "/api/classes", Some(&admin), Some(body.clone()))
        .await;
    assert_eq!(err["error"], "invalid_class");
    body["subject"] = json!("polski");
    body["voivodeship"] = json!("atlantis");
    let (_, err, _) = e
        .call("POST", "/api/classes", Some(&admin), Some(body.clone()))
        .await;
    assert_eq!(err["error"], "invalid_class", "an unknown voivodeship");
    body["voivodeship"] = json!("mazowieckie");
    body["subject_name"] = json!("x".repeat(81));
    let (_, err, _) = e
        .call("POST", "/api/classes", Some(&admin), Some(body.clone()))
        .await;
    assert_eq!(
        err["error"], "invalid_class",
        "a subject name over 80 characters"
    );
    body["subject_name"] = Value::Null;
    // Phase 24 B ("inna (wpisz)"): a qualification not on the list is the teacher's own name -
    // one line of at most 120 characters.
    body["subject"] = json!("marketing_reklama");
    for bad in [json!("x".repeat(121)), json!("dwie\nlinie"), json!(" ")] {
        body["qualification"] = bad.clone();
        let (_, err, _) = e
            .call("POST", "/api/classes", Some(&admin), Some(body.clone()))
            .await;
        assert_eq!(err["error"], "invalid_class", "{bad}");
    }
    body["qualification"] = json!("Technik grafiki i poligrafii cyfrowej");
    let (st, made, _) = e
        .call("POST", "/api/classes", Some(&admin), Some(body.clone()))
        .await;
    assert_eq!(st, StatusCode::OK, "{made}");
    assert_eq!(
        made["qualification"],
        "Technik grafiki i poligrafii cyfrowej"
    );
    body["qualification"] = json!("pgf08");
    body["calendar"]["end"] = json!("2026-01-01");
    let (_, err, _) = e
        .call(
            "POST",
            "/api/calendar/preview",
            Some(&admin),
            Some(body["calendar"].clone()),
        )
        .await;
    assert_eq!(err["error"], "calendar_invalid_range");
}

#[tokio::test]
async fn test_locked_school_keeps_titles_but_blocks_classes() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let body = class_body(&e, &admin).await;
    let (_, class, _) = e
        .call("POST", "/api/classes", Some(&admin), Some(body))
        .await;
    *e.today.lock().unwrap() = d(2027, 6, 26);
    let url = format!("/api/classes/{}", class["id"].as_str().unwrap());
    let (st, _, _) = e.call("GET", &url, Some(&admin), None).await;
    assert_eq!(st, StatusCode::LOCKED);
    let (st, dash, _) = e.call("GET", "/api/dashboard", Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dash["items"].as_array().unwrap().len(), 1);
}

/// Phase 20 (the pilot teacher, 2026-11-18): "Zapisz klasę" with an emptied field ended in the generic error.
/// An unreadable body now answers in our error shape and names the field.
#[tokio::test]
async fn test_an_emptied_field_is_named_not_a_generic_error() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let body = class_body(&e, &admin).await;
    let (_, class, _) = e
        .call("POST", "/api/classes", Some(&admin), Some(body.clone()))
        .await;
    let url = format!("/api/classes/{}", class["id"].as_str().unwrap());
    let cases = [
        ("/calendar/start", json!(""), "calendar.start"),
        (
            "/calendar/pattern/per_weekday/0",
            Value::Null,
            "calendar.pattern",
        ),
        ("/grade", Value::Null, "grade"),
    ];
    for (pointer, value, field) in cases {
        let mut b = body.clone();
        *b.pointer_mut(pointer).unwrap() = value;
        let (st, err, _) = e.call("PUT", &url, Some(&admin), Some(b)).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{pointer}");
        assert_eq!(err["error"], "invalid_input", "{pointer}: {err}");
        assert_eq!(err["field"], field, "{pointer}");
    }
    // A valid save is untouched by the layer.
    let (st, _, _) = e.call("PUT", &url, Some(&admin), Some(body)).await;
    assert_eq!(st, StatusCode::OK);
}

/// Phase 21 (the pilot teacher's five fields): a class is saved with the school type, profile, grade and the
/// subject as the teacher names it - no voivodeship and no timetable yet. A year plan asks for
/// the timetable when it is started; the documents use the teacher's subject name.
#[tokio::test]
async fn test_minimal_class_then_the_plan_asks_for_lessons() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let tpw = e.user(school, "anna@t1.pl", Role::Teacher).await;
    let teacher = e.login("anna@t1.pl", &tpw).await;
    let req = json!({ "school_year": "2026/2027", "voivodeship": "", "cohort": "sep", "graduating": false });
    let (st, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(&teacher), Some(req))
        .await;
    assert_eq!(st, StatusCode::OK, "defaults without a voivodeship: {def}");
    let ferie = def["breaks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["kind"] == "ferie");
    assert!(!ferie, "no winter holidays without a voivodeship");
    let body = json!({
        "name": "III technik reklamy", "subject": "marketing_reklama",
        "subject_name": "Kampanie reklamowe", "school_type": "technikum", "study_form": "dzienna",
        "grade": 3, "profile": "technik reklamy", "voivodeship": "", "school_year": "2026/2027",
        "cohort": "sep", "graduating": false,
        "calendar": { "start": def["start"], "end": def["end"], "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [0, 0, 0, 0, 0, 0, 0] } }
    });
    let (st, class, _) = e
        .call("POST", "/api/classes", Some(&teacher), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{class}");
    assert_eq!(class["subject_name"], "Kampanie reklamowe");
    let id = class["id"].as_str().unwrap();
    let (_, list, _) = e.call("GET", "/api/classes", Some(&teacher), None).await;
    assert_eq!(list[0]["subject_name"], "Kampanie reklamowe");
    assert_eq!(list[0]["total_slots"], 0);
    let (_, err, _) = e
        .call(
            "POST",
            &format!("/api/classes/{id}/programme"),
            Some(&teacher),
            Some(json!({ "prompt": "Kampanie reklamowe w III klasie" })),
        )
        .await;
    assert_eq!(err["error"], "calendar_no_lessons");
    let (_, err, _) = e
        .call(
            "POST",
            &format!("/api/classes/{id}/programme/import"),
            Some(&teacher),
            Some(json!({ "topics": ["Lekcja 1", "Lekcja 2"] })),
        )
        .await;
    // Phase 22: a rozkład in hours, without dates (`plan_undated.rs`).
    assert_eq!(err["dated"], false, "{err}");
}
