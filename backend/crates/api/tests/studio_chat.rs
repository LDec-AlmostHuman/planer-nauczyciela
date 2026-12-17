//! Phase 22: a lesson prepared in the teacher's own ChatGPT or Claude chat - the jobs wait for the
//! pasted answer, the prompt is the model's, a pack answer is split per material, a refused or
//! missing material waits for the next paste, and the lesson can go back to the AI assistant.
//! The "chat's" answers here are the mock model's, pasted with text around them.
//! E3 (2026-12-10): a "Bielik" saved before the kit was switched to the chat follows the kit.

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

fn material(kind: &str) -> llm::Hint {
    llm::Hint::StudioMaterial {
        topic: "Inwokacja".into(),
        kind: kind.into(),
    }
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
async fn test_a_lesson_prepared_in_the_teachers_chat() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("ch1").await;
    let t = Some(teacher.as_str());
    let body = json!({ "class_id": class_id, "topic": "Inwokacja", "duration": 45,
        "start_mode": "own_idea", "knowledge_level": "new", "sources_mode": "suggest",
        "questions": true, "chat": true });
    let (st, v, _) = e.call("POST", "/api/studio/designs", t, Some(body)).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;

    // The proposal waits for the chat (no questions round in chat mode), nothing is busy.
    let (_, v, _) = e.call("GET", &url, t, None).await;
    assert_eq!(v["via_chat"], true);
    assert_eq!(v["busy"], false);
    let w = waiting(&v);
    assert_eq!(
        (w.len(), w[0]["stage"].as_str()),
        (1, Some("proposal")),
        "{v}"
    );

    // "Kopiuj polecenie": the model's prompt with the answer's schema.
    let (st, p, _) = e.call("GET", &format!("{url}/chat"), t, None).await;
    assert_eq!(st, StatusCode::OK, "{p}");
    let text = p["text"].as_str().unwrap();
    assert!(
        text.contains("Inwokacja") && text.contains("## Odpowiedź"),
        "{text}"
    );
    assert_eq!(p["pack"], false);
    // "Asystent zada najpierw pytania": the chat asks them in the conversation.
    assert!(text.contains("zadaj mi najpierw do trzech"), "{text}");

    // "Wklej odpowiedź": text that is not the answer is told apart from a cut answer.
    let paste = |text: String| json!({ "text": text });
    let (st, r, _) = e
        .call(
            "POST",
            &format!("{url}/chat"),
            t,
            Some(paste("Nie wiem.".into())),
        )
        .await;
    assert_eq!(
        (st, r["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("paste_not_json"))
    );
    let (_, r, _) = e
        .call(
            "POST",
            &format!("{url}/chat"),
            t,
            Some(paste("{\"proposals\": [{\"title\": \"A".into())),
        )
        .await;
    assert_eq!(r["error"], "paste_cut");

    let proposal = chat_says(llm::Hint::StudioDesign {
        topic: "Inwokacja".into(),
        duration: 45,
        variants: 1,
        tweak: None,
    })
    .await;
    let answer = format!("Oto propozycja lekcji:\n```json\n{proposal:#}\n```\nPowodzenia!");
    let (st, r, _) = e
        .call("POST", &format!("{url}/chat"), t, Some(paste(answer)))
        .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["taken"], json!(["proposal"]));
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, t, None).await;
    assert!(
        v["proposal"].is_object() || !v["variants"].as_array().unwrap().is_empty(),
        "{v}"
    );
    assert!(waiting(&v).is_empty());

    // All materials in one prompt; the answer gives all but one, and one does not pass.
    let (_, v, _) = e.call("POST", &format!("{url}/approve"), t, None).await;
    e.drain().await;
    let (_, v2, _) = e.call("GET", &url, t, None).await;
    let kinds: Vec<String> = waiting(&v2)
        .iter()
        .map(|j| j["kind"].as_str().unwrap().to_string())
        .collect();
    assert!(kinds.len() >= 3, "{v} {v2}");
    let (_, p, _) = e.call("GET", &format!("{url}/chat"), t, None).await;
    assert_eq!(p["pack"], true);
    assert_eq!(p["jobs"].as_array().unwrap().len(), kinds.len());
    assert!(
        p["text"]
            .as_str()
            .unwrap()
            .contains(&format!("### {}", kinds[0]))
    );

    let (last, broken) = (kinds.last().unwrap().clone(), kinds[0].clone());
    let mut pack = serde_json::Map::new();
    for k in &kinds[..kinds.len() - 1] {
        let part = if *k == broken {
            json!({ "title": "Za mało" })
        } else {
            chat_says(material(k)).await
        };
        pack.insert(k.clone(), part);
    }
    let answer = format!("```json\n{}\n```", Value::Object(pack));
    let (st, r, _) = e
        .call("POST", &format!("{url}/chat"), t, Some(paste(answer)))
        .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["missing"], json!([last]));
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, t, None).await;
    assert_eq!(
        v["materials"].as_array().unwrap().len(),
        kinds.len() - 2,
        "{v}"
    );
    let w = waiting(&v);
    let refused = w.iter().find(|j| j["kind"] == broken.as_str()).unwrap();
    assert!(
        !refused["chat_error"]
            .as_str()
            .unwrap_or_default()
            .is_empty(),
        "{refused}"
    );
    assert!(
        w.iter()
            .any(|j| j["kind"] == last.as_str() && j["chat_error"].is_null())
    );

    // One material on its own ("Wklej" at that material).
    let job = w.iter().find(|j| j["kind"] == last.as_str()).unwrap()["id"].clone();
    let body = json!({ "text": chat_says(material(&last)).await.to_string(), "job": job });
    let (st, r, _) = e.call("POST", &format!("{url}/chat"), t, Some(body)).await;
    assert_eq!((st, r["taken"].clone()), (StatusCode::OK, json!([last])));
    e.drain().await;

    // Back to the AI assistant: the last waiting material is made by the model.
    let (st, v, _) = e
        .call(
            "POST",
            &format!("{url}/chat/mode"),
            t,
            Some(json!({ "chat": false })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, t, None).await;
    assert_eq!(v["status"], "materials_ready", "{v}");
    assert!(waiting(&v).is_empty());
    let (_, r, _) = e
        .call("POST", &format!("{url}/chat"), t, Some(paste("{}".into())))
        .await;
    assert_eq!(r["error"], "chat_not_waiting");

    // Another teacher sees nothing of it.
    let (other, _) = e.polish_class("ch2").await;
    let (st, _, _) = e
        .call("GET", &format!("{url}/chat"), Some(&other), None)
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_the_chat_as_the_teachers_assistant() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("ch3").await;
    let t = Some(teacher.as_str());
    let (st, r, _) = e
        .call(
            "PUT",
            "/api/ai/own",
            t,
            Some(json!({ "provider": "chat", "model": "" })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    let (_, ai, _) = e.call("GET", "/api/ai", t, None).await;
    assert_eq!(ai["effective"], "chat");
    assert_eq!(ai["own"]["key_hint"], "", "no key for the chat");
    let (st, _, _) = e
        .call(
            "POST",
            "/api/ai/check",
            t,
            Some(json!({ "provider": "chat", "key": "x" })),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Every lesson goes to the chat, the proposal straight away (no questions round).
    let body = json!({ "class_id": class_id, "topic": "Inwokacja", "duration": 45,
        "start_mode": "own_idea", "knowledge_level": "new", "sources_mode": "suggest",
        "questions": true });
    let (_, v, _) = e.call("POST", "/api/studio/designs", t, Some(body)).await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, t, None).await;
    assert_eq!(v["via_chat"], true);
    let w = waiting(&v);
    assert_eq!(
        (w.len(), w[0]["stage"].as_str()),
        (1, Some("proposal")),
        "{v}"
    );
}

#[tokio::test]
async fn test_a_saved_bielik_follows_a_kit_switched_to_the_chat() {
    // Saved while the kit ran Bielik; then "Zmień asystenta AI" restarts it for the chat.
    let mut e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("ch4").await;
    let t = Some(teacher.as_str());
    let body = json!({ "provider": "local", "model": "" });
    let (st, r, _) = e.call("PUT", "/api/ai/own", t, Some(body)).await;
    assert_eq!(st, StatusCode::OK, "{r}");
    let mut config = (*e.state.config).clone();
    config.kit = true;
    config.kit_ai = "chat".into();
    e.state.config = std::sync::Arc::new(config);
    e.router = api::router(e.state.clone());

    let (_, ai, _) = e.call("GET", "/api/ai", t, None).await;
    assert_eq!(ai["effective"], "chat", "{ai}");
    let body = json!({ "class_id": class_id, "topic": "Inwokacja", "duration": 45,
        "start_mode": "own_idea", "knowledge_level": "new", "sources_mode": "suggest",
        "questions": true });
    let (_, v, _) = e.call("POST", "/api/studio/designs", t, Some(body)).await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    let (_, v, _) = e.call("GET", &url, t, None).await;
    assert_eq!(v["via_chat"], true, "{v}");
    let w = waiting(&v);
    assert_eq!(
        (w.len(), w[0]["stage"].as_str()),
        (1, Some("proposal")),
        "{v}"
    );
}
