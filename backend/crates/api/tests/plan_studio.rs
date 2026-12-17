//! Phase 22 (C5, the pilot teacher's prototype: each topic of the plan "Do przygotowania" or "Gotowa",
//! "Przygotuj kolejną lekcję"): the plan's lessons prepared in the studio. A pack is ready when
//! its final documents are built and every material is still approved.

mod common;

use axum::http::StatusCode;
use common::plan::{id, lessons};
use common::{d, env};
use serde_json::{Value, json};

fn kinds(v: &Value) -> Vec<String> {
    v["proposal"]["pack_scope"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn test_plan_lessons_prepared_in_the_studio() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ps1").await;
    let pid = e.ready_programme(&t, &class_id, 3).await;
    let ls = lessons(&e.plan(&t, &pid).await);
    let status = format!("/api/programmes/{pid}/studio");
    assert_eq!(e.get_json(&t, &status).await, json!([]));

    // Lesson 1 prepared to the end, lesson 2 only started.
    let first = e
        .post_json(&t, &format!("/api/studio/from-lesson/{}", id(&ls[0])), None)
        .await;
    let url = format!("/api/studio/designs/{}", first["id"].as_str().unwrap());
    e.drain().await;
    e.call("POST", &format!("{url}/approve"), Some(&t), None)
        .await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    for k in kinds(&v).into_iter().filter(|k| k != "answer_key") {
        e.put_json(
            &t,
            &format!("{url}/materials/{k}/approved"),
            json!({ "approved": true }),
        )
        .await;
    }
    let second = e
        .post_json(&t, &format!("/api/studio/from-lesson/{}", id(&ls[1])), None)
        .await;
    let got = e.get_json(&t, &status).await;
    let ready = |v: &Value, lesson: &Value| {
        v.as_array()
            .unwrap()
            .iter()
            .find(|x| x["lesson_id"] == lesson["id"])
            .map(|x| x["ready"].as_bool().unwrap())
    };
    assert_eq!(got.as_array().unwrap().len(), 2, "{got}");
    assert_eq!(ready(&got, &ls[0]), Some(false), "approved, not final yet");
    assert_eq!(ready(&got, &ls[1]), Some(false));
    assert_eq!(ready(&got, &ls[2]), None);
    let row = |v: &Value, lesson: &Value| {
        v.as_array()
            .unwrap()
            .iter()
            .find(|x| x["lesson_id"] == lesson["id"])
            .unwrap()
            .clone()
    };
    assert_eq!(row(&got, &ls[1])["design_id"], second["id"]);

    // "Generuj dokumenty końcowe": ready ("Gotowa").
    let (st, v, _) = e
        .call("POST", &format!("{url}/final"), Some(&t), None)
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let got = e.get_json(&t, &status).await;
    assert_eq!(ready(&got, &ls[0]), Some(true), "{got}");
    assert_eq!(row(&got, &ls[0])["design_id"], first["id"]);
    // Phase 22 (D3) / Phase 23: "Udostępniona" once shared with the class.
    assert_eq!(row(&got, &ls[0])["shared"], false, "{got}");
    let v = e.post_json(&t, &format!("{url}/share"), None).await;
    assert!(v["shared_at"].is_string(), "{v}");
    let got = e.get_json(&t, &status).await;
    assert_eq!(row(&got, &ls[0])["shared"], true, "{got}");
    let card = format!("/api/classes/{class_id}/pupils");
    let shared = e.get_json(&t, &card).await["lessons"][0].clone();
    assert_eq!(
        (shared["seq"].clone(), shared["changed"].clone()),
        (json!(1), json!(false)),
        "{shared}"
    );

    // A later change makes a material a draft again: the pack is no longer ready.
    let mut content = e.material(&t, &url, "worksheet").await["content"].clone();
    content["title"] = json!("Karta pracy - poprawiona");
    e.put_json(
        &t,
        &format!("{url}/materials/worksheet"),
        json!({ "content": content }),
    )
    .await;
    assert_eq!(ready(&e.get_json(&t, &status).await, &ls[0]), Some(false));
    // Phase 23: pupils keep what was shared; the teacher sees "Zaktualizuj".
    assert_eq!(row(&e.get_json(&t, &status).await, &ls[0])["shared"], true);
    assert_eq!(e.get_json(&t, &card).await["lessons"][0]["changed"], true);

    // Designs are personal, and another school's teacher cannot read the plan.
    let (other, _) = e.polish_class("ps2").await;
    let (st, _, _) = e.call("GET", &status, Some(&other), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
