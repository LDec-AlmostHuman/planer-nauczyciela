//! Phase 23 Stage 3, step A3 (2026-12-12, checked with Bielik 11B): a local model makes a pupil's
//! version a piece at a time - one task, one section of the note, one example. Asked for a whole
//! worksheet of ten tasks it wrote ten short ones without the quotations they ask about; and the
//! demo's note with its answer needs 8 200 tokens, more than the 8k context of a Mac's kit. One
//! task is a short request that is checked against the class's own task, and the rest of the
//! worksheet does not depend on it. The pupil's part comes first here and the piece last: the
//! model's prompt cache serves every piece of the version.

use super::{SYSTEM, head, pupil, schemas};
use crate::PipelineError;
use domain::adapt::version::{VersionNeeds, VersionResult, VersionTask, spread, task_range};
use domain::adapt::version_check::{
    answer_hidden, quotes_kept, stray, table_kept, task_kept, whole_text,
};
use domain::generation::Usage;
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Map, Value, json};
use std::time::{Duration, Instant};

/// Longest answer of one piece; a worked task with its key takes about 600 tokens.
const PIECE_TOKENS: u32 = 2_500;

/// Tries of one piece. Not the usual three: in the real-model check the third answer to a piece
/// refused twice was refused too, every time.
const TRIES: u32 = 2;

/// How long one material may take (a laptop without a graphics card writes 2-4 tokens a second).
/// The pieces left after it stay the class's, which beats the whole material lost to the worker's
/// time limit (`GATEWAY_TIMEOUT_SECS`, about an hour in the kit) and begun again.
const BUDGET: Duration = Duration::from_secs(45 * 60);

/// One request of a version made in pieces.
pub(super) struct Piece {
    /// The list of the material the answer goes to; empty when its fields are the material's own.
    pub list: &'static str,
    /// What it is called in the prompt.
    name: &'static str,
    /// The class's piece.
    pub source: Value,
    pub schema: Value,
    ask: &'static str,
}

const TASK: &str = "Przygotuj wersję tego jednego zadania dla tego ucznia: ten sam cel i to samo pytanie. W \
instruction zostają wszystkie dane, których zadanie dotyczy: wyliczone przykłady, cytaty w cudzysłowie, liczby i \
tabele - bez nich nie da się go rozwiązać. steps: krótkie kroki dla ucznia, bez numerów; hints: podpowiedź. Kroki \
i podpowiedzi nie zdradzają odpowiedzi. answer: poprawna odpowiedź na to, co jest w instruction (klucz nauczyciela, uczeń jej nie widzi).";
const SECTION: &str = "Przygotuj wersję tej jednej części notatki dla tego ucznia: te same najważniejsze treści i \
pojęcia, ten sam tytuł. text: wyjaśnienie, od 3 do 6 zdań; points: krótkie punkty, które nie powtarzają zdań z text.";
const WORDS: &str = "Przygotuj wersję słowniczka (terms) i listy „do zapamiętania” (remember) dla tego ucznia: te \
same pojęcia, wyjaśnione tak, jak wskazują zalecenia.";
const EXAMPLE: &str = "Przygotuj dla tego ucznia omówienie tego jednego przykładu. Cytat lub dane (situation) \
zostają bez zmian - nie przepisuj ich. Napisz analysis: omówienie dokładnie tego cytatu lub tych danych, te same \
wnioski co w analysis klasy; shows: co z tego wynika.";
const CASE: &str = "Przygotuj wersję tego studium przypadku dla tego ucznia: te same dane, razem z wierszami \
tabeli (table), i pytania z odpowiedziami (answer - klucz nauczyciela).";

fn list<'a>(v: &'a Value, name: &str) -> &'a [Value] {
    v[name].as_array().map_or(&[], Vec::as_slice)
}

fn object(properties: Map<String, Value>) -> Value {
    let required: Vec<&String> = properties.keys().collect();
    json!({ "type": "object", "additionalProperties": false, "required": required,
        "properties": properties })
}

