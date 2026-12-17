//! Phase 23 Stage 3, step A3: one material of the lesson reworked for one pupil - the same topic,
//! goals and facts, with the language, the length, the steps and the number of tasks the teacher's
//! zalecenia ask for. The class's material comes first in the prompt and the pupil's part last, so
//! a model's prompt cache serves the next pupil. The pupil's text never says it was adapted or why.

use super::schemas;
use crate::{ATTEMPTS, PipelineError};
use domain::adapt::version::{
    VersionLesson, VersionNeeds, VersionPack, VersionResult, VersionTask, check_version, kinds,
    of_kind, task_range,
};
use domain::generation::Usage;
use domain::studio::validate_material;
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Map, Value, json};

#[path = "version_pieces.rs"]
mod pieces;

#[path = "version_tasks.rs"]
mod tasks;

pub use tasks::tasks_pack;

const SYSTEM: &str = "Jesteś doświadczonym polskim nauczycielem. Przygotowujesz dla jednego ucznia jego własną \
wersję materiałów z lekcji. Zachowujesz temat, cele, fakty, dane, nazwy i poprawność materiału dla klasy; \
zmieniasz język, długość, układ i zadania tak, jak wskazują zalecenia nauczyciela. Zwracasz się do ucznia na \
„ty”, z szacunkiem i stosownie do wieku, bez infantylnego tonu. W materiale nie piszesz o potrzebach, \
trudnościach ani zaleceniach ucznia i nie wspominasz, że to wersja dostosowana. Nie podajesz żadnych danych \
osobowych. Piszesz poprawną polszczyzną. Odpowiadasz wyłącznie obiektem JSON zgodnym ze schematem.";

/// What a zalecenie asks of the text; empty for one the page or the clock takes care of.
fn need(code: &str) -> &'static str {
    match code {
        "more_time" => {
            "więcej czasu: nie dodawaj materiału; minuty przy zadaniach (minutes) zwiększ o połowę"
        }
        "shorter_texts" => {
            "krótsze teksty: zostaw najważniejsze zdania, jedna myśl w akapicie, bez dygresji i powtórzeń"
        }
        "step_by_step" => {
            "polecenia krok po kroku: każde zadanie ma w polu steps od 2 do 5 krótkich kroków, w każdym jedna \
czynność"
        }
        "plain_language" => {
            "prosty język: zdania do około 12 słów, częste słowa, strona czynna; trudne słowo wyjaśnij od razu w \
nawiasie"
        }
        "visual_support" => {
            "wsparcie wizualne: związki pokazuj w punktach i prostych schematach słownych (przyczyna → skutek), \
porównania cecha po cesze, przy każdym trudnym pojęciu krótki przykład"
        }
        "fewer_tasks" => {
            "mniej zadań naraz: wybierz najważniejsze zadania, ułóż je od najłatwiejszego, każde sprawdza jedną \
rzecz"
        }
        "extended" => {
            "poziom rozszerzony: uczeń zna podstawy - skróć ich powtarzanie, daj zadania wymagające analizy, \
uzasadnienia i zastosowania w nowej sytuacji"
        }
        _ => "",
    }
}

fn head(l: &VersionLesson) -> String {
    format!(
        "Przedmiot: {}. Klasa: {}.\n{}Temat lekcji: {}\n",
        l.subject.trim(),
        l.class.trim(),
        l.stage,
        l.topic.trim()
    )
}

/// The pupil's part: the zalecenia, the note and the pupil's own choices.
fn pupil(p: &VersionNeeds) -> String {
    let mut s = String::from("Zalecenia nauczyciela dla tego ucznia:\n");
    for n in &p.needs {
        let text = need(n);
        if !text.is_empty() {
            s.push_str(&format!("- {text}\n"));
        }
    }
    if !p.note.trim().is_empty() {
        s.push_str(&format!(
            "- uwaga nauczyciela (tylko do wykorzystania, nie cytuj jej): {}\n",
            p.note.trim()
        ));
    }
    if let Some(c) = p.choices.filter(|c| c.plain || c.steps) {
        let mut own = Vec::new();
        if c.plain {
            own.push("prosty język");
        }
        if c.steps {
            own.push("instrukcje krok po kroku");
        }
        s.push_str(&format!("- uczeń sam wybrał: {}\n", own.join(", ")));
    }
    s
}

