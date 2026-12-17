//! 2026-12-11: unit materials in the teacher's own chat - the single prompt as it was, the pack
//! for every waiting dział, and the chat's pasted answer checked as a model's.

use super::*;
use domain::generation::{Milestone, Outline};
use llm::chat::Capture;

fn unit(index: u32) -> Unit {
    Unit {
        index,
        title: format!("Kampania {index}"),
        lessons: 2,
        goals: vec!["Cel".into()],
        milestone: Some(Milestone {
            kind: "test".into(),
            title: "Zaliczenie".into(),
        }),
        from_seq: index * 2 - 1,
        to_seq: index * 2,
        from_period: 1,
        to_period: 5,
    }
}

fn task(unit_index: u32) -> MaterialsTask {
    MaterialsTask {
        context: crate::outline::tests::ctx(6),
        prompt: "  Plan roku  ".into(),
        outline: Outline {
            summary: "S".into(),
            units: (1..=3).map(unit).collect(),
        },
        unit_index,
        topics: vec!["Cel kampanii".into(), "Budżet".into()],
    }
}

/// The prompt before the pack was added (2026-12-10), to keep the model's prompt unchanged.
fn user_before(task: &MaterialsTask, title: &str) -> String {
    let topics: Vec<String> = task
        .topics
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{}. {t}", i + 1))
        .collect();
    format!(
        "Klasa:\n{}\nPolecenie nauczyciela:\n\"\"\"\n{}\n\"\"\"\n\nDział {} \"{}\" - tematy lekcji:\n{}\n\n\
Przygotuj materiały do tego działu:\n\
- summary: zwięzłe podsumowanie dla ucznia (8-15 zdań), językiem zrozumiałym dla tej klasy;\n\
- key_terms: 5-10 kluczowych pojęć z krótkimi definicjami;\n\
- exercises: 4-8 zadań utrwalających z odpowiedziami (odpowiedzi trafią tylko do klucza nauczyciela);\n\
- requirements: plan wynikowy - wymagania konieczne (ocena dopuszczająca), podstawowe (dostateczna), \
rozszerzające (dobra), dopełniające (bardzo dobra) i wykraczające (celująca), po 2-5 punktów, \
sformułowane operacyjnie (\"Uczeń ...\");\n\
- support: materiał wyrównawczy dla uczniów mających trudności - proste wyjaśnienie, przykład \
rozwiązany krok po kroku, 3-6 pytań diagnostycznych z odpowiedziami, 4-8 zadań o rosnącej trudności \
(level 1-3) ze wskazówką i rozwiązaniem oraz plan nadrobienia zaległości.",
        prompts::class_facts(&task.context, ""),
        task.prompt.trim(),
        task.unit_index,
        title,
        topics.join("\n")
    )
}

#[test]
fn test_the_models_prompt_is_as_it_was() {
    let t = task(2);
    assert_eq!(user(&t, "Kampania 2"), user_before(&t, "Kampania 2"));
}

#[test]
fn test_every_waiting_dzial_in_one_prompt() {
    let req = pack_request(&[task(1), task(3)]).unwrap();
    assert_eq!(
        req.schema["required"],
        json!(["materialy_1", "materialy_3"])
    );
    assert_eq!(req.schema["properties"]["materialy_3"], schema());
    assert!(req.user.contains("Dział 1 \"Kampania 1\""), "{}", req.user);
    assert!(req.user.contains("Dział 3 \"Kampania 3\""));
    assert!(!req.user.contains("Dział 2 "));
    assert_eq!(req.user.matches("Polecenie nauczyciela").count(), 1);
    assert!(req.user.contains("- support: materiał wyrównawczy"));
    assert!(pack_request(&[]).is_none());
    assert!(pack_request(&[task(9)]).is_none(), "no such dział");
}

#[tokio::test]
async fn test_the_chats_answer_is_checked_as_a_models() {
    // The prompt to copy is the model's own request.
    let c = Capture::default();
    let _ = run_materials(&Provider::Capture(c.clone()), &task(2)).await;
    let req = c.take().unwrap();
    assert_eq!(req.user, user(&task(2), "Kampania 2"));

    let req = Request {
        tier: Tier::Lessons,
        system: String::new(),
        user: String::new(),
        schema: json!({}),
        max_tokens: 0,
        hint: Hint::Materials {
            unit_title: "Kampania 2".into(),
        },
    };
    let answer = Provider::Mock.complete(&req).await.unwrap().text;
    let pasted = format!("Proszę:\n```json\n{answer}\n```");
    let r = run_materials(&Provider::Pasted(pasted), &task(2))
        .await
        .unwrap();
    assert!(!r.materials.summary.is_empty());
    let empty = run_materials(&Provider::Pasted("{\"summary\": \"\"}".into()), &task(2)).await;
    assert!(matches!(empty, Err(PipelineError::Invalid(_))));
}
