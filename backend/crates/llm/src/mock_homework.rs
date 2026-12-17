//! Phase 23 Stage 2 (H5): the mock's draft of a handed-in work's grade - a task the automatic check
//! settled keeps its result (no note when right), half the points of an answered open task
//! (rounded up), none for a blank one - so the review can be built, tested and shown in the demo
//! and the manual without a model.

use serde_json::{Value, json};

pub(crate) fn grade(tasks: &[(u16, u16, bool, Option<bool>)]) -> Value {
    let list: Vec<Value> = tasks
        .iter()
        .map(|&(n, points, answered, right)| {
            let (got, note) = match (answered, right) {
                (false, _) => (0, "Brak odpowiedzi."),
                (true, Some(true)) => (points, ""),
                (true, Some(false)) => (0, "Sprawdź to jeszcze raz w tekście."),
                (true, None) => (
                    points.div_ceil(2),
                    "Dobry początek - rozwiń odpowiedź o przykład z tekstu.",
                ),
            };
            json!({ "n": n, "points": got, "note": note })
        })
        .collect();
    json!({
        "feedback": "Praca pokazuje, że znasz najważniejsze fakty. Popracuj nad uzasadnianiem \
    odpowiedzi - odwołuj się do tekstu i pisz pełnymi zdaniami.",
        "tasks": list,
    })
}
