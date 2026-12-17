//! A homework's tasks for one pupil: what the prompt asks, the mock's answer, refused answers and
//! the chat's pack.

use super::*;
use domain::adapt::task_version::{PackGroup, PackTaker};
use domain::adapt::version::{PackPupil, VersionLesson};

fn lesson() -> VersionLesson {
    VersionLesson {
        subject: "Język polski".into(),
        class: "liceum ogólnokształcące, klasa 4".into(),
        stage: String::new(),
        topic: "Sprawdzian: romantyzm".into(),
    }
}

fn source() -> Value {
    json!({ "test": true, "tasks": [
        { "n": 1, "kind": "choice", "instruction": "Kto napisał „Dziady”?", "options": ["Adam Mickiewicz", "Juliusz Słowacki"],
          "steps": [], "hints": [], "answer": "a) Adam Mickiewicz" },
        { "n": 2, "kind": "open", "instruction": "Opisz bohatera romantycznego. Podaj dwa przykłady.", "options": [],
          "steps": [], "hints": [], "answer": "Buntownik, samotnik." } ] })
}

fn needs(codes: &[&str]) -> VersionNeeds {
    VersionNeeds {
        needs: codes.iter().map(ToString::to_string).collect(),
        ..VersionNeeds::default()
    }
}

fn task(codes: &[&str]) -> VersionTask {
    VersionTask {
        lesson: lesson(),
        kind: KIND.into(),
        source: source(),
        pupil: needs(codes),
    }
}

#[tokio::test]
async fn test_the_mock_rewords_every_task_and_gives_a_test_no_hints() {
    let t = task(&["step_by_step", "fewer_tasks", "more_time"]);
    let r = super::super::run_version(&Provider::Mock, &t)
        .await
        .unwrap();
    let own = of_content(&r.content);
    assert_eq!(own.iter().map(|o| o.n).collect::<Vec<_>>(), [1, 2]);
    assert!(own.iter().all(|o| o.steps.len() >= 2 && o.hints.is_empty()));
    assert!(
        r.content["tasks"][0]["points"].is_null(),
        "the points are the teacher's"
    );
}

#[tokio::test]
async fn test_a_pasted_answer_is_checked_task_by_task() {
    let t = task(&["plain_language"]);
    let answer = |steps: Value| {
        json!({ "tasks": [
            { "n": 2, "instruction": "Jaki jest bohater romantyczny? Podaj dwa przykłady.", "steps": [], "hints": ["x"] },
            { "n": 1, "instruction": "Kto jest autorem „Dziady”?", "steps": steps, "hints": [] },
        ] })
        .to_string()
    };
    let good = Provider::Pasted(answer(json!(["1. Przeczytaj oba nazwiska."])));
    let r = run(&good, &t).await.unwrap();
    let own = of_content(&r.content);
    assert_eq!(own[0].steps, ["Przeczytaj oba nazwiska."]);
    assert!(own[1].hints.is_empty(), "no hints in a test");
    let bad = Provider::Pasted(answer(json!(["Wybierz: Adam Mickiewicz."])));
    let e = run(&bad, &t).await.unwrap_err().to_string();
    assert!(e.contains("zadanie 1"), "{e}");
}

#[test]
fn test_the_prompt_keeps_every_task_and_asks_for_short_steps() {
    let asked = rules(true, true, &needs(&["fewer_tasks"]));
    assert!(asked.contains("Zadań nie ubywa") && asked.contains("zawsze pusta lista"));
    assert!(asked.contains("options") && !rules(true, false, &needs(&[])).contains("options"));
    let p = needs(&["step_by_step"]);
    let s = schema(&source(), &p);
    assert_eq!(s["properties"]["tasks"]["minItems"], 2);
    let one = &s["properties"]["tasks"]["items"]["properties"];
    assert_eq!(
        (&one["steps"]["minItems"], &one["hints"]["maxItems"]),
        (&json!(2), &json!(0))
    );
    assert!(!pupil(&for_text(&needs(&["fewer_tasks", "more_time"]))).contains("zadani"));
}

#[test]
fn test_one_prompt_for_several_pupils_of_two_groups() {
    let group = |name: &str| PackGroup {
        name: name.into(),
        source: source(),
    };
    let who = |code: &str, group: &str, codes: &[&str]| PackTaker {
        who: PackPupil {
            code: code.into(),
            pupil: needs(codes),
        },
        group: group.into(),
    };
    let pack = TasksPack {
        lesson: lesson(),
        groups: vec![group("A"), group("B")],
        pupils: vec![
            who("wersja_1", "A", &["plain_language"]),
            who("wersja_2", "B", &["shorter_texts"]),
            who("wersja_3", "A", &["step_by_step"]),
        ],
    };
    let r = tasks_pack(&pack).unwrap();
    assert!(r.user.contains("### wersja_2 - grupa B") && r.user.contains("grupa B (JSON)"));
    assert_eq!(
        r.schema["$defs"].as_object().unwrap().len(),
        2,
        "two shapes for three pupils"
    );
    assert!(
        tasks_pack(&TasksPack {
            pupils: vec![],
            ..pack
        })
        .is_none()
    );
}
