use super::*;
use domain::generation::{ClassContext, Milestone, Outline};
use domain::plan::curriculum::OfficialRequirement;
use llm::chat::Capture;
use serde_json::json;

fn unit(index: u32, lessons: u32, from_seq: u32) -> Unit {
    Unit {
        index,
        title: format!("Dział {index}"),
        lessons,
        goals: vec!["Cel".into()],
        milestone: Some(Milestone {
            kind: "test".into(),
            title: "Zaliczenie".into(),
        }),
        from_seq,
        to_seq: from_seq + lessons - 1,
        from_period: 1,
        to_period: 5,
    }
}

fn task(unit_index: u32, topics: Vec<String>, conts: Vec<bool>) -> LessonsTask {
    LessonsTask {
        context: ClassContext {
            subject: "marketing_reklama".into(),
            subject_name: None,
            school_type: "technikum".into(),
            study_form: "dzienna".into(),
            grade: 2,
            qualification: Some("pgf08".into()),
            profile: None,
            school_year: "2026/2027".into(),
            graduating: false,
            first_date: chrono::NaiveDate::from_ymd_opt(2026, 9, 2).unwrap(),
            last_date: chrono::NaiveDate::from_ymd_opt(2027, 6, 23).unwrap(),
            slot_periods: (1..=40).collect(),
            period_kind: "week".into(),
            profile_kind: None,
            extended: false,
            homework: false,
            podstawa: vec![OfficialRequirement {
                code: "PGF.08.3.6".into(),
                text: "opracowuje plan kampanii reklamowej".into(),
                optional: None,
            }],
            podstawa_sections: vec![],
            podstawa_readings: vec![],
            podstawa_this_year: false,
        },
        prompt: "Plan".into(),
        outline: Outline {
            summary: "S".into(),
            units: vec![unit(1, 3, 1), unit(2, 2, 4)],
        },
        unit_index,
        topics,
        conts,
    }
}

fn lesson(topic: &str, continues: bool) -> serde_json::Value {
    json!({ "continues": continues, "topic": topic, "objectives": ["Uczeń planuje kampanię."],
        "steps": [{ "minutes": 10, "what": "Wstęp" }, { "minutes": 35, "what": "Praca w grupach" }],
        "homework": null, "reading": null, "culture_refs": [],
        "requirements": [{ "code": "PGF.08.3.6", "text": "opracowuje plan kampanii reklamowej", "stage": "introduce" }] })
}

#[tokio::test]
async fn test_one_dzial_is_one_prompt_with_the_requirements_inline() {
    let c = Capture::default();
    let _ = run_lessons_chat(&Provider::Capture(c.clone()), &task(1, vec![], vec![])).await;
    let req = c.take().unwrap();
    // The whole dział, the podstawa listed and the codes asked for in the same answer.
    assert!(
        req.user
            .contains("Rozpisz dział 1 \"Dział 1\" na dokładnie 3 lekcji"),
        "{}",
        req.user
    );
    assert!(req.user.contains("-> 1. Dział 1"));
    assert!(
        req.user
            .contains("PGF.08.3.6: opracowuje plan kampanii reklamowej")
    );
    assert!(req.user.contains("W polu requirements podaj"));
    assert!(req.user.contains("Ostatnia lekcja działu: Zaliczenie"));
    assert_eq!(req.schema["properties"]["lessons"]["minItems"], 3);
    assert!(req.schema["properties"]["lessons"]["items"]["properties"]["requirements"].is_object());
}

#[tokio::test]
async fn test_the_pasted_dzial_is_checked_and_keeps_the_teachers_topics() {
    let topics = vec![
        "Kampania".to_string(),
        "Kampania".to_string(),
        "Test".to_string(),
    ];
    let t = task(1, topics.clone(), vec![false, true, false]);
    let answer = json!({ "lessons": [lesson("A", false), lesson("B", false), lesson("C", true)] });
    let r = run_lessons_chat(&Provider::Pasted(answer.to_string()), &t)
        .await
        .unwrap();
    let got: Vec<(&str, bool)> = r
        .lessons
        .iter()
        .map(|l| (l.topic.as_str(), l.continues))
        .collect();
    assert_eq!(
        got,
        [("Kampania", false), ("Kampania", true), ("Test", false)]
    );
    assert_eq!(
        r.lessons[0].requirements[0].code.as_deref(),
        Some("PGF.08.3.6")
    );
    assert!(r.lessons[0].activities.contains("Praca w grupach"));
    // Another number of lessons is refused, with the reason for the chat.
    let short = json!({ "lessons": [lesson("A", false)] });
    match run_lessons_chat(&Provider::Pasted(short.to_string()), &t).await {
        Err(PipelineError::Invalid(why)) => assert!(
            why.contains("dział 1 ma 3 lekcji, a odpowiedź ma 1"),
            "{why}"
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn test_all_waiting_dzialy_in_one_prompt() {
    let req = pack_request(&[task(1, vec![], vec![]), task(2, vec![], vec![])]).unwrap();
    assert_eq!(req.schema["required"], json!(["dzial_1", "dzial_2"]));
    assert_eq!(
        req.schema["properties"]["dzial_2"]["properties"]["lessons"]["maxItems"],
        2
    );
    assert!(req.user.contains("### dzial_1") && req.user.contains("### dzial_2"));
    assert!(req.user.contains("-> 1. Dział 1") && req.user.contains("-> 2. Dział 2"));
    assert!(pack_request(&[]).is_none());
}
