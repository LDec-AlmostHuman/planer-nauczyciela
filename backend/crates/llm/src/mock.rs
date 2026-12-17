//! Deterministic placeholder provider: valid JSON in the requested shape and counts, so the whole
//! pipeline can be developed, tested and demonstrated without an API key.

use crate::types::{Completion, Hint, Request};
use serde_json::json;

const MILESTONES: [&str; 4] = ["test", "project", "presentation", "mock_exam"];
const STAGES: [&str; 3] = ["introduce", "practice", "check"];

pub(crate) fn complete(req: &Request) -> Completion {
    let value = match &req.hint {
        Hint::Outline { total } => outline(*total),
        Hint::Lessons {
            count,
            unit_title,
            codes,
            first,
        } => lessons(*count, unit_title, codes, *first),
        Hint::Lesson { topic, codes } => lesson(topic, 1, codes),
        Hint::Materials { unit_title } => materials(unit_title),
        // Every requirement counts for the unit (demo); step 2 then picks them in turn.
        Hint::RequirementsJudge { .. } => json!({ "ocena": "tak" }),
        // Every area too (Phase 25 step 10): the demo asks each requirement.
        Hint::AreaJudge { .. } => json!({ "ocena": "tak" }),
        Hint::RequirementsMap { lesson, choices } => requirements_map(*lesson, choices),
        Hint::StudioDesign {
            topic,
            duration,
            variants,
            tweak,
        } => crate::mock_studio::design(topic, *duration, *variants, tweak.as_deref()),
        Hint::StudioMaterial { topic, kind } => crate::mock_studio::material(topic, kind),
        Hint::StudioItem { kind, split } => crate::mock_studio::item(kind, *split),
        Hint::StudioChoice | Hint::StudioTwin { choice: true } => crate::mock_studio::choice(),
        Hint::StudioTwin { choice: false } => crate::mock_studio::twin(),
        Hint::StudioReview => crate::mock_studio::review(),
        Hint::StudioQuestions { topic, notes } => crate::mock_studio::questions(topic, *notes),
        Hint::StudioVersion {
            kind,
            source,
            needs,
        } => crate::mock_version::version(kind, source, needs),
        Hint::PupilReport {
            lessons,
            top,
            needs,
        } => crate::mock_report::report(*lessons, top.as_deref(), needs),
        Hint::HomeworkGrade { tasks } => crate::mock_homework::grade(tasks),
    };
    Completion {
        text: value.to_string(),
        input_tokens: 0,
        output_tokens: 0,
        model: "mock".into(),
    }
}

fn outline(total: u32) -> serde_json::Value {
    let units = (total / 12).clamp(1, 10);
    let base = total / units;
    let mut rest = total % units;
    let list: Vec<_> = (1..=units)
        .map(|i| {
            let extra = u32::from(rest > 0);
            rest = rest.saturating_sub(1);
            json!({
                "title": format!("Dział {i} (wersja demonstracyjna)"),
                "lessons": base + extra,
                "goals": [format!("Cel działu {i} - przykład"), "Utrwalenie wiadomości"],
                "milestone": { "kind": MILESTONES[(i as usize - 1) % 4], "title": format!("Podsumowanie działu {i}") }
            })
        })
        .collect();
    json!({ "summary": "Plan demonstracyjny wygenerowany bez modelu AI (tryb mock).", "units": list })
}

fn lessons(count: u32, unit: &str, codes: &[String], first: u32) -> serde_json::Value {
    let list: Vec<_> = (first..first + count)
        .map(|i| lesson(&format!("{unit} - lekcja {i}"), i - first + 1, codes))
        .collect();
    json!({ "lessons": list })
}

