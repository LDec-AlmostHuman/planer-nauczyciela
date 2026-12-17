//! Phase 25 B6 (2026-12-12): the requirements of a dział's lessons as they are.

use super::*;
use domain::generation::{ClassContext, Milestone, Outline};
use llm::chat::Capture;
use serde_json::json;

fn unit(index: u32, lessons: u32, from_seq: u32) -> Unit {
    Unit {
        index,
        title: format!("Dział {index}"),
        lessons,
        goals: vec!["Cel działu".into()],
        milestone: Some(Milestone {
            kind: "test".into(),
            title: "Sprawdzian".into(),
        }),
        from_seq,
        to_seq: from_seq + lessons - 1,
        from_period: 1,
        to_period: 5,
    }
}

fn req(code: &str, text: &str) -> OfficialRequirement {
    OfficialRequirement {
        code: code.into(),
        text: text.into(),
        optional: None,
    }
}

fn lesson(topic: &str) -> LessonDraft {
    LessonDraft {
        topic: topic.into(),
        objectives: vec![format!("Uczeń: {topic}")],
        activities: "10 min - wstęp\n35 min - praca".into(),
        homework: Some("Zadanie".into()),
        reading: None,
        requirements: vec![],
        culture_refs: vec!["Film".into()],
        continues: false,
    }
}

fn task(unit_index: u32, topics: &[&str]) -> RequirementsTask {
    RequirementsTask {
        context: ClassContext {
            subject: "edukacja_wczesnoszkolna".into(),
            subject_name: None,
            school_type: "sp".into(),
            study_form: "dzienna".into(),
            grade: 2,
            qualification: None,
            profile: None,
            school_year: "2027/2028".into(),
            graduating: false,
            first_date: chrono::NaiveDate::from_ymd_opt(2027, 9, 1).unwrap(),
            last_date: chrono::NaiveDate::from_ymd_opt(2028, 6, 23).unwrap(),
            slot_periods: (1..=40).collect(),
            period_kind: "week".into(),
            profile_kind: None,
            extended: false,
            homework: true,
            podstawa: vec![
                req("1.3.a", "rozpoznaje litery alfabetu;"),
                req("5.1.a", "dodaje w zakresie 10;"),
                req("8.1.a", "tworzy prace plastyczne;"),
            ],
            podstawa_sections: vec![],
            podstawa_readings: vec![],
            podstawa_this_year: false,
        },
        outline: Outline {
            summary: "S".into(),
            units: vec![unit(1, 3, 1), unit(2, 2, 4)],
        },
        unit_index,
        lessons: topics.iter().map(|t| lesson(t)).collect(),
    }
}

#[tokio::test]
async fn test_the_model_tags_the_lessons_and_changes_nothing_else() {
    let t = task(1, &["Litera j", "Dodawanie", "Sprawdzian"]);
    let r = run_requirements(&Provider::Mock, &t).await.unwrap();
    assert_eq!(r.lessons.len(), 3);
    for (got, was) in r.lessons.iter().zip(&t.lessons) {
        assert!(!got.requirements.is_empty(), "{:?}", got.topic);
        assert!(got.requirements.iter().all(|q| {
            t.context
                .podstawa
                .iter()
                .any(|o| Some(&o.code) == q.code.as_ref())
        }));
        let mut same = got.clone();
        same.requirements.clear();
        assert_eq!(&same, was);
    }
    // Without a podstawa nothing is asked and nothing changes.
    let mut none = t.clone();
    none.context.podstawa.clear();
    let r = run_requirements(&Provider::Mock, &none).await.unwrap();
    assert_eq!(r.lessons, none.lessons);
    assert_eq!(r.usage, Usage::default());
}

#[tokio::test]
async fn test_the_chat_gets_the_lessons_and_answers_codes() {
    let t = task(1, &["Litera j", "Dodawanie", "Sprawdzian"]);
    let c = Capture::default();
    let _ = run_requirements_chat(&Provider::Capture(c.clone()), &t).await;
    let r = c.take().unwrap();
    assert!(r.user.contains("1.3.a"), "the podstawa is listed");
    assert!(r.user.contains("Dział 1. Dział 1\nCele działu: Cel działu\nLekcje (3):\n1. Litera j - cele: Uczeń: Litera j"), "{}", r.user);
    assert!(r.user.contains("nie zmieniaj ich"));
    assert!(r.user.contains("(np. 1.3.a)"));
    assert_eq!(r.schema["properties"]["lessons"]["minItems"], 3);

    // Codes or tag objects; unknown, repeated and a fourth code are dropped; the stages come from
    // the order and the test lesson checks what the dział worked on.
    let answer = json!({ "lessons": [
        { "requirements": ["1.3.a", "X.9", "1.3.a"] },
        { "requirements": [{ "code": "5.1.a", "text": "…", "stage": "check" }, "1.3.a"] },
        { "requirements": ["8.1.a", "5.1.a", "1.3.a", "5.1.a"] }
    ]});
    let r = run_requirements_chat(&Provider::Pasted(answer.to_string()), &t)
        .await
        .unwrap();
    let got = |i: usize| -> Vec<(String, String)> {
        r.lessons[i]
            .requirements
            .iter()
            .map(|q| (q.code.clone().unwrap(), q.stage.clone()))
            .collect()
    };
    assert_eq!(got(0), [("1.3.a".into(), "introduce".into())]);
    assert_eq!(
        got(1),
        [
            ("5.1.a".into(), "introduce".into()),
            ("1.3.a".into(), "practice".into())
        ]
    );
    assert!(got(2).iter().all(|(_, s)| s == "check"), "{:?}", got(2));
    assert_eq!(r.lessons[1].requirements[0].text, "dodaje w zakresie 10;");
    assert_eq!(r.lessons[0].homework.as_deref(), Some("Zadanie"));

    // Another number of lessons is refused with the reason for the chat.
    let short = json!({ "lessons": [{ "requirements": [] }] });
    let e = run_requirements_chat(&Provider::Pasted(short.to_string()), &t)
        .await
        .unwrap_err();
    assert!(format!("{e:?}").contains("dział 1 ma 3 lekcji"), "{e:?}");
}

#[test]
fn test_every_waiting_dzial_in_one_prompt() {
    let tasks = [
        task(1, &["Litera j", "Dodawanie", "Sprawdzian"]),
        task(2, &["Liście", "Piosenka"]),
    ];
    let r = pack_request(&tasks).unwrap();
    assert!(r.user.contains("### wymagania_1\nDział 1."), "{}", r.user);
    assert!(r.user.contains("### wymagania_2\nDział 2. Dział 2"));
    assert_eq!(r.schema["required"], json!(["wymagania_1", "wymagania_2"]));
    assert_eq!(
        r.schema["properties"]["wymagania_2"]["properties"]["lessons"]["maxItems"],
        2
    );
    assert!(pack_request(&[]).is_none());
}