/// The pieces of a kind's version; `None` for a kind made whole (Powtórka is short).
pub(super) fn pieces(kind: &str, source: &Value, p: &VersionNeeds) -> Option<Vec<Piece>> {
    let whole = schemas::material(kind)["properties"].clone();
    let piece = |list, name, source: &Value, schema: Value, ask| Piece {
        list,
        name,
        source: source.clone(),
        schema,
        ask,
    };
    let made = match kind {
        "worksheet" => {
            let tasks = list(source, "tasks");
            let mut schema = whole["tasks"]["items"].clone();
            if p.has("step_by_step") {
                schema["properties"]["steps"]["minItems"] = json!(2);
                schema["properties"]["steps"]["maxItems"] = json!(5);
            }
            let (_, want) = task_range(source, p.has("fewer_tasks"));
            spread(tasks.len(), want)
                .into_iter()
                .map(|i| piece("tasks", "Zadanie", &tasks[i], schema.clone(), TASK))
                .collect()
        }
        "note" => {
            let mut schema = whole["sections"]["items"].clone();
            // Room to finish the sentence: Bielik ran one section into a limit of 700.
            schema["properties"]["text"]["maxLength"] = json!(if p.has("shorter_texts") {
                1_000
            } else {
                schemas::NOTE_SECTION_MAX_CHARS
            });
            let mut all: Vec<Piece> = list(source, "sections")
                .iter()
                .map(|s| piece("sections", "Część notatki", s, schema.clone(), SECTION))
                .collect();
            let words: Map<String, Value> = ["terms", "remember"]
                .iter()
                .filter(|k| !list(source, k).is_empty())
                .map(|k| ((*k).to_string(), source[*k].clone()))
                .collect();
            if !words.is_empty() {
                let shape = words
                    .keys()
                    .map(|k| {
                        let mut a = whole[k.as_str()].clone();
                        // Asked for "the same", Bielik kept three terms of eight.
                        let n = list(source, k).len();
                        a["minItems"] = json!(if p.has("shorter_texts") {
                            n.div_ceil(2)
                        } else {
                            n
                        });
                        a["maxItems"] = json!(n);
                        (k.clone(), a)
                    })
                    .collect();
                let words = Value::Object(words);
                all.push(piece("", "Słowniczek", &words, object(shape), WORDS));
            }
            all
        }
        "examples" => {
            let each = list(source, "examples");
            let less = p.has("shorter_texts") || p.has("fewer_tasks");
            let want = if less { each.len().min(3) } else { each.len() };
            // The quotation or the data is the class's (`run` puts it back): asked to copy it, Bielik
            // lost it and explained words the poem does not have.
            let mut shape = Map::new();
            for k in ["analysis", "shows"] {
                shape.insert(
                    k.into(),
                    whole["examples"]["items"]["properties"][k].clone(),
                );
            }
            let schema = object(shape);
            let mut all: Vec<Piece> = spread(each.len(), want)
                .into_iter()
                .map(|i| piece("examples", "Przykład", &each[i], schema.clone(), EXAMPLE))
                .collect();
            if source["case_study"].is_object() {
                let study = json!({ "case_study": source["case_study"] });
                let shape = Map::from_iter([("case_study".into(), whole["case_study"].clone())]);
                all.push(piece("", "Studium przypadku", &study, object(shape), CASE));
            }
            all
        }
        _ => return None,
    };
    Some(made)
}

/// The request's text: the same beginning for every piece of the version. What the piece is about
/// is said last: with the lesson's topic at the top, Bielik explained the poem's first line in an
/// example about its anaphora.
pub(super) fn ask(t: &VersionTask, piece: &Piece) -> String {
    let about = match piece.source["title"].as_str().map(str::trim) {
        Some(title) if !title.is_empty() => format!("„{title}”"),
        _ => "dokładnie tego, co wyżej".into(),
    };
    format!(
        "{}\n{}\n{}\n\n{} dla całej klasy (JSON):\n{}\n\nPisz tylko o tym: {about}.",
        head(&t.lesson),
        pupil(&t.pupil),
        piece.ask,
        piece.name,
        serde_json::to_string(&piece.source).unwrap_or_default()
    )
}

