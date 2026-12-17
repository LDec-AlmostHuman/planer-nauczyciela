//! Phase 27: the pilot teacher's tests 3 and 4 (2026-12-14) as the gateway sees them - "Popraw" that adds a
//! material, culture references only when asked for, an unchanged version refused, a slide split.

use super::tests::{ctx, input, task_with};
use super::{run_design, run_item, run_material};
use crate::PipelineError;
use domain::studio::{ItemTask, MaterialTask, Proposal, Revision, Tweak};
use llm::Provider;

const NOTE: &str =
    "gotowy szablon do wypełnienia przez uczniów oraz zadanie w formie oddzielnego pliku";

async fn proposal() -> Proposal {
    let mut t = task_with(None, &[], false);
    t.input.settings.pack_scope = vec!["presentation".into()];
    run_design(&Provider::Mock, &t)
        .await
        .unwrap()
        .proposals
        .remove(0)
}

#[tokio::test]
async fn test_popraw_adds_the_files_the_teacher_asks_for() {
    let before = proposal().await;
    assert_eq!(before.pack_scope, ["presentation"]);
    let mut t = task_with(None, &[], false);
    t.input.topic = "Tworzenie baz danych w kampanii reklamowej".into();
    t.input.notes = "Indywidualna praca na komputerach, w programie exel".into();
    t.input.settings.pack_scope = vec!["presentation".into()];
    t.tweak = Some(Tweak {
        kind: "custom".into(),
        note: NOTE.into(),
        proposal: before,
    });
    let text = super::design::user(&t);
    assert!(
        text.contains(
            "Do pakietu dochodzi osobny materiał: arkusz kalkulacyjny, karta pracy ucznia"
        ),
        "{text}"
    );
    let after = run_design(&Provider::Mock, &t).await.unwrap();
    assert_eq!(
        after.proposals[0].pack_scope,
        ["presentation", "worksheet", "spreadsheet"]
    );
}

#[tokio::test]
async fn test_culture_references_only_when_the_teacher_wants_them() {
    let mut t = task_with(None, &[], false);
    let text = super::design::user(&t);
    assert!(text.contains("nie dodawaj filmów") && text.contains("culture_refs zostaw puste"));
    assert!(!text.contains("Batman"));
    let r = run_design(&Provider::Mock, &t).await.unwrap();
    assert!(r.proposals[0].culture_refs.is_empty());

    t.input.settings.culture = true;
    let text = super::design::user(&t);
    assert!(!text.contains("nie dodawaj filmów") && text.contains("1-3 krótkie nawiązania"));
    let mut wanted = run_design(&Provider::Mock, &t).await.unwrap().proposals;
    assert!(!wanted[0].culture_refs.is_empty());

    // Asked for in a change: allowed there, and in the materials of a proposal that has them.
    let mut t = task_with(None, &[], false);
    t.tweak = Some(Tweak {
        kind: "custom".into(),
        note: "Dodaj nawiązanie do filmu".into(),
        proposal: proposal().await,
    });
    assert!(!super::design::user(&t).contains("nie dodawaj filmów"));
    let mut m = material("presentation", wanted.remove(0));
    assert!(!super::material::user(&m).contains("nie dodawaj filmów"));
    m.proposal.culture_refs.clear();
    assert!(super::material::user(&m).contains("nie dodawaj filmów"));
}

fn material(kind: &str, proposal: Proposal) -> MaterialTask {
    MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal,
        sources: vec![],
        kind: kind.into(),
        related: vec![],
        revision: None,
    }
}

#[tokio::test]
async fn test_a_correction_that_changes_nothing_is_said_so() {
    let mut t = material("presentation", proposal().await);
    let first = run_material(&Provider::Mock, &t).await.unwrap().content;
    t.revision = Some(Revision {
        note: "Podziel drugi slajd".into(),
        previous: first.clone(),
    });
    let same = Provider::Pasted(first.to_string());
    assert!(matches!(
        run_material(&same, &t).await,
        Err(PipelineError::Unchanged)
    ));
    let next = run_material(&Provider::Mock, &t).await.unwrap().content;
    assert_ne!(next, first);
}

#[tokio::test]
async fn test_one_slide_becomes_two() {
    let p = proposal().await;
    let deck = run_material(&Provider::Mock, &material("presentation", p.clone()))
        .await
        .unwrap()
        .content;
    let mut t = ItemTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: p,
        sources: vec![],
        kind: "presentation".into(),
        material: deck,
        path: "/slides/1".into(),
        instruction: String::new(),
        split: true,
    };
    let r = run_item(&Provider::Mock, &t).await.unwrap();
    assert_ne!(Some(r.item), r.second);
    t.split = false;
    assert!(
        run_item(&Provider::Mock, &t)
            .await
            .unwrap()
            .second
            .is_none()
    );
}

