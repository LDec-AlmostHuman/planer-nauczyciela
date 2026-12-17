//! Phase 23 Stage 3, step A5: the tasks of a homework or a test reworded for one pupil. Like a
//! lesson's materials: a cloud model (and the chat) gives them all in one answer, a local one works
//! a task at a time, and a task it cannot get right stays the class's own. What is the teacher's -
//! points, options, key - is not asked for; a test without hints gets none.

use super::{SYSTEM, head, pupil};
use crate::{ATTEMPTS, PipelineError};
use domain::adapt::task_version::{
    KIND, OwnTask, TasksPack, check_all, check_task, for_text, of_content, tidy,
};
use domain::adapt::version::{VersionNeeds, VersionResult, VersionTask};
use domain::generation::Usage;
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Map, Value, json};
use std::time::{Duration, Instant};

/// Tries of one task and the time for all of them with a local model (as `version_pieces`).
const TRIES: u32 = 2;
const BUDGET: Duration = Duration::from_secs(45 * 60);

const RULES: &str = "To praca, za którą uczeń dostanie ocenę według tego samego klucza co klasa. Każde zadanie \
sprawdza dokładnie to samo: ten sam cel, to samo pytanie, ta sama trudność. Zmieniasz tylko język, długość i układ \
polecenia. instruction: polecenie ze wszystkimi danymi zadania (liczby, cytaty, wyliczone przykłady, tabele) - bez \
nich nie da się go rozwiązać. steps: krótkie \
kroki dla ucznia bez numerów, tylko gdy pomagają. Kroki i podpowiedzi mówią, co zrobić, i nie zdradzają odpowiedzi \
(answer - klucz nauczyciela, uczeń go nie widzi): bez przykładów i słów z klucza, a w zadaniu na dopasowanie bez \
opisywania, co do czego pasuje.";

fn is_test(source: &Value) -> bool {
    source["test"] == true
}

/// Some of these tasks have answers to choose from.
fn has_options(tasks: &[Value]) -> bool {
    tasks
        .iter()
        .any(|t| t["options"].as_array().is_some_and(|o| !o.is_empty()))
}

/// The rules with what depends on this homework and this pupil.
fn rules(test: bool, options: bool, p: &VersionNeeds) -> String {
    let mut s = String::from(RULES);
    // Said of an open task, Bielik wrote to the pupil "Nie używaj odpowiedzi z listy".
    if options {
        s.push_str(" Odpowiedzi do wyboru (options) uczeń widzi obok - nie wpisuj ich do instruction ani do kroków.");
    }
    s.push_str(if test {
        " hints: zawsze pusta lista - to sprawdzian."
    } else {
        " hints: te same podpowiedzi co dla klasy, prościej napisane."
    });
    if p.has("fewer_tasks") {
        s.push_str(
            " Zadań nie ubywa, ale dłuższe polecenie podziel na kroki, po jednej rzeczy w każdym.",
        );
    }
    s
}

fn fields(p: &VersionNeeds, test: bool) -> Map<String, Value> {
    let texts = |min: usize, max: usize| {
        json!({ "type": "array", "minItems": min, "maxItems": max,
            "items": { "type": "string", "minLength": 2, "maxLength": 300 } })
    };
    Map::from_iter([
        (
            "instruction".to_string(),
            json!({ "type": "string", "minLength": 3 }),
        ),
        (
            "steps".to_string(),
            texts(if p.has("step_by_step") { 2 } else { 0 }, 5),
        ),
        ("hints".to_string(), texts(0, if test { 0 } else { 3 })),
    ])
}

fn object(fields: Map<String, Value>) -> Value {
    let required: Vec<&String> = fields.keys().collect();
    json!({ "type": "object", "additionalProperties": false, "required": required, "properties": fields })
}

fn schema(source: &Value, p: &VersionNeeds) -> Value {
    let mut one = fields(p, is_test(source));
    one.insert("n".into(), json!({ "type": "integer" }));
    let n = list(source).len();
    object(Map::from_iter([(
        "tasks".to_string(),
        json!({ "type": "array", "minItems": n, "maxItems": n, "items": object(one) }),
    )]))
}

