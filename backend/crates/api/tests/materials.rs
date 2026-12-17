//! Unit materials: generate, edit (kept on regeneration), materials exports.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use domain::Role;
use serde_json::json;

async fn drain(e: &common::Env) {
    while api::generation::worker::process_one(&e.state)
        .await
        .unwrap()
    {}
}

#[tokio::test]
async fn test_materials_generate_edit_keep_and_export() {
    let e = env(d(2026, 10, 1)).await;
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
        "name": "3TR", "subject": "marketing_reklama", "school_type": "technikum", "study_form": "dzienna",
        "grade": 3, "voivodeship": "slaskie", "school_year": "2026/2027", "cohort": "sep", "graduating": false,
        "calendar": { "start": def["start"], "end": "2026-11-27", "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [1, 0, 1, 0, 1, 0, 0] } }
    });
    let (_, class, _) = e.call("POST", "/api/classes", Some(&t), Some(body)).await;
    let url = format!("/api/classes/{}/programme", class["id"].as_str().unwrap());
    let (_, p, _) = e
        .call(
            "POST",
            &url,
            Some(&t),
            Some(json!({ "prompt": "Kampanie reklamowe" })),
        )
        .await;
    let id = p["id"].as_str().unwrap().to_string();
    drain(&e).await;
    let (st, err, _) = e
        .call(
            "POST",
            &format!("/api/programmes/{id}/materials"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(
        (st, err["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("programme_busy")),
        "needs lessons first"
    );
    e.call(
        "POST",
        &format!("/api/programmes/{id}/approve"),
        Some(&t),
        None,
    )
    .await;
    drain(&e).await;
    let (_, err, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/export/pakiet-ucznia.docx"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(err["error"], "materials_missing");

    let (st, p, _) = e
        .call(
            "POST",
            &format!("/api/programmes/{id}/materials"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{p}");
    let units = p["outline"]["units"].as_array().unwrap().len();
    drain(&e).await;
    let (_, items, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/materials"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(items.as_array().unwrap().len(), units);

    let mut content = items[0]["content"].clone();
    content["summary"] = json!("Moje podsumowanie");
    let (st, item, _) = e
        .call(
            "PUT",
            &format!("/api/programmes/{id}/materials/1"),
            Some(&t),
            Some(json!({ "content": content })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(item["edited"], true);
    e.call(
        "POST",
        &format!("/api/programmes/{id}/materials"),
        Some(&t),
        None,
    )
    .await;
    drain(&e).await;
    let (_, items, _) = e
        .call(
            "GET",
            &format!("/api/programmes/{id}/materials"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(items[0]["content"]["summary"], "Moje podsumowanie");

    for name in [
        "pakiet-ucznia.docx",
        "korepetycje.docx",
        "klucz-odpowiedzi.docx",
        "plan-wynikowy.docx",
    ] {
        let (st, _, _) = e
            .call(
                "GET",
                &format!("/api/programmes/{id}/export/{name}"),
                Some(&t),
                None,
            )
            .await;
        assert_eq!(st, StatusCode::OK, "{name}");
    }
}
