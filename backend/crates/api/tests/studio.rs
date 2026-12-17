//! Lesson studio proposal flow with the mock provider: class profile, alternatives, choosing,
//! tweak, teacher edit of the proposal. Pack and materials are in `studio_pack.rs`.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

fn design_body(class_id: &str, mode: &str) -> Value {
    json!({
        "class_id": class_id, "topic": "Inwokacja „Pana Tadeusza” - tęsknota za ojczyzną",
        "duration": 45, "start_mode": mode, "knowledge_level": "new", "sources_mode": "suggest",
        "notes": "Klasa lubi dyskusje. Kontakt: ewa@szkola.pl", "settings": { "check_type": "questions" }
    })
}

fn phase_minutes(p: &Value) -> u64 {
    p["phases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["minutes"].as_u64().unwrap())
        .sum()
}

#[tokio::test]
async fn test_studio_profile_alternatives_choose_tweak_edit() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("s1").await;

    let profile = json!({ "students_count": 24, "lesson_minutes": 45, "equipment": ["projector"], "needs_note": "3 osoby potrzebują krótszych poleceń" });
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}/profile"),
            Some(&teacher),
            Some(profile),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (_, class, _) = e
        .call(
            "GET",
            &format!("/api/classes/{class_id}"),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(class["studio_profile"]["students_count"], 24);
    let bad = json!({ "equipment": ["teleporter"] });
    let (_, err, _) = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}/profile"),
            Some(&teacher),
            Some(bad),
        )
        .await;
    assert_eq!(err["error"], "invalid_profile");

    let (st, v, _) = e
        .call(
            "POST",
            "/api/studio/designs",
            Some(&teacher),
            Some(design_body(&class_id, "options")),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(
        (v["status"].clone(), v["busy"].clone()),
        (json!("draft"), json!(true))
    );
    let id = v["id"].as_str().unwrap().to_string();
    let url = format!("/api/studio/designs/{id}");
    let (_, err, _) = e
        .call("POST", &format!("{url}/approve"), Some(&teacher), None)
        .await;
    assert_eq!(err["error"], "studio_busy");

    e.drain().await;
    let (_, v, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(v["status"], "proposed", "{v}");
    assert_eq!(v["variants"].as_array().unwrap().len(), 3);
    assert_eq!(v["proposal"], Value::Null);
    assert!(
        v["variants"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| phase_minutes(p) == 45)
    );

    let (_, err, _) = e
        .call(
            "POST",
            &format!("{url}/choose"),
            Some(&teacher),
            Some(json!({ "variant": 7 })),
        )
        .await;
    assert_eq!(err["error"], "invalid_variant");
    let (_, v, _) = e
        .call(
            "POST",
            &format!("{url}/choose"),
            Some(&teacher),
            Some(json!({ "variant": 1 })),
        )
        .await;
    assert!(v["proposal"]["title"].is_string());
    assert_eq!(v["variants"], json!([]));

    let (_, v, _) = e
        .call(
            "POST",
            &format!("{url}/tweak"),
            Some(&teacher),
            Some(json!({ "kind": "simpler" })),
        )
        .await;
    assert_eq!(v["busy"], true);
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(
        (v["status"].clone(), phase_minutes(&v["proposal"])),
        (json!("proposed"), 45)
    );

    let mut edited = v["proposal"].clone();
    edited["title"] = json!("Inwokacja - moja wersja");
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("{url}/proposal"),
            Some(&teacher),
            Some(json!({ "proposal": edited })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
}
