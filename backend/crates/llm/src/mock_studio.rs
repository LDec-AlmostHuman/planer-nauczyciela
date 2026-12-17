//! Mock content for the lesson studio: valid shapes, clearly marked as demo content.

use serde_json::{Value, json};

const FORMS: [&str; 3] = ["problem", "project", "debate"];

pub(crate) fn design(topic: &str, duration: u16, variants: u8, tweak: Option<&str>) -> Value {
    let n = variants.max(1);
    // Phase 20: a quick change shows in the title and in one more exercise.
    let changed = tweak
        .map(|k| format!(", po zmianie: {k}"))
        .unwrap_or_default();
    let proposals: Vec<Value> = (0..n)
        .map(|i| {
            let form = FORMS[usize::from(i) % FORMS.len()];
            let d = u32::from(duration);
            json!({
                "title": format!("{topic} (wariant {}, wersja demonstracyjna{changed})", i + 1),
                "goal": format!("Uczeń rozumie temat „{topic}” i potrafi zastosować go w zadaniu."),
                "success_criteria": ["Wyjaśniam najważniejsze pojęcie własnymi słowami", "Rozwiązuję zadanie samodzielnie", "Uzasadniam swój wybór"],
                "requirements": [{ "code": null, "text": "Wymaganie z podstawy programowej (demo)" }],
                "form": form,
                "form_reason": "Forma dobrana do poziomu znajomości tematu (demo).",
                "phases": [
                    { "name": "Wprowadzenie", "minutes": d / 5, "teacher": "Pokazuje przykład", "students": "Obserwują i pytają", "materials": ["presentation"] },
                    { "name": "Ćwiczenie", "minutes": d / 2, "teacher": "Prowadzi wspólne zadanie", "students": "Pracują w parach", "materials": ["worksheet"] },
                    { "name": "Podsumowanie", "minutes": d - d / 5 - d / 2, "teacher": "Sprawdza kryteria", "students": "Oceniają swoją pracę", "materials": [] }
                ],
                "adaptations": [{ "need": "Brakuje danych o klasie", "reaction": "Pytania startowe na początku lekcji" }],
                "exercises": [{ "kind": "worksheet", "title": "Karta pracy", "description": "Zadanie rozwiązane, z pomocą i samodzielne" }],
                "culture_refs": ["Nawiązanie do popkultury (demo)"],
                "animation_script": null,
                "pack_scope": [],
                "provenance": [{ "item": "Przykład wprowadzający", "source": "ai" }],
                "warnings": []
            })
        })
        .collect();
    json!({ "proposals": proposals })
}

pub(crate) fn material(topic: &str, kind: &str) -> Value {
    match kind {
        "scenario" => json!({
            "objectives": [format!("Uczeń wyjaśnia temat „{topic}”")],
            "student_goals": ["Poznam najważniejsze pojęcia (demo)."],
            "methods": ["pogadanka", "praca z tekstem"],
            "forms": ["indywidualna", "grupowa"],
            "aids": ["karta pracy", "prezentacja"],
            "prior_knowledge": "Podstawowe pojęcia z poprzedniej lekcji.",
            "steps": [{ "phase": "main", "minutes": 10, "title": "Wprowadzenie", "teacher": "Pokazuje przykład.", "explanation": "Wyjaśnienie (demo).",
                "expected_answers": ["Przykładowa odpowiedź"], "typical_mistakes": ["Typowy błąd (demo)"], "help": ["Podpowiedź (demo)"],
                "refs": ["worksheet/tasks/1", "presentation/slides/1"] }],
            "closure": "Uczniowie sprawdzają kryteria sukcesu."
        }),
        "presentation" => json!({ "slides": [
            { "title": topic, "bullets": ["Cel lekcji", "Kryteria sukcesu"], "example": null, "notes": "Demo" },
            { "title": "Przykład", "bullets": ["Konkretny przykład", "Nazwa i uogólnienie"], "example": "Przykład (demo)", "notes": null, "refs": ["worksheet/tasks/0"] }
        ]}),
        // Phase 22: the pilot teacher's parts A/B/C with minutes and points.
        "worksheet" => json!({ "title": format!("Karta pracy: {topic}"), "tasks": [
            { "kind": "worked", "instruction": "Przeczytaj rozwiązanie.", "steps": ["Krok 1", "Krok 2"], "hints": [], "answer": "Odpowiedź", "lines": 0, "part": "A", "minutes": 3, "points": 1 },
            { "kind": "guided", "instruction": "Rozwiąż z pomocą.", "steps": [], "hints": ["Wskazówka"], "answer": "Odpowiedź", "lines": 4, "part": "A", "minutes": 5, "points": 2 },
            { "kind": "independent", "instruction": "Rozwiąż samodzielnie, korzystając z danych w tabeli.", "steps": [], "hints": [], "answer": "Odpowiedź z uzasadnieniem", "lines": 6, "part": "B", "minutes": 10, "points": 4 },
            { "kind": "independent", "instruction": "Zadanie dla chętnych lub do domu.", "steps": [], "hints": [], "answer": "Odpowiedź", "lines": 6, "part": "C", "minutes": 15, "points": 3 }
        ]}),
        "animation" => {
            let scene = |i: u32| json!({ "seconds": 5, "narration": format!("Scena {i}: {topic} (demo)."), "visual": "Prosta plansza z ilustracją (demo)", "on_screen_text": format!("Scena {i}") });
            json!({ "title": format!("Animacja: {topic}"), "scenes": (1..=6).map(scene).collect::<Vec<_>>() })
        }
        "vademecum" => json!({ "title": format!("Vademecum: {topic}"), "sections": [
            { "title": "Pojęcia", "items": [{ "term": "Pojęcie", "explanation": "Wyjaśnienie (demo)", "example": null }] }
        ]}),
        "quiz" => {
            json!({ "title": format!("Kartkówka: {topic}"), "minutes": 10, "grading": "Punkty zgodnie z PSO (demo)", "variants": [
                { "name": "A", "questions": [{ "text": "Pytanie A1", "kind": "open", "options": [], "points": 2, "answer": "Odpowiedź" }] },
                { "name": "B", "questions": [{ "text": "Pytanie B1", "kind": "open", "options": [], "points": 2, "answer": "Odpowiedź" }] }
            ]})
        }
        _ => crate::mock_studio_more::material(topic, kind),
    }
}

