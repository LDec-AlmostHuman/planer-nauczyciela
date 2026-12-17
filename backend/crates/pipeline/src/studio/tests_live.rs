//! 2026-12-15: the questions of group B written again by a real local model. Not a part of the suite:
//!   LIVE_URL=http://<llama.cpp server> LIVE_LESSON=<lesson.json of sample-lesson.mjs> \
//!     cargo test --offline -p pipeline live_twins -- --ignored --nocapture

use super::tests::{ctx, input};
use domain::generation::Usage;
use domain::studio::{MaterialTask, groups};
use llm::{JsonMode, Provider, ProviderConfig};
use serde_json::Value;

#[tokio::test]
#[ignore = "needs a model server"]
async fn live_twins() {
    let _ = tracing_subscriber::fmt().try_init();
    let p = Provider::from_config(&ProviderConfig {
        kind: "openai".into(),
        base_url: std::env::var("LIVE_URL").unwrap(),
        api_key: String::new(),
        models: ["local", "local", "local"].map(String::from),
        timeout_secs: 900,
        json_mode: JsonMode::Grammar,
    })
    .unwrap();
    let file = std::fs::read_to_string(std::env::var("LIVE_LESSON").unwrap()).unwrap();
    let lesson: Value = serde_json::from_str(&file).unwrap();
    let mut quiz = lesson["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["kind"] == "quiz")
        .unwrap()["content"]
        .clone();
    let mut i = input(45, vec![]);
    i.topic = lesson["topic"].as_str().unwrap().into();
    let t = MaterialTask {
        context: ctx(),
        input: i,
        proposal: serde_json::from_value(lesson["proposal"].clone()).unwrap(),
        sources: vec![],
        kind: "quiz".into(),
        related: vec![],
        revision: None,
    };
    println!("repeated before: {:?}", groups::repeated("quiz", &quiz));
    super::twins::apart(&p, &t, &mut quiz, &mut Usage::default()).await;
    println!(
        "{}",
        serde_json::to_string_pretty(&quiz["variants"]).unwrap()
    );
    assert!(groups::repeated("quiz", &quiz).is_empty());
}
