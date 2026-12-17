//! Phase 22: the teacher's own ChatGPT or Claude chat - the prompt a model would get, and a
//! pasted answer handled like a model's (mock provider for the model's side).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{d, setup};
use gateway::Gateway;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn post(g: &Gateway, code: Option<&str>, uri: &str, body: Value) -> (StatusCode, Value) {
    let mut b = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(c) = code {
        b = b.header("x-licence-code", c);
    }
    let res = gateway::router(g.clone())
        .oneshot(b.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let st = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn design() -> Value {
    json!({
        "context": { "subject": "polski", "school_type": "lo", "grade": 4 },
        "input": { "topic": "Inwokacja", "duration": 45, "start_mode": "own_idea",
            "knowledge_level": "new", "sources_mode": "suggest" },
        "variants": 1
    })
}

#[tokio::test]
async fn test_prompt_and_paste_of_a_studio_material() {
    let (g, code, _) = setup(d(2026, 10, 1));
    let c = Some(code.as_str());
    let (st, prop) = post(&g, c, "/v1/tasks/studio-design", design()).await;
    assert_eq!(st, StatusCode::OK, "{prop}");
    let mut task = design();
    task["proposal"] = prop["proposals"][0].clone();
    task["kind"] = json!("examples");

    // The prompt a model would get, for the teacher to copy.
    let (st, p) = post(&g, c, "/v1/prompts/studio-material", task.clone()).await;
    assert_eq!(st, StatusCode::OK, "{p}");
    assert!(
        p["user"]
            .as_str()
            .unwrap()
            .contains("Przygotuj materiał: examples")
    );
    assert!(p["schema"]["properties"]["case_study"].is_object());
    assert!(!p["system"].as_str().unwrap().is_empty());

    // The model's answer, pasted back from the chat with text around it.
    let (_, model) = post(&g, c, "/v1/tasks/studio-material", task.clone()).await;
    let answer = format!("Proszę:\n```json\n{}\n```", model["content"]);
    let (st, r) = post(
        &g,
        c,
        "/v1/paste/studio-material",
        json!({ "task": task, "answer": answer }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["content"], model["content"]);
    assert_eq!(r["usage"]["output_tokens"], 0);

    // A pasted answer that is not the material: the reason, for the teacher.
    let (st, r) = post(
        &g,
        c,
        "/v1/paste/studio-material",
        json!({ "task": task, "answer": "{\"title\": \"P\"}" }),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r["error"], "paste_invalid");
    assert!(r["detail"].as_str().unwrap().contains("examples"), "{r}");

    // The pack: the brief once, a field per material.
    let mut note = task.clone();
    note["kind"] = json!("note");
    let (st, p) = post(
        &g,
        c,
        "/v1/prompts/studio-pack",
        json!({ "tasks": [note, task] }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{p}");
    assert_eq!(p["schema"]["required"], json!(["note", "examples"]));

    // Licence as for every task.
    let (st, _) = post(&g, None, "/v1/prompts/studio-design", design()).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_the_year_plan_by_the_chat() {
    // Phase 22 (B5): the outline and the lessons of a dział - prompt and pasted answer.
    let (g, code, _) = setup(d(2026, 10, 1));
    let c = Some(code.as_str());
    let task: Value = serde_json::from_str(&common::task()).unwrap();
    let (st, p) = post(&g, c, "/v1/prompts/outline", task.clone()).await;
    assert_eq!(st, StatusCode::OK, "{p}");
    assert!(p["schema"]["properties"]["units"].is_object());
    assert!(
        p["text"]
            .as_str()
            .unwrap()
            .contains("Odpowiedz wyłącznie jednym obiektem JSON")
    );
    let (_, model) = post(&g, c, "/v1/tasks/outline", task.clone()).await;
    let raw = json!({ "summary": model["outline"]["summary"],
        "units": model["outline"]["units"].as_array().unwrap().iter().map(|u| json!({
            "title": u["title"], "lessons": u["lessons"], "goals": u["goals"], "milestone": u["milestone"] })).collect::<Vec<_>>() });
    let (st, r) = post(
        &g,
        c,
        "/v1/paste/outline",
        json!({ "task": task, "answer": raw.to_string() }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["outline"]["units"], model["outline"]["units"]);

    // The lessons of dział 1: one prompt for the whole dział; all działy in one prompt.
    let outline = model["outline"].clone();
    let lessons = |i: u64| {
        json!({ "context": task["context"], "prompt": task["prompt"],
        "outline": outline, "unit_index": i })
    };
    let (st, p) = post(&g, c, "/v1/prompts/lessons", lessons(1)).await;
    assert_eq!(st, StatusCode::OK, "{p}");
    let n = outline["units"][0]["lessons"].as_u64().unwrap();
    assert_eq!(p["schema"]["properties"]["lessons"]["minItems"], n);
    let (st, pack) = post(
        &g,
        c,
        "/v1/prompts/lessons-pack",
        json!({ "tasks": [lessons(1), lessons(2)] }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{pack}");
    assert_eq!(pack["schema"]["required"], json!(["dzial_1", "dzial_2"]));
    assert!(
        pack["text"]
            .as_str()
            .unwrap()
            .contains("wszystkie działy nie zmieszczą się")
    );
    let one = |k: u64| {
        json!({ "continues": false, "topic": format!("Temat {k}"), "objectives": ["Uczeń wyjaśnia."],
        "steps": [{ "minutes": 45, "what": "Praca" }], "homework": null, "reading": null,
        "culture_refs": [], "requirements": [] })
    };
    let answer = json!({ "lessons": (1..=n).map(one).collect::<Vec<_>>() });
    let (st, r) = post(
        &g,
        c,
        "/v1/paste/lessons",
        json!({ "task": lessons(1), "answer": answer.to_string() }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["lessons"].as_array().unwrap().len() as u64, n);
    assert_eq!(r["lessons"][0]["topic"], "Temat 1");
    let short = json!({ "lessons": [one(1)] });
    let (st, r) = post(
        &g,
        c,
        "/v1/paste/lessons",
        json!({ "task": lessons(1), "answer": short.to_string() }),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert_eq!(r["error"], "paste_invalid");
}