/// What the kind's version holds.
fn part(kind: &str, source: &Value, p: &VersionNeeds) -> String {
    match kind {
        "note" => "Notatka: te same najważniejsze treści i pojęcia. sections: tytuł, text (wyjaśnienie) i points \
(krótkie punkty); terms: słowniczek; remember: co zapamiętać."
            .into(),
        "examples" => "Przykłady i studium przypadku: te same zasady i dane. Każdy przykład: situation, analysis, \
shows; studium przypadku z pytaniami i odpowiedziami (answer - klucz nauczyciela)."
            .into(),
        "worksheet" => {
            let (min, max) = task_range(source, p.has("fewer_tasks"));
            let count = if min == max {
                format!("{max}")
            } else {
                format!("od {min} do {max}")
            };
            format!(
                "Karta pracy: liczba zadań: {count}. Zadania sprawdzają te same cele co zadania klasy. W poleceniu \
(instruction) zostają wszystkie dane, których zadanie dotyczy: wyliczone przykłady, cytaty, liczby. Przy \
każdym zadaniu poprawna odpowiedź w polu answer (klucz nauczyciela, uczeń jej nie widzi) - zgodna z treścią \
zadania; hints: podpowiedź. Kroki i podpowiedzi nie zdradzają odpowiedzi."
            )
        }
        _ => "Powtórka: prompts - 2-4 krótkie pytania na koniec; checklist - zdania „Potrafię ...”; check - jedno \
pytanie sprawdzające z poprawną odpowiedzią (correct), 2-3 błędnymi (wrong), podpowiedzią (hint) i \
wyjaśnieniem (feedback)."
            .into(),
    }
}

fn user(t: &VersionTask) -> String {
    format!(
        "{}\nMateriał dla całej klasy (JSON):\n{}\n\n{}\nPrzygotuj wersję tego materiału dla tego ucznia.\n{}",
        head(&t.lesson),
        serde_json::to_string(&t.source).unwrap_or_default(),
        pupil(&t.pupil),
        part(&t.kind, &t.source, &t.pupil)
    )
}

fn count(v: &Value, list: &str) -> usize {
    v[list].as_array().map_or(0, Vec::len)
}

/// The kind's schema with the counts of this pupil's version (local grammars hold a model to them,
/// as `schemas::material_counted` does for the class's materials).
fn schema(kind: &str, source: &Value, p: &VersionNeeds) -> Value {
    let mut v = schemas::material(kind);
    let short = p.has("shorter_texts");
    let mut range = |list: &str, min: usize, max: usize| {
        let a = &mut v["properties"][list];
        a["minItems"] = json!(min);
        a["maxItems"] = json!(max.max(min));
    };
    match kind {
        "worksheet" => {
            let (min, max) = task_range(source, p.has("fewer_tasks"));
            range("tasks", min, max);
        }
        "note" => {
            let n = count(source, "sections").max(1);
            range("sections", if short { n.div_ceil(2) } else { n }, n);
            range("terms", 0, count(source, "terms").max(4) + 3);
            range("remember", 0, 6);
            let text = &mut v["properties"]["sections"]["items"]["properties"]["text"];
            text["maxLength"] = json!(if short {
                1_000
            } else {
                schemas::NOTE_SECTION_MAX_CHARS
            });
        }
        "examples" => {
            let n = count(source, "examples").max(1);
            let less = short || p.has("fewer_tasks");
            range(
                "examples",
                if less { n.min(2) } else { n },
                if less { n.min(3) } else { n },
            );
        }
        _ => {}
    }
    v
}

fn checked(t: &VersionTask, content: &Value) -> Result<(), String> {
    validate_material(&t.kind, content)?;
    check_version(&t.kind, &t.source, content)
}

