//! Phase 27: the pilot teacher's tests 3 and 4 (2026-12-14) through the portal - the pupils' link on the
//! pupils-only port, sources by subject, only the missing materials made again, what waits in the
//! queue, a material added to the pack later and a slide split in two.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

fn lesson(class_id: &str, topic: &str) -> Value {
    json!({ "class_id": class_id, "topic": topic, "duration": 45, "start_mode": "own_idea",
        "knowledge_level": "new", "sources_mode": "suggest",
        "settings": { "pack_scope": ["presentation", "scenario"] } })
}

fn kinds(v: &Value) -> Vec<String> {
    v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["kind"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn test_the_round_link_opens_on_the_pupils_port() {
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("j1").await;
    let mut body = lesson(&class_id, "Tworzenie baz danych");
    body["start_mode"] = json!("with_students");
    let v = e.post_json(&t, "/api/studio/designs", Some(body)).await;
    let uri = format!(
        "/api/public/round/{}",
        v["round"]["token"].as_str().unwrap()
    );
    let pupils = api::pupil_router(e.state.clone());
    let req = Request::builder().uri(&uri).body(Body::empty()).unwrap();
    assert_eq!(
        pupils.oneshot(req).await.unwrap().status(),
        StatusCode::OK,
        "{uri}"
    );
}

#[tokio::test]
async fn test_sources_know_the_subjects_they_were_used_for() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("j2").await;
    let mut ids = vec![];
    for title in ["Inwokacja", "Cennik reklam"] {
        let s = json!({ "kind": "text", "title": title, "content": "Treść źródła." });
        let v = e.post_json(&t, "/api/studio/sources", Some(s)).await;
        ids.push(v["id"].clone());
    }
    let mut body = lesson(&class_id, "Inwokacja");
    body["source_ids"] = json!([ids[0]]);
    e.post_json(&t, "/api/studio/designs", Some(body)).await;
    let quick = json!({ "subject": "marketing_reklama", "school_type": "technikum", "grade": 2,
        "topic": "Cennik", "duration": 45, "start_mode": "own_idea", "knowledge_level": "new",
        "sources_mode": "suggest", "source_ids": [ids[1]] });
    e.post_json(&t, "/api/studio/designs", Some(quick)).await;
    let list = e.get_json(&t, "/api/studio/sources").await;
    let subjects = |title: &str| {
        list.as_array()
            .unwrap()
            .iter()
            .find(|s| s["title"] == title)
            .unwrap()["subjects"]
            .clone()
    };
    assert_eq!(subjects("Inwokacja"), json!(["polski"]), "{list}");
    assert_eq!(subjects("Cennik reklam"), json!(["marketing_reklama"]));
}

#[tokio::test]
async fn test_only_the_missing_material_is_made_again_and_waiting_tasks_stop() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("j3").await;
    let v = e
        .post_json(
            &t,
            "/api/studio/designs",
            Some(lesson(&class_id, "Pierwsza")),
        )
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    // Approved and stopped before anything was written: nothing is there, nothing waits.
    e.post_json(&t, &format!("{url}/approve"), None).await;
    let other = e
        .post_json(&t, "/api/studio/designs", Some(lesson(&class_id, "Druga")))
        .await;
    assert_eq!(other["ahead"][0]["topic"], "Pierwsza", "{other}");
    assert_eq!(other["ahead"][0]["jobs"], 2);
    let v = e.post_json(&t, &format!("{url}/stop"), None).await;
    assert_eq!((v["busy"].clone(), kinds(&v).len()), (json!(false), 0));

    // "Przygotuj brakujące materiały" makes both; then one fails and only that one is made.
    e.post_json(&t, &format!("{url}/missing"), None).await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(kinds(&v), ["scenario", "presentation"], "{v}");
    assert_eq!(v["status"], "materials_ready");
    let mut tx = db::system_tx(&e.state.db).await.unwrap();
    sqlx::query("DELETE FROM lesson_materials WHERE kind = 'scenario'")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("UPDATE studio_jobs SET status = 'failed', error = 'generation_failed' WHERE kind = 'scenario'")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let v = e.post_json(&t, &format!("{url}/missing"), None).await;
    let waiting: Vec<&Value> = v["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|j| j["status"] == "queued")
        .collect();
    assert_eq!(
        (waiting.len(), waiting[0]["kind"].clone()),
        (1, json!("scenario")),
        "{v}"
    );
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(kinds(&v), ["scenario", "presentation"]);
    assert_eq!(v["status"], "materials_ready");
}

#[tokio::test]
async fn test_a_material_added_later_joins_the_pack_and_a_slide_is_split() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("j4").await;
    let v = e
        .post_json(
            &t,
            "/api/studio/designs",
            Some(lesson(&class_id, "Bazy danych")),
        )
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    e.post_json(&t, &format!("{url}/approve"), None).await;
    e.drain().await;
    let v = e
        .post_json(&t, &format!("{url}/materials/spreadsheet/regenerate"), None)
        .await;
    assert_eq!(
        v["proposal"]["pack_scope"],
        json!(["scenario", "presentation", "spreadsheet"]),
        "{v}"
    );
    e.drain().await;

    // The demo scenario's step points at slide 2; splitting slide 1 moves that slide to 3.
    let refs = |v: &Value| v["content"]["steps"][0]["refs"].clone();
    let before = e.material(&t, &url, "scenario").await;
    assert!(
        refs(&before).to_string().contains("presentation/slides/1"),
        "{before}"
    );
    let lock = json!({ "path": "/slides/1", "locked": true });
    e.put_json(&t, &format!("{url}/materials/presentation/item-lock"), lock)
        .await;
    let ask = json!({ "path": "/slides/0", "note": "Podziel ten slajd na dwa" });
    e.post_json(
        &t,
        &format!("{url}/materials/presentation/item-regenerate"),
        Some(ask),
    )
    .await;
    e.drain().await;
    let deck = e.material(&t, &url, "presentation").await;
    assert_eq!(
        deck["content"]["slides"].as_array().unwrap().len(),
        3,
        "{deck}"
    );
    assert_eq!(deck["locked_items"], json!(["/slides/2"]));
    let after = e.material(&t, &url, "scenario").await;
    assert!(
        refs(&after).to_string().contains("presentation/slides/2"),
        "{after}"
    );
    assert!(!refs(&after).to_string().contains("presentation/slides/1"));
}
