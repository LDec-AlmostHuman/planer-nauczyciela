//! Phase 21 (2026-12-10): interface levels (simple by default, switched in the header) and
//! the pilot teacher's lesson settings - difficulty levels and the teaching method (his list or own text).

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_ui_level_starts_simple_and_is_switched_per_user() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("lv1").await;
    let me = e.get_json(&t, "/api/auth/me").await;
    assert_eq!(me["user"]["ui_level"], "simple", "{me}");
    let (st, _, _) = e
        .call(
            "PUT",
            "/api/auth/ui-level",
            Some(&t),
            Some(json!({ "level": "advanced" })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let me = e.get_json(&t, "/api/auth/me").await;
    assert_eq!(me["user"]["ui_level"], "advanced", "{me}");
    let (st, body, _) = e
        .call(
            "PUT",
            "/api/auth/ui-level",
            Some(&t),
            Some(json!({ "level": "expert" })),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "invalid_ui_level");
}

#[tokio::test]
async fn test_design_keeps_difficulty_and_own_teaching_method() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("lv2").await;
    let body = json!({ "class_id": class_id, "topic": "Kampania reklamowa", "duration": 45,
        "start_mode": "options", "knowledge_level": "new", "sources_mode": "suggest",
        "settings": { "difficulty": "basic", "method": "metoda stacji zadaniowych",
                      "pack_scope": ["scenario"] } });
    let (st, v, _) = e
        .call("POST", "/api/studio/designs", Some(&t), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["settings"]["method"], "metoda stacji zadaniowych");
    assert_eq!(v["settings"]["difficulty"], "basic");
    // A method longer than a short phrase is refused.
    let long = "x".repeat(121);
    let body = json!({ "class_id": class_id, "topic": "T", "duration": 45, "start_mode": "options",
        "knowledge_level": "new", "sources_mode": "suggest", "settings": { "method": long } });
    let (st, _, _) = e
        .call("POST", "/api/studio/designs", Some(&t), Some(body))
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

/// Phase 24 A (one "Dostosuj" taxonomy): a page that still sends the former lists gets the lesson
/// saved in the new terms - the form is the method, "debata oksfordzka" is no exercise type, the
/// "projekt" check is gone and "powtórzenie wiadomości" is the stage.
#[tokio::test]
async fn test_former_dostosuj_values_are_saved_in_the_one_list() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("lv3").await;
    let body = json!({ "class_id": class_id, "topic": "Kampania reklamowa", "duration": 45,
        "start_mode": "options", "knowledge_level": "new", "sources_mode": "suggest",
        "settings": { "form": "new_knowledge", "check_type": "project",
                      "exercise_types": ["oxford_debate", "essay"], "pack_scope": ["scenario"] } });
    let (st, v, _) = e
        .call("POST", "/api/studio/designs", Some(&t), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["settings"]["method"], "theory_example_practice", "{v}");
    assert!(v["settings"].get("form").is_none(), "{v}");
    assert!(v["settings"]["check_type"].is_null(), "{v}");
    assert_eq!(v["settings"]["exercise_types"], json!(["essay"]));
    let body = json!({ "class_id": class_id, "topic": "Powtórka", "duration": 45,
        "start_mode": "options", "knowledge_level": "new", "sources_mode": "suggest",
        "settings": { "method": "revision", "pack_scope": ["scenario"] } });
    let (st, v, _) = e
        .call("POST", "/api/studio/designs", Some(&t), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v["settings"]["method"].is_null(), "{v}");
    assert_eq!(v["knowledge_level"], "revise", "{v}");
}
