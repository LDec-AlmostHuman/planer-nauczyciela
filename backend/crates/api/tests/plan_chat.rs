//! Phase 22 (B5, the pilot teacher's prototype: the rozkład in the teacher's own ChatGPT or Claude chat): the
//! year plan by copy and paste. The outline waits for the chat, then the lessons of every dział -
//! all in one prompt, split per dział on the paste, or one dział at a time; a refused dział waits
//! with the reason, and the plan can go back to the AI assistant. The "chat's" answers here are
//! the mock model's, pasted with text around them.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

/// What the mock model answers - here, what the teacher's chat answered.
async fn chat_says(hint: llm::Hint) -> Value {
    let req = llm::Request {
        tier: llm::Tier::Lessons,
        system: String::new(),
        user: String::new(),
        schema: json!({}),
        max_tokens: 0,
        hint,
    };
    let text = llm::Provider::Mock.complete(&req).await.unwrap().text;
    serde_json::from_str(&text).unwrap()
}

async fn dzial(n: u64, title: &str) -> Value {
    chat_says(llm::Hint::Lessons {
        count: n as u32,
        unit_title: title.into(),
        codes: vec![],
        first: 1,
    })
    .await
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
async fn test_a_year_plan_prepared_in_the_teachers_chat() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("pc1").await;
    let url = format!("/api/classes/{class_id}/programme");
    let p = e
        .post_json(
            &t,
            &url,
            Some(json!({ "prompt": "Plan roku", "reserve": 0, "via_chat": true })),
        )
        .await;
    assert_eq!(p["via_chat"], true, "{p}");
    let id = p["id"].as_str().unwrap().to_string();
    let base = format!("/api/programmes/{id}/chat");
    e.drain().await;

    // The outline waits for the chat with the model's prompt.
    let v = e.get_json(&t, &url).await;
    let w = waiting(&v);
    assert_eq!(
        (w.len(), w[0]["stage"].as_str()),
        (1, Some("outline")),
        "{v}"
    );
    let pr = e.get_json(&t, &format!("{base}/prompt")).await;
    assert_eq!(pr["pack"], false);
    let text = pr["text"].as_str().unwrap();
    assert!(
        text.contains("Odpowiedz wyłącznie jednym obiektem JSON"),
        "{text}"
    );
    assert!(text.contains("Przygotuj roczny plan"));
    let (st, err, _) = e
        .call(
            "POST",
            &format!("{base}/paste"),
            Some(&t),
            Some(json!({ "text": "Nie wiem." })),
        )
        .await;
    assert_eq!(
        (st, err["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("paste_not_json"))
    );
    let total = v["total_slots"].as_u64().unwrap() as u32;
    let outline = chat_says(llm::Hint::Outline { total }).await;
    let pasted = format!("Oto rozkład:\n```json\n{outline}\n```");
    let r = e
        .post_json(
            &t,
            &format!("{base}/paste"),
            Some(json!({ "text": pasted })),
        )
        .await;
    assert_eq!(r["taken"], json!(["outline"]), "{r}");
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "outline_ready", "{v}");
    let units = v["outline"]["units"].as_array().unwrap().clone();
    assert!(units.len() >= 3);

    // Approved: every dział waits; one prompt for all of them.
    e.post_json(&t, &format!("/api/programmes/{id}/approve"), None)
        .await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(waiting(&v).len(), units.len(), "{v}");
    let pr = e.get_json(&t, &format!("{base}/prompt")).await;
    assert_eq!(pr["pack"], true);
    assert_eq!(pr["jobs"].as_array().unwrap().len(), units.len());
    assert!(pr["text"].as_str().unwrap().contains("dzial_2"));

    // Dział 1 right, dział 2 with one lesson too few, the rest missing from the answer.
    let n = |i: usize| units[i]["lessons"].as_u64().unwrap();
    let title = |i: usize| units[i]["title"].as_str().unwrap().to_string();
    let mut wrong = dzial(n(1), &title(1)).await;
    wrong["lessons"].as_array_mut().unwrap().pop();
    let answer = json!({ "dzial_1": dzial(n(0), &title(0)).await, "dzial_2": wrong });
    let r = e
        .post_json(
            &t,
            &format!("{base}/paste"),
            Some(json!({ "text": answer.to_string() })),
        )
        .await;
    assert_eq!(r["taken"], json!(["dzial_1", "dzial_2"]), "{r}");
    assert_eq!(r["missing"].as_array().unwrap().len(), units.len() - 2);
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    let jobs = v["jobs"].as_array().unwrap();
    let job = |i: i64| jobs.iter().find(|j| j["unit_index"] == i).unwrap().clone();
    assert_eq!(job(1)["status"], "done", "{v}");
    let refused = job(2);
    assert_eq!(refused["status"], "paste");
    let why = refused["chat_error"].as_str().unwrap();
    assert!(
        why.contains(&format!("ma {} lekcji, a odpowiedź ma {}", n(1), n(1) - 1)),
        "{why}"
    );

    // Dział 2 alone, now right.
    let one = format!("{base}/prompt?job={}", refused["id"].as_str().unwrap());
    let pr = e.get_json(&t, &one).await;
    assert_eq!(pr["pack"], false);
    assert!(
        pr["text"]
            .as_str()
            .unwrap()
            .contains(&format!("Rozpisz dział 2 \"{}\"", title(1)))
    );
    let r = e
        .post_json(
            &t,
            &format!("{base}/paste"),
            Some(json!({
            "text": dzial(n(1), &title(1)).await.to_string(), "job": refused["id"] })),
        )
        .await;
    assert_eq!(r["taken"], json!(["dzial_2"]), "{r}");
    e.drain().await;

    // The rest goes back to the AI assistant, which finishes the plan.
    let v = e
        .post_json(&t, &format!("{base}/mode"), Some(json!({ "chat": false })))
        .await;
    assert_eq!(v["via_chat"], false, "{v}");
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "lessons_ready", "{v}");
    let plan = e.plan(&t, &id).await;
    let all = plan["lessons"].as_array().unwrap();
    assert_eq!(all.len() as u64, (0..units.len()).map(n).sum::<u64>());
}
