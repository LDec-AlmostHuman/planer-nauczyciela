//! Phase 21 (the user: "loop of questions before the first prompt"): the assistant asks up to
//! three questions before the first proposal; the teacher answers or skips them, then the
//! proposal round runs with the answers in the request.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

fn request(class_id: &str, notes: &str) -> Value {
    json!({ "class_id": class_id, "topic": "Kampania reklamowa", "duration": 45,
        "start_mode": "own_idea", "knowledge_level": "new", "sources_mode": "suggest",
        "notes": notes, "questions": true })
}

#[tokio::test]
async fn test_questions_then_answers_then_the_proposal() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("q1").await;
    let v = e
        .post_json(&t, "/api/studio/designs", Some(request(&class_id, "")))
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "questions", "{v}");
    let qs = v["clarifications"].as_array().unwrap();
    assert_eq!(qs.len(), 3, "{v}");
    assert!(qs.iter().all(|q| q["answer"] == ""));
    assert!(v["proposal"].is_null());
    // Two answers, the third question left empty.
    let body = json!({ "answers": ["Znają podstawy marketingu.", "Praca w grupach"] });
    let (st, v, _) = e
        .call("POST", &format!("{url}/answers"), Some(&t), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "proposed", "{v}");
    assert_eq!(
        v["clarifications"][0]["answer"],
        "Znają podstawy marketingu."
    );
    assert_eq!(v["clarifications"][2]["answer"], "");
    // Answering again after the proposal is refused.
    let (st, body, _) = e
        .call(
            "POST",
            &format!("{url}/answers"),
            Some(&t),
            Some(json!({ "skip": true })),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "invalid_answers");
}

#[tokio::test]
async fn test_skip_and_no_questions_after_a_full_description() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("q2").await;
    // "Pomiń": no answers kept, the proposal comes all the same.
    let v = e
        .post_json(&t, "/api/studio/designs", Some(request(&class_id, "")))
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    let v = e
        .post_json(&t, &format!("{url}/answers"), Some(json!({ "skip": true })))
        .await;
    assert_eq!(v["status"], "draft", "{v}");
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "proposed", "{v}");
    assert!(
        v["clarifications"]
            .as_array()
            .unwrap()
            .iter()
            .all(|q| q["answer"] == "")
    );
    // A long description says enough: no questions, straight to the proposal.
    let notes = "Uczniowie znają podstawy. ".repeat(15);
    let v = e
        .post_json(&t, "/api/studio/designs", Some(request(&class_id, &notes)))
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "proposed", "{v}");
    assert!(v.get("clarifications").is_none_or(|c| c == &json!([])));
}

#[tokio::test]
async fn test_answers_are_checked() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("q3").await;
    let v = e
        .post_json(&t, "/api/studio/designs", Some(request(&class_id, "")))
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    // More answers than questions, or one too long.
    for answers in [json!(["a", "b", "c", "d"]), json!(["x".repeat(1001)])] {
        let (st, body, _) = e
            .call(
                "POST",
                &format!("{url}/answers"),
                Some(&t),
                Some(json!({ "answers": answers })),
            )
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "invalid_answers");
    }
    // The questions the client sent with the request are not taken.
    let mut req = request(&class_id, "");
    req["clarifications"] = json!([{ "question": "Q", "answer": "A" }]);
    req["questions"] = json!(false);
    let v = e.post_json(&t, "/api/studio/designs", Some(req)).await;
    assert!(
        v.get("clarifications").is_none_or(|c| c == &json!([])),
        "{v}"
    );
}