/// One regenerated item: the first item of the demo material, marked as a new version.
/// Phase 27: with `split`, two items.
pub(crate) fn item(kind: &str, split: bool) -> Value {
    let m = material("demo", kind);
    let first = match kind {
        "scenario" => m.pointer("/steps/0"),
        "presentation" => m.pointer("/slides/0"),
        "worksheet" => m.pointer("/tasks/1"),
        "animation" => m.pointer("/scenes/0"),
        "vademecum" => m.pointer("/sections/0/items/0"),
        "note" => m.pointer("/sections/0"),
        "examples" => m.pointer("/examples/0"),
        "adapted" => m.pointer("/tasks/1"),
        "exit_ticket" => m.pointer("/prompts/0"),
        _ => m.pointer("/variants/0/questions/0"),
    };
    let mut item = first.cloned().unwrap_or(Value::Null);
    for key in [
        "title",
        "instruction",
        "text",
        "term",
        "narration",
        "situation",
    ] {
        if let Some(Value::String(t)) = item.get_mut(key) {
            t.push_str(" (nowa wersja, demo)");
            break;
        }
    }
    if split {
        let mut second = item.clone();
        second["title"] = json!("Druga część slajdu (demo)");
        return json!({ "item": item, "second": second });
    }
    json!({ "item": item })
}

/// Phase 27: a choice question written again.
pub(crate) fn choice() -> Value {
    json!({ "text": "Które zdanie jest prawdziwe? (demo)", "correct": "Drugie", "wrong": ["Pierwsze", "Trzecie"] })
}

/// 2026-12-15: an open question for the other group.
pub(crate) fn twin() -> Value {
    json!({ "text": "Inne pytanie dla grupy B (demo)", "answer": "Odpowiedź (demo)" })
}

/// Pack review: one suggestion, so the UI has something to show without an API key.
pub(crate) fn review() -> Value {
    json!({ "issues": [{ "kind": null, "path": null, "severity": "suggestion",
        "message": "Przegląd demonstracyjny: przy prawdziwym modelu AI tutaj pojawią się uwagi do pakietu." }] })
}

/// Phase 21: up to three questions before the proposal; none after a long description.
pub(crate) fn questions(topic: &str, notes: usize) -> Value {
    if notes > 300 {
        return json!({ "questions": [] });
    }
    json!({ "questions": [
        format!("Co uczniowie wiedzą już o temacie „{topic}”?"),
        "Czy scenariusz ma być bardziej wykładem z przykładami, czy pracą w grupach?",
        "Na co położyć największy nacisk na tej lekcji?"
    ] })
}
