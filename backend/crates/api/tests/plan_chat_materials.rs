//! 2026-12-11: the unit materials of a plan prepared in the teacher's own ChatGPT or Claude chat
//! (Phase 22 B5) wait for the chat as its outline and lessons do - they always went to a model,
//! which a kit set up for the chat does not have. Every waiting dział in one prompt
//! (`materialy_N`), split on the paste and checked as a model's answer; never in one prompt with
//! a dział's lessons.

mod common;

use common::{d, env};
use serde_json::{Value, json};

/// What the mock model answers - here, what the teacher's chat answered.
async fn chat_says(title: &str) -> Value {
    let req = llm::Request {
        tier: llm::Tier::Lessons,
        system: String::new(),
        user: String::new(),
        schema: json!({}),
        max_tokens: 0,
        hint: llm::Hint::Materials {
            unit_title: title.into(),
        },
    };
    let text = llm::Provider::Mock.complete(&req).await.unwrap().text;
    serde_json::from_str(&text).unwrap()
}

fn waiting(v: &Value) -> Vec<Value> {
    v["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|j| j["status"] == "paste")
        .cloned()
        .collect()
}

#[tokio::test]
async fn test_unit_materials_prepared_in_the_teachers_chat() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("pm1").await;
    let id = e.ready_programme(&t, &class_id, 3).await;
    let url = format!("/api/classes/{class_id}/programme");
    let base = format!("/api/programmes/{id}/chat");
    let materials = format!("/api/programmes/{id}/materials");
    e.post_json(&t, &format!("{base}/mode"), Some(json!({ "chat": true })))
        .await;
    e.post_json(&t, &materials, None).await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    let units = v["outline"]["units"].as_array().unwrap().clone();
    let title = |i: usize| units[i]["title"].as_str().unwrap().to_string();
    assert_eq!(waiting(&v).len(), units.len(), "{v}");
    let err = e.post_json(&t, &materials, None).await;
    assert_eq!(err["error"], "programme_busy", "asked for twice");

    let pr = e.get_json(&t, &format!("{base}/prompt")).await;
    assert_eq!(pr["pack"], true, "{pr}");
    let text = pr["text"].as_str().unwrap();
    assert!(text.contains("materialy_2"), "{text}");
    assert!(text.contains("Przygotuj materiały do każdego z działów"));

    // Dział 1 right, dział 2 with an empty summary, the rest missing from the answer.
    let mut empty = chat_says(&title(1)).await;
    empty["summary"] = json!("");
    let answer = json!({ "materialy_1": chat_says(&title(0)).await, "materialy_2": empty });
    let r = e
        .post_json(
            &t,
            &format!("{base}/paste"),
            Some(json!({ "text": format!("Gotowe:\n```json\n{answer}\n```") })),
        )
        .await;
    assert_eq!(r["taken"], json!(["materialy_1", "materialy_2"]), "{r}");
    assert_eq!(r["missing"].as_array().unwrap().len(), units.len() - 2);
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    let jobs = v["jobs"].as_array().unwrap();
    let job = |i: i64| {
        jobs.iter()
            .find(|j| j["unit_index"] == i && j["stage"] == "materials")
            .unwrap()
            .clone()
    };
    assert_eq!(job(1)["status"], "done", "{v}");
    assert_eq!(job(2)["status"], "paste");
    assert!(job(2)["chat_error"].as_str().is_some_and(|w| !w.is_empty()));
    let got = e.get_json(&t, &materials).await;
    assert_eq!(got.as_array().map(Vec::len), Some(1), "{got}");

    // A dział's lessons asked for again wait too: then one job at a time.
    e.post_json(
        &t,
        &format!("/api/programmes/{id}/units/1/regenerate"),
        None,
    )
    .await;
    e.drain().await;
    let pr = e.get_json(&t, &format!("{base}/prompt")).await;
    assert_eq!(
        (pr["pack"].clone(), pr["jobs"].as_array().map(Vec::len)),
        (json!(false), Some(1)),
        "{pr}"
    );

    // The rest goes back to the AI assistant.
    e.post_json(&t, &format!("{base}/mode"), Some(json!({ "chat": false })))
        .await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert!(waiting(&v).is_empty(), "{v}");
    let got = e.get_json(&t, &materials).await;
    assert_eq!(got.as_array().map(Vec::len), Some(units.len()), "{got}");
}
