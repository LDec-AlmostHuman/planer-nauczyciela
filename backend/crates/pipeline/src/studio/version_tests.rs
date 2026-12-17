//! A pupil's version: what the prompt asks for each zalecenie, the counts held by the schema, the
//! answer's checks and the chat's pack of several pupils.

use super::*;
use domain::adapt::profile::{Choices, NEEDS};
use domain::adapt::version::PackPupil;
use llm::chat::Capture;

fn lesson() -> VersionLesson {
    VersionLesson {
        subject: "Język polski".into(),
        class: "liceum ogólnokształcące, klasa 4".into(),
        stage: "Uczniowie: ok. 18-19 lat.\n".into(),
        topic: "Inwokacja".into(),
    }
}

fn tasks(n: usize) -> Value {
    let one = json!({ "kind": "independent", "instruction": "Wypisz epitety.", "steps": [], "hints": [],
        "answer": "święta", "lines": 3, "part": "A", "minutes": 4, "points": 2 });
    json!({ "title": "Karta pracy", "tasks": vec![one; n] })
}

fn note(sections: usize) -> Value {
    let one = json!({ "title": "Utwór", "text": "Pierwsze zdanie. Drugie zdanie. Trzecie zdanie.", "points": [] });
    json!({ "title": "Notatka", "sections": vec![one; sections], "terms": [], "remember": ["R"] })
}

fn task(kind: &str, source: Value, needs: &[&str]) -> VersionTask {
    VersionTask {
        lesson: lesson(),
        kind: kind.into(),
        source,
        pupil: VersionNeeds {
            needs: needs.iter().map(ToString::to_string).collect(),
            note: "lubi przykłady ze sportu".into(),
            choices: Some(Choices {
                plain: true,
                ..Choices::default()
            }),
        },
    }
}

#[test]
fn test_every_need_is_said_except_the_print_size() {
    for code in NEEDS.iter().map(|n| n.code) {
        assert_eq!(need(code).is_empty(), code == "large_print", "{code}");
    }
    let t = task(
        "worksheet",
        tasks(10),
        &["step_by_step", "fewer_tasks", "large_print"],
    );
    let p = user(&t);
    assert!(p.contains("polecenia krok po kroku"), "{p}");
    assert!(p.contains("liczba zadań: od 3 do 5"), "{p}");
    assert!(p.contains("lubi przykłady ze sportu"));
    assert!(p.contains("uczeń sam wybrał: prosty język\n"), "{p}");
    // The class's material comes before what is the pupil's, for the next pupil's prompt cache.
    assert!(p.find("Materiał dla całej klasy").unwrap() < p.find("Zalecenia nauczyciela").unwrap());
}

#[test]
fn test_the_schema_holds_the_counts_of_this_pupil() {
    let s = |kind: &str, source: &Value, needs: &[&str]| {
        schema(kind, source, &task(kind, source.clone(), needs).pupil)["properties"].clone()
    };
    let w = s("worksheet", &tasks(10), &["fewer_tasks"]);
    assert_eq!(
        (&w["tasks"]["minItems"], &w["tasks"]["maxItems"]),
        (&json!(3), &json!(5))
    );
    let w = s("worksheet", &tasks(10), &[]);
    assert_eq!(w["tasks"]["minItems"], 10);
    let n = s("note", &note(6), &["shorter_texts"]);
    assert_eq!(
        (&n["sections"]["minItems"], &n["sections"]["maxItems"]),
        (&json!(3), &json!(6))
    );
    assert_eq!(
        n["sections"]["items"]["properties"]["text"]["maxLength"],
        1000
    );
}

#[tokio::test]
async fn test_the_mock_makes_a_version_of_every_kind() {
    let p = Provider::Mock;
    for (kind, source) in [("worksheet", tasks(8)), ("note", note(6))] {
        let t = task(kind, source.clone(), &["shorter_texts", "fewer_tasks"]);
        let r = run_version(&p, &t).await.unwrap();
        assert_ne!(r.content, source, "{kind}");
    }
}

#[tokio::test]
async fn test_the_class_material_sent_back_is_refused() {
    let t = task("worksheet", tasks(4), &["plain_language"]);
    let p = Provider::Pasted(tasks(4).to_string());
    assert!(run_version(&p, &t).await.is_err());
    let p = Provider::Pasted(tasks(1).to_string());
    assert!(run_version(&p, &t).await.is_err(), "too few tasks");
}

#[tokio::test]
async fn test_one_prompt_for_several_pupils_without_their_numbers() {
    let c = Capture::default();
    let t = task("note", note(3), &["plain_language"]);
    let _ = run_version(&Provider::Capture(c.clone()), &t).await;
    assert!(c.take().unwrap().user.contains("prosty język"));
    let pack = VersionPack {
        lesson: lesson(),
        study: json!([{ "kind": "note", "content": note(3) }, { "kind": "worksheet", "content": tasks(6) }]),
        pupils: ["wersja_aa", "wersja_bb"]
            .iter()
            .map(|c| PackPupil {
                code: c.to_string(),
                pupil: t.pupil.clone(),
            })
            .collect(),
    };
    let r = version_pack(&pack).unwrap();
    assert_eq!(r.schema["required"], json!(["wersja_aa", "wersja_bb"]));
    assert_eq!(
        r.schema["$defs"]["wersja"]["required"],
        json!(["note", "worksheet"])
    );
    assert_eq!(r.user.matches("Materiał dla całej klasy").count(), 2);
    assert!(r.user.contains("### wersja_bb"));
    assert!(
        version_pack(&VersionPack {
            pupils: vec![],
            ..pack
        })
        .is_none()
    );
}
