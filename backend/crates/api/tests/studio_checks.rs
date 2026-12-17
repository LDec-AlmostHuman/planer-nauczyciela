//! Phase 09: pre-share checks (deterministic) and the AI review of the pack.

mod common;

use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_checks_and_review() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("k1").await;
    let url = e.ready_design(&t, &class_id).await;
    let c = e.get_json(&t, &format!("{url}/checks")).await;
    assert_eq!(c["ok"], true, "{c}");
    let codes: Vec<&str> = c["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["code"].as_str().unwrap())
        .collect();
    assert!(
        codes.contains(&"timing_scenario"),
        "mock scenario has one 10-minute step: {codes:?}"
    );

    let mut quiz = e.material(&t, &url, "quiz").await["content"].clone();
    quiz["variants"][0]["questions"][0]["answer"] = json!("");
    e.put_json(
        &t,
        &format!("{url}/materials/quiz"),
        json!({ "content": quiz }),
    )
    .await;
    let c = e.get_json(&t, &format!("{url}/checks")).await;
    assert_eq!(c["ok"], false);
    let missing = c["checks"].as_array().unwrap().iter().any(|x| {
        x["code"] == "answer_missing"
            && x["kind"] == "quiz"
            && x["path"] == "/variants/0/questions/0"
    });
    assert!(missing, "{c}");

    e.post_json(&t, &format!("{url}/review"), None).await;
    e.drain().await;
    assert_eq!(
        e.get_json(&t, &url).await["review"]["issues"][0]["severity"],
        "suggestion"
    );
}
