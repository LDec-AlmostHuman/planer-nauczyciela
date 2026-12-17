//! Phase 22 E3 (the real-model check of 2026-12-10): the wzór's counts in the schema, and a
//! retry that says why the last answer was not taken (moved here from `tests.rs`).

use super::tests::{ctx, input, task_with};
use super::*;
use domain::studio::*;
use llm::Provider;

#[tokio::test]
async fn test_the_wzor_counts_go_to_the_schema_unless_a_note_may_differ() {
    // Phase 22 E3 (real-model check): Bielik follows a grammar's counts, not a prompt's.
    use super::schemas::material;
    use domain::studio::styles::MaterialStyle;
    use serde_json::json;
    let d = run_design(&Provider::Mock, &task_with(None, &[], false))
        .await
        .unwrap();
    let mut t = MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: d.proposals[0].clone(),
        sources: vec![],
        kind: "note".into(),
        related: vec![],
        revision: None,
    };
    let schema = super::material::schema;
    let s = schema(&t);
    // 2026-12-14: the full note comes in named fields, and only then the prompt speaks of them.
    assert_eq!(s["properties"]["terms"]["maxItems"], json!(10));
    assert!(s["properties"].get("sections").is_none());
    assert_eq!(
        s["required"],
        json!([
            "title",
            "czym_jest",
            "dlaczego_wazne",
            "krok_po_kroku",
            "czym_nie_jest",
            "typowe_bledy",
            "podsumowanie",
            "terms",
            "remember"
        ])
    );
    assert_eq!(
        s["properties"]["podsumowanie"]["required"],
        json!(["tytul", "wyjasnienie", "rozwiniecie", "punkty"])
    );
    assert!(super::material::user(&t).contains("typowe_bledy"));
    assert!(!super::material::part(&t).contains("typowe_bledy"));
    // Another wzór: its own counts, and no long sections.
    let style = |preset: &str, note: &str| MaterialStyle {
        preset: preset.into(),
        note: note.into(),
    };
    t.input
        .settings
        .styles
        .insert("note".into(), style("page", ""));
    let s = schema(&t);
    assert_eq!(s["properties"]["sections"]["maxItems"], json!(5));
    assert!(
        s["properties"]["sections"]["items"]["properties"]["text"]
            .get("minLength")
            .is_none()
    );
    assert!(!super::material::user(&t).contains("typowe_bledy"));
    // The teacher's own words, or a "Popraw" note, may ask for other counts.
    t.input
        .settings
        .styles
        .insert("note".into(), style("", "Tylko trzy sekcje."));
    assert_eq!(schema(&t), material("note"));
    t.input.settings.styles.clear();
    t.revision = Some(Revision {
        note: "Krócej.".into(),
        previous: json!({}),
    });
    assert_eq!(schema(&t), material("note"));
    // The usual slides and tasks; a kind without wzór counts keeps its schema.
    t.revision = None;
    t.kind = "presentation".into();
    assert_eq!(schema(&t)["properties"]["slides"]["minItems"], json!(8));
    t.kind = "worksheet".into();
    // 2026-12-15: the usual worksheet in a list per part, with the lesson's time for work.
    assert_eq!(schema(&t)["properties"]["czesc_b"]["minItems"], json!(4));
    t.proposal.phases = t.proposal.phases[..1].to_vec();
    for (work, most) in [(25, 4), (60, 5)] {
        t.proposal.phases[0].minutes = work;
        assert_eq!(schema(&t)["properties"]["czesc_b"]["maxItems"], json!(most));
    }
    let work = t.proposal.work_minutes();
    let text = super::material::user(&t);
    assert!(text.contains("czesc_a") && text.contains(&format!("jest {work} minut")));
    assert!(!super::material::part(&t).contains("czesc_a"));
    t.input
        .settings
        .styles
        .insert("worksheet".into(), style("practice", ""));
    assert_eq!(schema(&t)["properties"]["tasks"]["maxItems"], json!(12));
    assert!(!super::material::user(&t).contains("czesc_a"));
    t.input.settings.styles.clear();
    t.kind = "quiz".into();
    assert_eq!(schema(&t), material("quiz"));
}

#[test]
fn test_every_wzor_count_names_a_real_wzor_and_list() {
    use domain::studio::styles::PRESETS;
    for (kind, preset, list, min, max) in super::schemas::COUNTS {
        assert!(
            PRESETS.iter().any(|(k, p, _)| *k == kind && *p == preset),
            "{kind}/{preset}"
        );
        let a = &super::schemas::material(kind)["properties"][list];
        assert_eq!(a["type"], "array", "{kind}.{list}");
        assert!(min <= max, "{kind}/{preset}");
    }
}

#[tokio::test]
async fn test_a_retry_says_why_the_last_answer_was_not_taken() {
    // Phase 22 E3 (real-model check): the same request gave the same rejected exit ticket.
    let d = run_design(&Provider::Mock, &task_with(None, &[], false))
        .await
        .unwrap();
    let t = MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: d.proposals[0].clone(),
        sources: vec![],
        kind: "exit_ticket".into(),
        related: vec![],
        revision: None,
    };
    let first = super::material::user(&t);
    let again = super::material::retry_user(&t, "check question answer");
    assert!(
        again.starts_with(&first),
        "the prompt cache keeps the first part"
    );
    assert!(
        again.ends_with(
            "(check question answer). Przygotuj materiał jeszcze raz i popraw ten błąd."
        )
    );
}

#[tokio::test]
async fn test_a_cut_off_answer_is_asked_again_shorter() {
    // 2026-12-14: with an 8k context Bielik's note broke off at the same place three times.
    let d = run_design(&Provider::Mock, &task_with(None, &[], false))
        .await
        .unwrap();
    let t = MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: d.proposals[0].clone(),
        sources: vec![],
        kind: "note".into(),
        related: vec![domain::studio::RelatedMaterial {
            kind: "worksheet".into(),
            content: serde_json::json!({"tasks": [{"text": "Długie polecenie zadania. ".repeat(12)}]}),
        }],
        revision: None,
    };
    let first = super::material::user(&t);
    let again = super::material::retry_user(&t, super::material::CUT);
    assert!(again.contains("worksheet/tasks/0: Długie polecenie"));
    assert!(again.contains("napisz wyraźnie krócej"));
    assert!(
        again.len() < first.len() + 200,
        "the retry leaves more room"
    );
}