/// The piece has what the class's one is about.
pub(super) fn check(piece: &Piece, own: &Value) -> Result<(), String> {
    if let Some(s) = stray(own) {
        return Err(format!("w tekście jest fragment JSON: {s}"));
    }
    match piece.list {
        "tasks" => task_kept(&piece.source, own).and_then(|()| answer_hidden(&piece.source, own)),
        "sections" => whole_text(own),
        "examples" => {
            let of = |v: &Value| v["analysis"].as_str().unwrap_or_default().to_string();
            quotes_kept(
                &of(&piece.source),
                &format!("{} {}", piece.source["situation"], of(own)),
            )
        }
        "" => table_kept(&piece.source["case_study"], &own["case_study"]),
        _ => Ok(()),
    }
}

/// What is the teacher's in a task - the part, the points, the lines, the minutes (half more with
/// "więcej czasu") - comes from the class's task, not from the model.
pub(super) fn teachers(source: &Value, own: &mut Value, p: &VersionNeeds) {
    for k in ["part", "points", "lines", "minutes", "kind"] {
        if let Some(v) = source.get(k) {
            own[k] = v.clone();
        }
    }
    if p.has("more_time")
        && let Some(m) = source["minutes"].as_u64()
    {
        own["minutes"] = json!(m + m.div_ceil(2));
    }
    if own["kind"] == "independent" && !list(own, "steps").is_empty() {
        own["kind"] = json!("guided");
    }
    // "1. Przeczytaj..." in a list the page numbers itself.
    for s in own["steps"].as_array_mut().into_iter().flatten() {
        if let Some((n, rest)) = s.as_str().and_then(|s| s.split_once(['.', ')']))
            && !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
            && rest.starts_with(' ')
        {
            *s = json!(rest.trim());
        }
    }
}

/// Make the version piece by piece. A piece the model cannot get right stays the class's own: it
/// is correct, and the teacher sees both before approving.
pub(super) async fn run(
    p: &Provider,
    t: &VersionTask,
    pieces: Vec<Piece>,
) -> Result<VersionResult, PipelineError> {
    let started = Instant::now();
    let mut usage = Usage::default();
    let mut content = t.source.clone();
    for k in ["tasks", "sections", "examples"] {
        if pieces.iter().any(|x| x.list == k) {
            content[k] = json!([]);
        }
    }
    for (n, piece) in pieces.iter().enumerate() {
        let first = ask(t, piece);
        let mut req = Request {
            tier: Tier::Lessons,
            system: SYSTEM.into(),
            user: first.clone(),
            schema: piece.schema.clone(),
            max_tokens: PIECE_TOKENS,
            hint: Hint::StudioVersion {
                kind: t.kind.clone(),
                source: piece.source.clone(),
                needs: t.pupil.needs.clone(),
            },
        };
        let mut made = None;
        for attempt in 1..=TRIES {
            if started.elapsed() > BUDGET {
                tracing::warn!(kind = %t.kind, piece = n + 1, "out of time: the piece stays the class's");
                break;
            }
            let c = p.complete(&req).await?;
            usage.input_tokens += c.input_tokens;
            usage.output_tokens += c.output_tokens;
            let e = match serde_json::from_str::<Value>(&c.text) {
                Ok(v) => match check(piece, &v) {
                    Ok(()) => {
                        made = Some(v);
                        break;
                    }
                    Err(e) => e,
                },
                Err(e) => e.to_string(),
            };
            tracing::warn!(attempt, kind = %t.kind, piece = n + 1, error = %e, "piece of a pupil's version rejected");
            req.user = format!("{first}\n\nPoprzednia odpowiedź miała błąd: {e}. Popraw go.");
        }
        let mut own = made.unwrap_or_else(|| piece.source.clone());
        match piece.list {
            "tasks" => teachers(&piece.source, &mut own, &t.pupil),
            // Bielik gave every section the lesson's topic for its title.
            "sections" => own["title"] = piece.source["title"].clone(),
            "examples" => {
                for k in ["title", "situation"] {
                    own[k] = piece.source[k].clone();
                }
            }
            _ => {}
        }
        match (piece.list, own) {
            ("", Value::Object(fields)) => fields.into_iter().for_each(|(k, v)| content[k] = v),
            (name, own) => content[name]
                .as_array_mut()
                .into_iter()
                .for_each(|l| l.push(own.clone())),
        }
    }
    Ok(VersionResult { content, usage })
}

#[cfg(test)]
#[path = "version_pieces_tests.rs"]
mod tests;
