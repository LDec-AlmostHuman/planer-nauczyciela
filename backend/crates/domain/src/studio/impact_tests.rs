use super::*;
use serde_json::json;

fn all() -> Vec<(String, Value)> {
    vec![
        (
            "worksheet".into(),
            json!({ "title": "K", "tasks": [
            { "kind": "guided", "instruction": "Reklama dotarła do 1000 odbiorców. Ilu kliknęło przy 3%?", "answer": "30", "lines": 3 },
            { "kind": "independent", "instruction": "Inne zadanie", "answer": "x", "lines": 3 }] }),
        ),
        (
            "presentation".into(),
            json!({ "slides": [
            { "title": "Zasięg", "bullets": ["1000 odbiorców to zasięg kampanii"], "refs": [] },
            { "title": "Ćwiczenie", "bullets": ["Zadanie z karty"], "refs": ["worksheet/tasks/0"] }] }),
        ),
        (
            "scenario".into(),
            json!({ "objectives": [], "steps": [
            { "minutes": 10, "title": "Przykład", "teacher": "Pokazuje kampanię na 1000 osób", "refs": [] },
            { "minutes": 5, "title": "Inne", "teacher": "Bez liczb 10000", "refs": [] }] }),
        ),
    ]
}

#[test]
fn test_value_change_finds_key_slide_and_scenario_and_links() {
    let a = all();
    let old = a[0].1.clone();
    let mut new = old.clone();
    new["tasks"][0]["instruction"] =
        json!("Reklama dotarła do 1500 odbiorców. Ilu kliknęło przy 3%?");
    let found = detect("worksheet", &old, &new, &a);
    let targets: Vec<(String, String, String)> = found
        .iter()
        .map(|i| {
            (
                i.target.kind.clone(),
                i.target.path.clone(),
                i.reason.clone(),
            )
        })
        .collect();
    assert!(targets.contains(&("presentation".into(), "/slides/0".into(), "value".into())));
    assert!(targets.contains(&("scenario".into(), "/steps/0".into(), "value".into())));
    assert!(targets.contains(&("presentation".into(), "/slides/1".into(), "linked".into())));
    assert!(
        !targets.iter().any(|t| t.1 == "/steps/1"),
        "10000 is not 1000"
    );
    let v = found.iter().find(|i| i.target.path == "/slides/0").unwrap();
    assert_eq!(
        (v.token.as_deref(), v.replacement.as_deref()),
        (Some("1000"), Some("1500"))
    );
}

#[test]
fn test_unchanged_material_has_no_impacts() {
    let a = all();
    assert!(detect("worksheet", &a[0].1, &a[0].1, &a).is_empty());
}