fn list(source: &Value) -> &[Value] {
    source["tasks"].as_array().map_or(&[], Vec::as_slice)
}

fn said(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

fn hint(t: &VersionTask, source: Value) -> Hint {
    Hint::StudioVersion {
        kind: KIND.into(),
        source,
        needs: t.pupil.needs.clone(),
    }
}

/// A task at a time, for a local model.
async fn one_by_one(p: &Provider, t: &VersionTask) -> Result<(Vec<OwnTask>, Usage), PipelineError> {
    let started = Instant::now();
    let test = is_test(&t.source);
    let mut usage = Usage::default();
    let mut all = Vec::new();
    for task in list(&t.source) {
        let first = format!(
            "{}\n{}\n{}\n\nZadanie dla całej klasy (JSON):\n{}\n\nPrzygotuj wersję tego jednego zadania dla tego ucznia.",
            head(&t.lesson),
            pupil(&for_text(&t.pupil)),
            rules(test, has_options(std::slice::from_ref(task)), &t.pupil),
            said(task)
        );
        let n = task["n"]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .unwrap_or(0);
        let mut req = Request {
            tier: Tier::Lessons,
            system: SYSTEM.into(),
            user: first.clone(),
            schema: object(fields(&t.pupil, test)),
            max_tokens: 2_500,
            hint: hint(t, json!({ "test": test, "tasks": [task] })),
        };
        let mut made = None;
        for attempt in 1..=TRIES {
            if started.elapsed() > BUDGET {
                tracing::warn!(task = n, "out of time: the task stays the class's");
                break;
            }
            let c = p.complete(&req).await?;
            usage.input_tokens += c.input_tokens;
            usage.output_tokens += c.output_tokens;
            let own = serde_json::from_str::<Value>(&c.text)
                .map(|mut v| {
                    v["n"] = json!(n);
                    v
                })
                .and_then(serde_json::from_value::<OwnTask>)
                .map_err(|e| e.to_string())
                .map(|o| tidy(task, test, o))
                .and_then(|o| check_task(task, &o).map(|()| o));
            match own {
                Ok(o) => {
                    made = Some(o);
                    break;
                }
                Err(e) => {
                    tracing::warn!(attempt, task = n, error = %e, "a pupil's task rejected");
                    req.user =
                        format!("{first}\n\nPoprzednia odpowiedź miała błąd: {e}. Popraw go.");
                }
            }
        }
        let class = || OwnTask {
            n,
            instruction: task["instruction"].as_str().unwrap_or_default().into(),
            steps: serde_json::from_value(task["steps"].clone()).unwrap_or_default(),
            hints: serde_json::from_value(task["hints"].clone()).unwrap_or_default(),
        };
        all.push(made.unwrap_or_else(class));
    }
    Ok((all, usage))
}

/// Reword the tasks of `t.source` for the pupil: `{tasks: [{n, instruction, steps, hints}]}`.
pub(super) async fn run(p: &Provider, t: &VersionTask) -> Result<VersionResult, PipelineError> {
    if list(&t.source).is_empty() {
        return Err(PipelineError::Invalid("no tasks".into()));
    }
    if p.is_local() {
        let (own, usage) = one_by_one(p, t).await?;
        // Every task the class's own: one alone may be (after the teacher changed just that one).
        if list(&t.source).len() > 1 {
            check_all(&t.source, &own).map_err(PipelineError::Invalid)?;
        }
        return Ok(VersionResult {
            content: json!({ "tasks": own }),
            usage,
        });
    }
    let test = is_test(&t.source);
    let first = format!(
        "{}\nZadania dla całej klasy (JSON):\n{}\n\n{}\nPrzygotuj wersję tych zadań dla tego ucznia: wszystkie, w tej \
samej kolejności i z tymi samymi numerami (n).\n{}",
        head(&t.lesson),
        said(&t.source["tasks"]),
        pupil(&for_text(&t.pupil)),
        rules(test, has_options(list(&t.source)), &t.pupil)
    );
    let mut req = Request {
        tier: Tier::Outline,
        system: SYSTEM.into(),
        user: first.clone(),
        schema: schema(&t.source, &t.pupil),
        max_tokens: 12_000,
        hint: hint(t, t.source.clone()),
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            req.user = format!(
                "{first}\n\nTwoja poprzednia odpowiedź nie przeszła sprawdzenia ({last}). Przygotuj zadania jeszcze raz \
i popraw ten błąd."
            );
        }
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<Value>(&c.text) {
            Ok(v) => {
                let mut own = of_content(&v);
                own.sort_by_key(|o| o.n);
                // A chat may give back tasks that were not asked for (made before).
                own.retain(|o| list(&t.source).iter().any(|s| s["n"] == o.n));
                let own: Vec<OwnTask> = own
                    .into_iter()
                    .map(|o| {
                        let class = list(&t.source).iter().find(|s| s["n"] == o.n);
                        tidy(class.unwrap_or(&Value::Null), test, o)
                    })
                    .collect();
                match check_all(&t.source, &own) {
                    Ok(()) => {
                        return Ok(VersionResult {
                            content: json!({ "tasks": own }),
                            usage,
                        });
                    }
                    Err(e) => last = e,
                }
            }
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "a pupil's tasks rejected");
    }
    Err(PipelineError::Invalid(last))
}

