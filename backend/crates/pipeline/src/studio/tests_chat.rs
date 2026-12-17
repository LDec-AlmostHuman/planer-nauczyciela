//! Phase 22: the teacher's own chat gets the model's prompt, and a pasted answer is handled
//! exactly like a model's.

use super::tests::{ctx, input};
use super::*;
use domain::studio::*;
use llm::Provider;
use llm::chat::Capture;

async fn task(kind: &str) -> MaterialTask {
    let d = run_design(
        &Provider::Mock,
        &DesignTask {
            context: ctx(),
            input: input(45, vec![]),
            sources: vec![],
            variants: 1,
            tweak: None,
        },
    )
    .await
    .unwrap();
    MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: d.proposals[0].clone(),
        sources: vec![],
        kind: kind.into(),
        related: vec![],
        revision: None,
    }
}

#[tokio::test]
async fn test_the_captured_prompt_is_the_models() {
    let t = task("examples").await;
    let c = Capture::default();
    let r = run_material(&Provider::Capture(c.clone()), &t).await;
    assert!(r.is_err(), "capturing stops the pipeline");
    let req = c.take().expect("the request was captured");
    assert_eq!(req.user, material::user(&t));
    assert_eq!(req.schema, schemas::material("examples"));
}

#[tokio::test]
async fn test_a_pasted_answer_is_handled_like_the_models() {
    let t = task("worksheet").await;
    let by_model = run_material(&Provider::Mock, &t).await.unwrap();
    let text = format!(
        "Oto karta pracy:\n```json\n{}\n```",
        serde_json::to_string_pretty(&by_model.content).unwrap()
    );
    let pasted = run_material(&Provider::Pasted(text), &t).await.unwrap();
    assert_eq!(pasted.content, by_model.content);
    assert_eq!(pasted.usage.output_tokens, 0);
    let bad = run_material(&Provider::Pasted("{\"title\": \"K\"}".into()), &t).await;
    assert!(
        matches!(bad, Err(crate::PipelineError::Invalid(ref e)) if e.contains("tasks")),
        "{bad:?}"
    );
}

#[tokio::test]
async fn test_the_pack_prompt_says_the_brief_once_and_each_material() {
    let tasks = vec![
        task("note").await,
        task("examples").await,
        task("adapted").await,
    ];
    let req = pack_request(&tasks).unwrap();
    assert_eq!(
        req.user.matches("Zatwierdzona propozycja lekcji").count(),
        1
    );
    for t in &tasks {
        assert!(req.user.contains(&material::part(t)), "{}", t.kind);
    }
    assert_eq!(
        req.schema["required"],
        serde_json::json!(["note", "examples", "adapted"])
    );
    assert_eq!(
        req.schema["properties"]["examples"],
        schemas::material("examples")
    );
    assert!(pack_request(&[]).is_none());
    let text = chat_text(&req, true, false);
    assert!(text.starts_with(prompts::SYSTEM));
    assert!(text.contains("\"case_study\""), "the schema is in the text");
    assert!(text.contains("tylko te, które zmieścisz w całości"));
    assert!(!chat_text(&req, false, false).contains("zmieścisz"));
    assert!(chat_text(&req, false, true).contains("zadaj mi najpierw do trzech"));
    // A full pack prompt stays a size a chat takes in one message.
    let all = tasks_of(&MATERIAL_KINDS).await;
    let full = chat_text(&pack_request(&all).unwrap(), true, false);
    assert!(full.len() < 100_000, "{} bytes", full.len());
}

async fn tasks_of(kinds: &[&str]) -> Vec<MaterialTask> {
    let mut out = Vec::new();
    for k in kinds {
        out.push(task(k).await);
    }
    out
}
