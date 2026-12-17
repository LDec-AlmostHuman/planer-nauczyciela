//! Phase 21: demo content of the kinds added for the pilot teacher's nine materials (the pupils' note, the
//! test, the exit ticket, the spreadsheet); Phase 22: the examples, the adapted version, the
//! full study note and the review (the pilot teacher's prototype). An unknown kind gets an empty object,
//! which no material validates against - nothing falls back to the quiz any more.

use serde_json::{Value, json};

/// A demo paragraph of about `words` words, so the full study note passes its length check.
fn paragraph(topic: &str, words: usize) -> String {
    let sentence = format!("To jest demonstracyjne wyjaśnienie tematu „{topic}” pełnymi zdaniami.");
    let per = sentence.split_whitespace().count();
    vec![sentence; words.div_ceil(per)].join(" ")
}

pub(crate) fn material(topic: &str, kind: &str) -> Value {
    match kind {
        "note" => {
            let section = |title: &str| {
                json!({ "title": title, "text": paragraph(topic, 110),
                    "points": ["Pierwsza rzecz do zapamiętania (demo).", "Druga rzecz (demo)."] })
            };
            let titles = [
                "Czym to jest",
                "Dlaczego to ważne",
                "Krok po kroku",
                "Czym to nie jest",
                "Typowe błędy",
                "Podsumowanie",
            ];
            json!({ "title": format!("Notatka: {topic}"),
                "sections": titles.iter().map(|t| section(t)).collect::<Vec<_>>(),
                "terms": [{ "term": "Pojęcie", "explanation": "Wyjaśnienie (demo)", "example": null }],
                "remember": ["Zapamiętaj to zdanie (demo)."] })
        }
        "test" => {
            let group = |g: &str| {
                json!({ "name": g, "questions": [
                    { "text": format!("Zadanie {g}1"), "kind": "open", "options": [], "points": 4, "answer": "Odpowiedź i kryteria (demo)" },
                    { "text": format!("Zadanie {g}2"), "kind": "choice", "options": ["tak", "nie"], "points": 1, "answer": "a) tak" }
                ]})
            };
            json!({ "title": format!("Sprawdzian: {topic}"), "minutes": 45, "variants": [group("A"), group("B")],
                "scale": [{ "grade": "bardzo dobry (5)", "from_percent": 90 }, { "grade": "dobry (4)", "from_percent": 75 },
                    { "grade": "dostateczny (3)", "from_percent": 50 }, { "grade": "dopuszczający (2)", "from_percent": 30 },
                    { "grade": "niedostateczny (1)", "from_percent": 0 }] })
        }
        "exit_ticket" => json!({ "title": "Bilet wyjścia", "prompts": [
            { "text": format!("Co najważniejszego wiesz już o temacie „{topic}”?"), "kind": "open", "options": [] },
            { "text": "Jak oceniasz swoje zrozumienie?", "kind": "scale", "options": ["rozumiem", "częściowo", "nie rozumiem"] }
        ],
            "checklist": ["Czy potrafię wyjaśnić najważniejsze pojęcie? (demo)", "Czy potrafię rozwiązać zadanie samodzielnie? (demo)"],
            "check": { "text": "Które zdanie jest prawdziwe? (demo)", "correct": "Drugie", "wrong": ["Pierwsze", "Trzecie"],
                "hint": "Przypomnij sobie przykład z lekcji (demo).",
                "feedback": "Drugie zdanie opisuje regułę z lekcji (demo)." } }),
        "spreadsheet" => json!({ "title": format!("Arkusz: {topic}"),
            "tasks": ["Oblicz wartość w kolumnie C (demo).", "Policz sumę w komórce C5."],
            "sheets": [{ "name": "Dane", "rows": [
                ["Cena", "Ilość", "Wartość"], ["10", "3", "=A2*B2"], ["4,5", "2", "=A3*B3"], ["20", "1", "=A4*B4"], ["", "Razem", "=SUM(C2:C4)"]
            ]}] }),
        "examples" => {
            let example = |i: u32| {
                json!({ "title": format!("Przykład {i} (demo)"), "situation": format!("Sytuacja {i} z danymi (demo)."),
                    "analysis": "Analiza krok po kroku (demo).", "shows": "Co pokazuje przykład (demo)." })
            };
            json!({ "title": format!("Przykłady: {topic}"), "examples": (1..=4).map(example).collect::<Vec<_>>(),
                "case_study": { "title": "Studium przypadku (demo)", "description": "Wymyślona sytuacja z danymi (demo).",
                    "table": [["Miesiąc", "Wartość"], ["styczeń", "120"], ["luty", "150"]],
                    "questions": [{ "text": "Co wynika z danych? (demo)", "answer": "Wartość wzrosła o 30 (demo)." }] } })
        }
        "adapted" => json!({ "title": format!("Wersja dostosowana: {topic}"),
            "sections": [{ "title": "Najważniejsze", "text": "Krótkie zdania. Jedno zdanie, jedna myśl (demo).",
                "points": ["Pierwsza rzecz (demo)."] }],
            "steps": ["Przeczytaj polecenie.", "Podkreśl dane.", "Rozwiąż krok po kroku."],
            "tasks": [
                { "kind": "worked", "instruction": "Zobacz, jak to zrobić.", "steps": ["Krok 1", "Krok 2"], "hints": [], "answer": "Odpowiedź", "lines": 0, "part": "A", "minutes": 3, "points": 1 },
                { "kind": "guided", "instruction": "Zrób tak samo.", "steps": ["Krok 1"], "hints": ["Wskazówka"], "answer": "Odpowiedź", "lines": 3, "part": "A", "minutes": 5, "points": 2 }
            ] }),
        _ => json!({}),
    }
}