/// Rework one material for one pupil; the answer is checked like the class's materials are, and
/// against the class's one.
///
/// 2026-12-12: a local model makes it a piece at a time (`pieces`).
pub async fn run_version(p: &Provider, t: &VersionTask) -> Result<VersionResult, PipelineError> {
    if t.kind == domain::adapt::task_version::KIND {
        return tasks::run(p, t).await;
    }
    if p.is_local()
        && let Some(list) = pieces::pieces(&t.kind, &t.source, &t.pupil)
    {
        let mut r = pieces::run(p, t, list).await?;
        r.content = super::fit::fitted(&t.kind, r.content);
        return checked(t, &r.content)
            .map(|()| r)
            .map_err(PipelineError::Invalid);
    }
    let first = user(t);
    let careful = domain::studio::kind_of(&t.kind).is_some_and(|k| k.careful);
    let mut req = Request {
        tier: if careful {
            Tier::Outline
        } else {
            Tier::Lessons
        },
        system: SYSTEM.into(),
        user: first.clone(),
        schema: schema(&t.kind, &t.source, &t.pupil),
        max_tokens: 12_000,
        hint: Hint::StudioVersion {
            kind: t.kind.clone(),
            source: t.source.clone(),
            needs: t.pupil.needs.clone(),
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            req.user = format!(
                "{first}\n\nTwoja poprzednia odpowiedź nie przeszła sprawdzenia ({last}). Przygotuj wersję jeszcze \
raz i popraw ten błąd."
            );
        }
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<Value>(&c.text) {
            Ok(v) => {
                let content = super::fit::fitted(&t.kind, v);
                match checked(t, &content) {
                    Ok(()) => return Ok(VersionResult { content, usage }),
                    Err(e) => last = e,
                }
            }
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, kind = %t.kind, error = %last, "pupil's version rejected");
    }
    Err(PipelineError::Invalid(last))
}

/// Several pupils' versions of one lesson in one prompt for the teacher's own chat: the class's
/// materials once, then what helps each pupil; a field per pupil in the answer, and in it a field
/// per material. `None` without pupils or materials.
pub fn version_pack(p: &VersionPack) -> Option<Request> {
    let codes: Vec<&str> = p.pupils.iter().map(|x| x.code.as_str()).collect();
    let set = kinds(&p.study);
    if codes.is_empty() || set.is_empty() {
        return None;
    }
    let mut user = head(&p.lesson);
    for k in &set {
        user.push_str(&format!(
            "\nMateriał dla całej klasy - {k} (JSON):\n{}\n",
            serde_json::to_string(of_kind(&p.study, k)?).unwrap_or_default()
        ));
    }
    user.push_str(&format!(
        "\nPrzygotuj osobną wersję tych materiałów dla każdego z uczniów wymienionych niżej. Odpowiedz jednym \
obiektem JSON: pole o kodzie ucznia ({}), a w nim pola materiałów: {}.\n",
        codes.join(", "),
        set.join(", ")
    ));
    for x in &p.pupils {
        user.push_str(&format!("\n### {}\n{}", x.code, pupil(&x.pupil)));
        for k in &set {
            user.push_str(&format!(
                "{k}: {}\n",
                part(k, of_kind(&p.study, k)?, &x.pupil)
            ));
        }
    }
    let one: Map<String, Value> = set
        .iter()
        .map(|k| (k.clone(), schemas::material(k)))
        .collect();
    // The shape is said once (`$defs`): with many pupils the text to copy stays short.
    let refs: Map<String, Value> = codes
        .iter()
        .map(|c| ((*c).to_string(), json!({ "$ref": "#/$defs/wersja" })))
        .collect();
    Some(Request {
        tier: Tier::Lessons,
        system: SYSTEM.into(),
        user,
        schema: json!({ "type": "object", "additionalProperties": false, "required": codes,
            "properties": refs, "$defs": { "wersja": { "type": "object", "additionalProperties": false,
                "required": set, "properties": one } } }),
        max_tokens: 32_000,
        hint: Hint::StudioReview,
    })
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