/// A key that fits no option: the question alone is written again, the rest stays.
#[tokio::test]
async fn test_a_quiz_key_that_fits_no_option_is_repaired() {
    let question = serde_json::json!({ "text": "Co to rekord?", "kind": "choice", "points": 2,
        "options": ["Kolumna", "Arkusz"], "answer": "Wiersz" });
    let fine = serde_json::json!({ "text": "Co to pole?", "kind": "choice", "points": 1,
        "options": ["Kolumna", "Arkusz"], "answer": "a)" });
    let quiz = serde_json::json!({ "title": "K", "minutes": 10, "grading": "", "variants": [
        { "name": "A", "questions": [question, fine] }] });
    // The key by its letter is written as the option's text without asking the model.
    let mut fitted = super::fit::fitted("quiz", quiz);
    assert_eq!(fitted["variants"][0]["questions"][1]["answer"], "Kolumna");
    let mut usage = domain::generation::Usage::default();
    super::repair::questions(
        &Provider::Mock,
        "quiz",
        &ctx(),
        &input(45, vec![]),
        &mut fitted,
        &mut usage,
    )
    .await;
    let q = &fitted["variants"][0]["questions"][0];
    assert!(!domain::studio::choice::broken(q), "{q}");
    assert_eq!(q["points"], 2);
}

/// 2026-12-14: an open list of points took in the names of the slide's next fields.
#[test]
fn test_a_slides_points_have_an_end() {
    let split = super::schemas::item_split("presentation");
    for half in ["item", "second"] {
        assert_eq!(
            split["properties"][half]["properties"]["bullets"]["maxItems"],
            4
        );
    }
    let one = super::schemas::item("presentation");
    assert_eq!(
        one["properties"]["item"]["properties"]["bullets"]["maxItems"],
        6
    );
}

#[test]
fn test_a_plan_without_steps_and_a_single_alternative_are_not_accepted() {
    use super::{material::filled, schemas};
    let empty = serde_json::json!({ "steps": [] });
    assert!(filled("scenario", &empty).unwrap_err().contains("steps"));
    assert!(filled("scenario", &serde_json::json!({ "steps": [{}] })).is_ok());
    // A note made of a glossary only has no sections.
    assert!(filled("note", &serde_json::json!({ "sections": [] })).is_ok());

    let count = |n| schemas::proposals(n)["properties"]["proposals"].clone();
    assert_eq!(
        (count(3)["minItems"].as_u64(), count(3)["maxItems"].as_u64()),
        (Some(2), Some(3))
    );
    assert_eq!(
        (count(1)["minItems"].as_u64(), count(1)["maxItems"].as_u64()),
        (Some(1), Some(1))
    );
}

#[test]
fn test_a_task_written_twice_is_dropped_from_a_new_worksheet() {
    let t = |i: &str, a: &str| serde_json::json!({ "instruction": i, "steps": [], "answer": a });
    let mut w =
        serde_json::json!({ "tasks": [t("Oblicz", "1"), t("Oblicz", "2"), t("Oblicz", "1")] });
    super::fit::drop_repeated_tasks("worksheet", &mut w);
    assert_eq!(w["tasks"].as_array().unwrap().len(), 2);
}

/// 2026-12-15: group B with group A's questions - only the repeated ones are written again.
#[tokio::test]
async fn test_a_question_of_both_groups_is_written_again_for_the_second() {
    let q = |text: &str| serde_json::json!({ "text": text, "kind": "open", "points": 2, "options": [], "answer": "x" });
    let mut quiz = serde_json::json!({ "title": "K", "minutes": 10, "grading": "", "variants": [
        { "name": "A", "questions": [q("Co to rekord?"), q("Co to pole?")] },
        { "name": "B", "questions": [q("Co to arkusz?"), q("Co to pole?")] }] });
    let before = quiz.clone();
    let t = MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: proposal().await,
        sources: vec![],
        kind: "quiz".into(),
        related: vec![],
        revision: None,
    };
    let mut usage = domain::generation::Usage::default();
    super::twins::apart(&Provider::Mock, &t, &mut quiz, &mut usage).await;
    assert!(domain::studio::groups::repeated("quiz", &quiz).is_empty());
    assert_eq!(quiz["variants"][1]["questions"][1]["points"], 2);
    quiz["variants"][1]["questions"][1] = before["variants"][1]["questions"][1].clone();
    assert_eq!(quiz, before, "nothing else changed");

    // A question about a code of the curriculum is none for the pupils.
    let mut t = t;
    t.proposal.requirements[0].code = Some("PGF.08.4.1".into());
    let mut quiz = before;
    quiz["variants"][1]["questions"] =
        serde_json::json!([q("Co oznacza skrót 'PGF.08.4.1'?"), q("Co to arkusz?")]);
    super::twins::apart(&Provider::Mock, &t, &mut quiz, &mut usage).await;
    let b = &quiz["variants"][1]["questions"];
    assert!(!b[0]["text"].as_str().unwrap().contains("PGF"), "{b}");
    assert_eq!(b[1]["text"], "Co to arkusz?");

    // Nor is one about the quiz itself; as a calculation it becomes an open question.
    let mut filler = q("Ile punktów można zdobyć w tej kartkówce?");
    filler["kind"] = "calc".into();
    quiz["variants"][1]["questions"] = serde_json::json!([filler, q("Ile punktów ma linia?")]);
    super::twins::apart(&Provider::Mock, &t, &mut quiz, &mut usage).await;
    let b = &quiz["variants"][1]["questions"];
    assert!(!b[0]["text"].as_str().unwrap().contains("kartkówce"), "{b}");
    assert_eq!(b[0]["kind"], "open");
    assert_eq!(b[1]["text"], "Ile punktów ma linia?");
}