/// Several pupils' versions of one homework in one prompt for the teacher's own chat: each group's
/// tasks once, then the pupils; a field per pupil with `{tasks: [...]}` in the answer.
pub fn tasks_pack(p: &TasksPack) -> Option<Request> {
    if p.pupils.is_empty() || p.groups.iter().all(|g| list(&g.source).is_empty()) {
        return None;
    }
    let codes: Vec<&str> = p.pupils.iter().map(|x| x.who.code.as_str()).collect();
    let test = p.groups.iter().any(|g| is_test(&g.source));
    let mut user = head(&p.lesson);
    for g in &p.groups {
        user.push_str(&format!(
            "\nZadania dla całej klasy - grupa {} (JSON):\n{}\n",
            g.name,
            said(&g.source["tasks"])
        ));
    }
    user.push_str(&format!(
        "\nPrzygotuj osobną wersję zadań dla każdego z uczniów wymienionych niżej, z zadań jego grupy: wszystkie, w tej \
samej kolejności i z tymi samymi numerami (n). Odpowiedz jednym obiektem JSON: pole o kodzie ucznia ({}), a w nim \
lista tasks.\n",
        codes.join(", ")
    ));
    let mut defs = Map::new();
    let mut refs = Map::new();
    for (i, x) in p.pupils.iter().enumerate() {
        let source = &p.groups.iter().find(|g| g.name == x.group)?.source;
        user.push_str(&format!(
            "\n### {} - grupa {}\n{}{}\n",
            x.who.code,
            x.group,
            pupil(&for_text(&x.who.pupil)),
            rules(test, has_options(list(source)), &x.who.pupil)
        ));
        // The same shape is said once: pupils differ by their group and "krok po kroku" only.
        let shape = schema(source, &x.who.pupil);
        let name = defs
            .iter()
            .find(|(_, v)| **v == shape)
            .map_or_else(|| format!("zadania_{}", i + 1), |(k, _)| k.clone());
        defs.entry(name.clone()).or_insert(shape);
        refs.insert(
            x.who.code.clone(),
            json!({ "$ref": format!("#/$defs/{name}") }),
        );
    }
    Some(Request {
        tier: Tier::Lessons,
        system: SYSTEM.into(),
        user,
        schema: json!({ "type": "object", "additionalProperties": false, "required": codes,
            "properties": refs, "$defs": defs }),
        max_tokens: 32_000,
        hint: Hint::StudioReview,
    })
}

#[cfg(test)]
#[path = "version_tasks_tests.rs"]
mod tests;