/// One placeholder lesson (also the Phase 16 single-lesson suggestion). With a podstawa the tag
/// takes its codes in turn, so a mock plan shows real codes (the portal adds the official text).
fn lesson(topic: &str, i: u32, codes: &[String]) -> serde_json::Value {
    let code = (!codes.is_empty()).then(|| codes[(i as usize - 1) % codes.len()].clone());
    json!({
        "topic": topic,
        "objectives": ["Uczeń zna podstawowe pojęcia", "Uczeń stosuje wiedzę w zadaniu"],
        // 2026-11-10: the course as timed steps (the pipeline joins them).
        "steps": [
            { "minutes": 10, "what": "Wprowadzenie: pytania do klasy i cel lekcji." },
            { "minutes": 20, "what": "Praca w parach nad zadaniem z karty pracy." },
            { "minutes": 15, "what": "Omówienie wyników i podsumowanie." }
        ],
        "homework": if i.is_multiple_of(2) { json!("Krótkie zadanie utrwalające") } else { json!(null) },
        "reading": null,
        "culture_refs": ["Nawiązanie do filmu lub serialu (demo)"],
        "requirements": [{ "code": code, "text": format!("{topic} - wymaganie (demo)"),
            "stage": STAGES[(i as usize - 1) % 3] }]
    })
}

/// Codes matched in turn, with a reason (the pipeline assigns the stages).
fn requirements_map(lesson: u32, choices: &[String]) -> serde_json::Value {
    // Choices in turn, lesson after lesson (demo).
    let pick = choices
        .get((lesson as usize).saturating_sub(1) % choices.len().max(1))
        .cloned();
    json!({ "reason": "Temat lekcji rozwija to wymaganie (demo).", "requirements": pick.into_iter().collect::<Vec<_>>() })
}

fn materials(unit: &str) -> serde_json::Value {
    let qa = |i: u32| json!({ "question": format!("Pytanie {i} - {unit}"), "answer": format!("Odpowiedź {i}") });
    let ex = |i: u32| json!({ "question": format!("Zadanie {i}"), "hint": "Wskazówka", "answer": format!("Rozwiązanie {i}"), "level": (i % 3) + 1 });
    json!({
        "summary": format!("Najważniejsze informacje z działu \"{unit}\" (wersja demonstracyjna)."),
        "key_terms": [{ "term": "Pojęcie", "definition": "Definicja przykładowa" }],
        "exercises": (1..=4).map(qa).collect::<Vec<_>>(),
        "requirements": {
            "konieczne": ["Zna podstawowe pojęcia"], "podstawowe": ["Wyjaśnia pojęcia"],
            "rozszerzajace": ["Stosuje wiedzę w typowych sytuacjach"],
            "dopelniajace": ["Rozwiązuje problemy złożone"], "wykraczajace": ["Proponuje własne rozwiązania"]
        },
        "support": {
            "explanation": "Proste wyjaśnienie najważniejszych zagadnień.",
            "worked_example": "Przykład krok po kroku.",
            "diagnostic": (1..=3).map(qa).collect::<Vec<_>>(),
            "exercises": (1..=4).map(ex).collect::<Vec<_>>(),
            "catch_up": "Powtórz notatki, wykonaj zadania 1-4, skonsultuj trudności z nauczycielem."
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_outline_sums_to_total() {
        for total in [1u32, 7, 121, 200] {
            let v = outline(total);
            let sum: u64 = v["units"]
                .as_array()
                .unwrap()
                .iter()
                .map(|u| u["lessons"].as_u64().unwrap())
                .sum();
            assert_eq!(sum, u64::from(total));
        }
    }

    #[test]
    fn test_mock_lessons_count() {
        assert_eq!(
            lessons(5, "Dział", &[], 1)["lessons"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
        // 2026-11-10: with a podstawa the tags take its codes in turn.
        let codes = ["PGF.08.3.5".to_string(), "PGF.08.3.6".to_string()];
        let l = lessons(3, "Dział", &codes, 1);
        let code = |i: usize| l["lessons"][i]["requirements"][0]["code"].clone();
        assert_eq!(
            (code(0), code(1), code(2)),
            (
                json!("PGF.08.3.5"),
                json!("PGF.08.3.6"),
                json!("PGF.08.3.5")
            )
        );
    }
}
