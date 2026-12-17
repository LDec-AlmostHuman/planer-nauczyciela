//! Phase 23 Stage 3 (A4): the mock's summary "jak się uczy" - the part the pupil spends the most
//! time on and one change that is not in the profile yet, so the report can be built, tested and
//! shown in the demo and the manual without a model.

use serde_json::{Value, json};

pub(crate) fn report(lessons: usize, top: Option<&str>, needs: &[String]) -> Value {
    let summary = match top {
        Some(part) if lessons > 0 => format!(
            "Uczeń najwięcej czasu spędza z częścią „{part}” i wraca do niej, zanim odpowie na pytanie \
sprawdzające. Notatkę czyta krótko, a w zadaniach pomagają mu gotowe kroki. Na następnej lekcji warto zacząć od \
jednego przykładu zrobionego wspólnie, a potem dać krótsze zadanie do samodzielnej pracy."
        ),
        _ => "Danych z lekcji jest jeszcze mało, więc widać tylko oddane prace. Uczeń zna najważniejsze fakty, a \
najwięcej pomocy potrzebuje przy uzasadnianiu odpowiedzi. Warto poprosić o jedną odpowiedź z cytatem z tekstu."
            .to_string(),
    };
    let add = ["step_by_step", "visual_support", "fewer_tasks"]
        .into_iter()
        .find(|c| needs.iter().all(|n| n != c));
    let suggestions: Vec<Value> = add
        .into_iter()
        .map(|need| {
            json!({ "need": need, "change": "add",
                "reason": "Uczeń najdłużej pracuje tam, gdzie materiał prowadzi go po kolei." })
        })
        .collect();
    json!({ "summary": summary, "suggestions": suggestions })
}
