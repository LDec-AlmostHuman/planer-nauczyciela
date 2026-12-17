//! Lesson studio pack with the mock provider: approval queues one job per material, teacher
//! edits are kept when another material is regenerated, isolation between teachers; quick
//! lessons (no class) and a failed job retried after the licence came back.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_studio_approve_materials_edit_kept_isolation() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("p1").await;
    let body = json!({ "class_id": class_id, "topic": "Inwokacja", "duration": 45, "start_mode": "own_idea",
        "knowledge_level": "new", "sources_mode": "suggest" });
    let (_, v, _) = e
        .call("POST", "/api/studio/designs", Some(&teacher), Some(body))
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;

    let (_, v, _) = e
        .call("POST", &format!("{url}/approve"), Some(&teacher), None)
        .await;
    // Phase 21: one job per kind the assistant makes - the answer key is built from the others.
    let scope = v["proposal"]["pack_scope"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|k| domain::studio::kinds::is_generated(k.as_str().unwrap()))
        .count();
    assert_eq!(
        v["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|j| j["stage"] == "material")
            .count(),
        scope
    );
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(v["status"], "materials_ready", "{v}");
    assert_eq!(v["materials"].as_array().unwrap().len(), scope);

    let first = v["materials"][0].clone();
    let kind = first["kind"].as_str().unwrap().to_string();
    let (_, err, _) = e
        .call(
            "PUT",
            &format!("{url}/materials/{kind}"),
            Some(&teacher),
            Some(json!({ "content": { "x": 1 } })),
        )
        .await;
    assert_eq!(err["error"], "invalid_material");
    let (_, m, _) = e
        .call(
            "PUT",
            &format!("{url}/materials/{kind}"),
            Some(&teacher),
            Some(json!({ "content": first["content"] })),
        )
        .await;
    assert_eq!(
        (
            m["material"]["kind"].as_str(),
            m["material"]["edited"].clone()
        ),
        (Some(kind.as_str()), json!(true))
    );
    assert_eq!(m["impacts"], json!([]), "unchanged content has no impacts");
    let other = v["materials"][1]["kind"].as_str().unwrap().to_string();
    e.call(
        "POST",
        &format!("{url}/materials/{other}/regenerate"),
        Some(&teacher),
        None,
    )
    .await;
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, Some(&teacher), None).await;
    assert_eq!(
        (v["status"].clone(), v["materials"][0]["edited"].clone()),
        (json!("materials_ready"), json!(true))
    );

    let (_, list, _) = e
        .call("GET", "/api/studio/designs", Some(&teacher), None)
        .await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    let (other_teacher, _) = e.polish_class("s2").await;
    let (st, _, _) = e.call("GET", &url, Some(&other_teacher), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = e.call("DELETE", &url, Some(&teacher), None).await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn test_quick_lesson_validation_and_expired_licence() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, _) = e.polish_class("q1").await;
    let quick = json!({ "topic": "Ułamki zwykłe", "duration": 45, "start_mode": "own_idea", "knowledge_level": "basics", "sources_mode": "suggest" });
    let (_, err, _) = e
        .call(
            "POST",
            "/api/studio/designs",
            Some(&teacher),
            Some(quick.clone()),
        )
        .await;
    assert_eq!(err["error"], "invalid_design");
    let mut ok = quick.clone();
    ok["subject"] = json!("matematyka");
    ok["school_type"] = json!("sp");
    ok["grade"] = json!(5);
    let (st, v, _) = e
        .call("POST", "/api/studio/designs", Some(&teacher), Some(ok))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    *e.today.lock().unwrap() = d(2027, 7, 1);
    e.drain().await;
    *e.today.lock().unwrap() = d(2026, 10, 2);
    let (_, v, _) = e
        .call(
            "GET",
            &format!("/api/studio/designs/{}", v["id"].as_str().unwrap()),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(v["jobs"][0]["error"], "gateway_licence_rejected");
    let (_, v, _) = e
        .call(
            "POST",
            &format!("/api/studio/designs/{}/retry", v["id"].as_str().unwrap()),
            Some(&teacher),
            None,
        )
        .await;
    e.drain().await;
    let (_, v, _) = e
        .call(
            "GET",
            &format!("/api/studio/designs/{}", v["id"].as_str().unwrap()),
            Some(&teacher),
            None,
        )
        .await;
    assert_eq!(v["status"], "proposed", "{v}");
}
