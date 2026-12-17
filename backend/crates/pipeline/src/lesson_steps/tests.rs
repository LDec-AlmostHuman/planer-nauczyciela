use super::*;

fn step(m: u32, w: &str) -> Step {
    Step {
        minutes: m,
        what: w.into(),
    }
}

#[test]
fn test_minutes_add_up_to_the_lesson() {
    assert_eq!(fit_minutes(&[10, 25, 10]), [10, 25, 10]);
    assert_eq!(fit_minutes(&[5, 10, 5]).iter().sum::<u32>(), 45);
    assert_eq!(fit_minutes(&[30, 30, 30]), [15, 15, 15]);
    assert!(fit_minutes(&[1, 1, 100]).iter().all(|m| *m >= 1));
    assert_eq!(fit_minutes(&[1, 1, 100]).iter().sum::<u32>(), 45);
}

#[test]
fn test_steps_become_one_line_each() {
    let text = join(&[
        step(5, "Powitanie, cel lekcji."),
        step(30, " Praca w parach: zestawienie źródeł danych. "),
        step(10, "Podsumowanie."),
    ]);
    assert_eq!(
        text,
        "5 min - Powitanie, cel lekcji.\n30 min - Praca w parach: zestawienie źródeł danych.\n10 min - Podsumowanie."
    );
    assert_eq!(
        join(&[step(10, " "), step(45, "Całość")]),
        "45 min - Całość"
    );
}

#[test]
fn test_schema_keeps_the_topic_first_and_requirements_only_without_podstawa() {
    let s = lesson_schema(false);
    let keys: Vec<&String> = s["properties"].as_object().unwrap().keys().collect();
    assert_eq!(keys[0], "topic");
    assert!(s["properties"].get("requirements").is_none());
    assert!(
        lesson_schema(true)["required"]
            .as_array()
            .unwrap()
            .contains(&json!("requirements"))
    );
    assert_eq!(
        lessons_schema(Some(4), false)["properties"]["lessons"]["maxItems"],
        4
    );
    assert!(llm::schema_gbnf::grammar(&lessons_schema(Some(4), false)).is_some());
    // Phase 22 (C3): in the lessons list, whether a lesson continues the topic before comes first.
    let item = &lessons_schema(Some(4), false)["properties"]["lessons"]["items"];
    let keys: Vec<&String> = item["properties"].as_object().unwrap().keys().collect();
    assert_eq!((keys[0].as_str(), keys[1].as_str()), ("continues", "topic"));
    assert_eq!(item["required"][0], "continues");
}

#[test]
fn test_raw_lesson_to_draft() {
    let raw: RawLesson = serde_json::from_value(json!({ "topic": "Dane", "objectives": ["Uczeń definiuje dane"],
        "steps": [{ "minutes": 10, "what": "A" }, { "minutes": 25, "what": "B" }, { "minutes": 10, "what": "C" }],
        "homework": null, "reading": null, "culture_refs": [] }))
    .unwrap();
    let d = raw.into_draft();
    assert_eq!(d.activities.lines().count(), 3);
    assert!(d.requirements.is_empty());
}
