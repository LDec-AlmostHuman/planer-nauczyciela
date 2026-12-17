use super::*;
use crate::studio::{Phase, Proposal};

/// No wzór chosen: the usual layouts.
static NO_STYLES: Styles = Styles::new();

fn proposal(minutes: &[u16]) -> Proposal {
    Proposal {
        title: "L".into(),
        goal: "G".into(),
        success_criteria: vec![],
        requirements: vec![],
        form: "problem".into(),
        form_reason: String::new(),
        phases: minutes
            .iter()
            .map(|m| Phase {
                name: "p".into(),
                minutes: *m,
                teacher: "t".into(),
                students: "s".into(),
                materials: vec![],
            })
            .collect(),
        adaptations: vec![],
        exercises: vec![],
        animation_script: None,
        pack_scope: vec!["worksheet".into(), "quiz".into()],
        provenance: vec![],
        culture_refs: vec![],
        readings: vec![],
        warnings: vec!["Źródła nie obejmują tematu X".into()],
    }
}

fn codes(c: &[Check]) -> Vec<&str> {
    c.iter().map(|x| x.code).collect()
}

#[test]
fn test_clean_pack_has_only_source_gap() {
    let m = vec![
        (
            "worksheet".to_string(),
            json!({ "title": "K", "tasks": [{ "kind": "guided", "instruction": "Policz 2 + 3", "answer": "2 + 3 = 5", "lines": 3 }] }),
        ),
        (
            "quiz".to_string(),
            json!({ "title": "Q", "minutes": 10, "grading": "PSO", "variants": [
            { "name": "A", "questions": [{ "text": "Wybierz", "kind": "choice", "options": ["tak", "nie"], "points": 1, "answer": "a) tak" }] },
            { "name": "B", "questions": [{ "text": "Wybierz", "kind": "choice", "options": ["tak", "nie"], "points": 1, "answer": "nie" }] }] }),
        ),
    ];
    let c = run(45, &proposal(&[20, 25]), &m, 0, &NO_STYLES);
    assert_eq!(codes(&c), vec!["source_gap"]);
}

#[test]
fn test_broken_pack_reports_each_problem() {
    let m = vec![
        (
            "worksheet".to_string(),
            json!({ "title": "K", "tasks": [{ "kind": "guided", "instruction": "1500 * 0,03 = 30", "answer": "", "lines": 3 }] }),
        ),
        (
            "presentation".to_string(),
            json!({ "slides": [{ "title": "S", "bullets": ["1","2","3","4","5","6","7"], "refs": ["quiz/variants/9/questions/0"] }] }),
        ),
        (
            "quiz".to_string(),
            json!({ "title": "Q", "minutes": 10, "grading": "", "variants": [
            { "name": "A", "questions": [{ "text": "Wybierz", "kind": "choice", "options": ["tak"], "points": 2, "answer": "" }] },
            { "name": "B", "questions": [] }] }),
        ),
    ];
    let c = run(45, &proposal(&[20, 20]), &m, 2, &NO_STYLES);
    for code in [
        "timing_proposal",
        "answer_missing",
        "calc_error",
        "slide_dense",
        "ref_broken",
        "choice_options",
        "quiz_points_unequal",
        "quiz_questions_unequal",
        "grading_missing",
        "open_impacts",
    ] {
        assert!(
            codes(&c).contains(&code),
            "{code} missing in {:?}",
            codes(&c)
        );
    }
    assert!(
        c.iter()
            .any(|x| x.code == "calc_error" && x.params["expected"] == "45")
    );
}

#[test]
fn test_animation_scenes_are_checked_by_narration() {
    let scene =
        |n: &str| json!({ "seconds": 5, "narration": n, "visual": "", "on_screen_text": "" });
    let m = vec![(
        "animation".to_string(),
        json!({ "title": "A", "scenes": [scene("Paryż, 1832"), scene("")] }),
    )];
    let c = run(45, &proposal(&[20, 25]), &m, 0, &NO_STYLES);
    let empty: Vec<_> = c
        .iter()
        .filter(|x| x.code == "empty_item")
        .map(|x| x.path.clone())
        .collect();
    assert_eq!(
        empty,
        vec![Some("/scenes/1".to_string())],
        "only the scene without narration"
    );
}

#[test]
fn test_answer_key_test_and_exit_ticket_checks() {
    // Phase 21: an answer key with nothing to take answers from is flagged, never "missing".
    let mut p = proposal(&[45]);
    p.pack_scope = vec!["answer_key".into(), "note".into()];
    let note = json!({ "title": "N", "sections": [{ "title": "", "points": [] }], "terms": [], "remember": [] });
    let c = run(45, &p, &[("note".to_string(), note)], 0, &NO_STYLES);
    assert!(codes(&c).contains(&"answer_key_empty"), "{:?}", codes(&c));
    assert!(!codes(&c).contains(&"material_missing"));
    assert!(
        codes(&c).contains(&"empty_item"),
        "a note section without a title"
    );
    // The test has the quiz's checks (no grading rule - its scale is part of its shape), and a
    // test or an exit ticket checks the requirements.
    p.pack_scope = vec!["test".into(), "exit_ticket".into()];
    p.requirements = vec![crate::studio::Requirement {
        code: None,
        text: "Oblicza procent".into(),
    }];
    let q = |pts: u64| json!({ "text": "Zadanie", "kind": "open", "options": [], "points": pts, "answer": "" });
    let test = json!({ "title": "S", "minutes": 45, "scale": [], "variants": [
        { "name": "A", "questions": [q(2)] }, { "name": "B", "questions": [q(3)] }] });
    let exit = json!({ "title": "B", "prompts": [{ "text": "Co wiesz?", "kind": "open", "options": [] }] });
    let c = run(
        45,
        &p,
        &[("test".into(), test), ("exit_ticket".into(), exit)],
        0,
        &NO_STYLES,
    );
    let cs = codes(&c);
    assert!(
        cs.contains(&"quiz_points_unequal") && cs.contains(&"answer_missing"),
        "{cs:?}"
    );
    assert!(!cs.contains(&"grading_missing") && !cs.contains(&"requirement_unchecked"));
    assert!(
        c.iter()
            .any(|x| x.code == "answer_missing" && x.kind.as_deref() == Some("test"))
    );
}
