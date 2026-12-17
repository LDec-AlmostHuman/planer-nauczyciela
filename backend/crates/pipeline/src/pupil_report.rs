//! Phase 23 Stage 3, step A4 (the user, 2026-12-12): the summary "jak się uczy" of one pupil for
//! the teacher, made on request from what Planer recorded, and suggested changes to the profile.
//! The facts are written out as plain lines with the sums done here: a model asked to add minutes
//! gets them wrong, and `domain::adapt::report::fit` refuses a number that is not in them.

use crate::{ATTEMPTS, PipelineError};
use domain::adapt::profile::NEEDS;
use domain::adapt::report::{
    MAX_LESSONS, MAX_SUGGESTIONS, MAX_WORKS, ReportDraft, ReportLesson, ReportPart, ReportResult,
    ReportTask, ReportWork, fit, may_suggest,
};
use domain::generation::Usage;
use domain::studio::kind_of;
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const SYSTEM: &str = "Jesteś doświadczonym polskim nauczycielem i pomagasz koledze z pracy zrozumieć, jak uczy się \
jeden uczeń. Piszesz wyłącznie na podstawie podanych danych: co uczeń robi i co z tego wynika dla nauczyciela. Nie \
zgadujesz przyczyn, nie oceniasz charakteru, nie piszesz o diagnozach, orzeczeniach ani zdrowiu. Liczby przepisujesz \
z danych i niczego nie przeliczasz. Nie wiesz, kim jest uczeń. Piszesz poprawną, prostą polszczyzną, w czasie \
teraźniejszym. Odpowiadasz wyłącznie obiektem JSON zgodnym ze schematem.";

/// A part as the pupils' page (and the report) calls its tab.
fn part_name(code: &str) -> &str {
    match code {
        "note" => "Notatka",
        "examples" => "Przykłady",
        "worksheet" => "Karta pracy",
        "presentation" => "Prezentacja",
        "exit_ticket" => "Powtórka",
        "animation" => "Animacja",
        "check" => "Sprawdź, co potrafisz",
        "adapted" => "Prosty język",
        _ => kind_of(code).map_or(code, |k| k.name),
    }
}

fn minutes(seconds: u32) -> String {
    match seconds {
        0..60 => "poniżej minuty".into(),
        _ => format!("{} min", (seconds + 30) / 60),
    }
}

fn lesson(l: &ReportLesson) -> String {
    let parts: Vec<String> = l
        .parts
        .iter()
        .map(|p| {
            format!(
                "{} {} (otwarcia: {})",
                part_name(&p.part),
                minutes(p.seconds),
                p.opens
            )
        })
        .collect();
    let mut s = format!(
        "- {} „{}”: {}",
        l.day.format("%d.%m"),
        l.topic.trim(),
        parts.join("; ")
    );
    if let Some(c) = &l.check {
        if let Some(first) = c.first_right {
            s.push_str(&format!(
                ". Pytanie sprawdzające: pierwsza odpowiedź {}, prób {}{}",
                if first { "dobra" } else { "zła" },
                c.tries,
                match (first, c.right) {
                    (true, _) => "",
                    (false, true) => ", na koniec dobra odpowiedź",
                    (false, false) => ", bez dobrej odpowiedzi",
                }
            ));
        }
        if c.items > 0 {
            s.push_str(&format!(
                ". Na liście „Czy potrafię” zaznaczone {} z {}",
                c.ticked, c.items
            ));
        }
    }
    if l.own {
        s.push_str(". Uczeń ma w tej lekcji materiały dostosowane do siebie");
    }
    s
}

fn work(w: &ReportWork) -> String {
    let state = match w.state.as_str() {
        "missed" => "nieoddana",
        "todo" => "jeszcze do zrobienia",
        "started" => "zaczęta",
        _ if w.points.is_none() => "oddana, jeszcze bez oceny",
        _ => "oddana",
    };
    let mut s = format!("- „{}”: {state}", w.title.trim());
    if let Some(p) = w.points {
        s.push_str(&format!(", {p} z {} pkt", w.max));
    }
    if let Some(m) = w.mark.as_deref().filter(|m| !m.trim().is_empty()) {
        s.push_str(&format!(", ocena {}", m.trim()));
    }
    if let Some(f) = w.feedback.as_deref().filter(|f| !f.trim().is_empty()) {
        let short: String = f.trim().chars().take(300).collect();
        s.push_str(&format!(". Ocena opisowa: {short}"));
    }
    s
}

/// Time on each part over all lessons, the longest first.
fn by_part(lessons: &[ReportLesson]) -> Vec<ReportPart> {
    let mut sums: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for p in lessons.iter().flat_map(|l| &l.parts) {
        let e = sums.entry(&p.part).or_default();
        *e = (e.0 + p.seconds, e.1 + p.opens);
    }
    let mut all: Vec<ReportPart> = sums
        .into_iter()
        .map(|(part, (seconds, opens))| ReportPart {
            part: part.to_string(),
            seconds,
            opens,
        })
        .collect();
    all.sort_by_key(|p| std::cmp::Reverse(p.seconds));
    all
}

fn totals(t: &ReportTask) -> String {
    let parts = by_part(&t.lessons);
    let seconds: u32 = parts.iter().map(|p| p.seconds).sum();
    let mut s = format!(
        "- lekcji: {}, razem {}\n",
        t.lessons.len(),
        minutes(seconds)
    );
    for p in &parts {
        s.push_str(&format!(
            "- {}: {}, otwarcia: {}\n",
            part_name(&p.part),
            minutes(p.seconds),
            p.opens
        ));
    }
    let first: Vec<bool> = t
        .lessons
        .iter()
        .filter_map(|l| l.check.as_ref()?.first_right)
        .collect();
    if !first.is_empty() {
        s.push_str(&format!(
            "- pytania sprawdzające: {}, dobrze za pierwszym razem: {}\n",
            first.len(),
            first.iter().filter(|r| **r).count()
        ));
    }
    let missed = t.works.iter().filter(|w| w.state == "missed").count();
    if missed > 0 {
        s.push_str(&format!("- prac nieoddanych: {missed}\n"));
    }
    s
}

fn facts(t: &ReportTask) -> String {
    let last = |n: usize, max: usize| n.saturating_sub(max);
    let name = |c: &String| NEEDS.iter().find(|n| n.code == c).map(|n| n.name);
    let ticked: Vec<&str> = t.pupil.needs.iter().filter_map(name).collect();
    let mut s = format!(
        "Przedmiot: {}. Klasa: {}.\nZalecenia zaznaczone przez nauczyciela: {}.\n",
        t.subject.trim(),
        t.class.trim(),
        if ticked.is_empty() {
            "brak".to_string()
        } else {
            ticked.join(", ")
        }
    );
    if !t.pupil.note.trim().is_empty() {
        s.push_str(&format!("Notatka nauczyciela: {}\n", t.pupil.note.trim()));
    }
    if let Some(c) = t.pupil.choices {
        let own: Vec<&str> = [
            (c.plain, "prosty język"),
            (c.steps, "instrukcje krok po kroku"),
            (c.large, "większy tekst"),
            (c.focus, "tryb skupienia (jedna część naraz)"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect();
        if !own.is_empty() {
            s.push_str(&format!("Uczeń sam wybiera: {}.\n", own.join(", ")));
        }
    }
    if !t.lessons.is_empty() {
        s.push_str(&format!("\nLekcje w sumie:\n{}", totals(t)));
        s.push_str("\nOstatnie lekcje (od najstarszej):\n");
        for l in &t.lessons[last(t.lessons.len(), MAX_LESSONS)..] {
            s.push_str(&lesson(l));
            s.push('\n');
        }
    }
    if !t.works.is_empty() {
        s.push_str("\nPrace domowe i sprawdziany (od najstarszej):\n");
        for w in &t.works[last(t.works.len(), MAX_WORKS)..] {
            s.push_str(&work(w));
            s.push('\n');
        }
    }
    s
}

/// The codes a suggestion may name: what is not ticked can be added, what is ticked removed.
fn changes(t: &ReportTask) -> String {
    let of = |ticked: bool| {
        NEEDS
            .iter()
            .filter(|n| t.pupil.needs.iter().any(|x| x == n.code) == ticked)
            .map(|n| format!("{} ({})", n.code, n.name))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (add, remove) = (of(false), of(true));
    let mut s = format!("dodać (add) można: {add}");
    if !remove.is_empty() {
        s.push_str(&format!("; usunąć (remove) można: {remove}"));
    }
    s
}

fn schema(suggestions: usize) -> Value {
    let codes: Vec<&str> = NEEDS.iter().map(|n| n.code).collect();
    let one = json!({ "type": "object", "additionalProperties": false, "required": ["need", "change", "reason"],
        "properties": { "need": { "type": "string", "enum": codes },
            "change": { "type": "string", "enum": ["add", "remove"] }, "reason": { "type": "string" } } });
    json!({ "type": "object", "additionalProperties": false, "required": ["summary", "suggestions"],
        "properties": { "summary": { "type": "string" },
            "suggestions": { "type": "array", "items": one, "minItems": 0, "maxItems": suggestions } } })
}

/// Summarise how one pupil learns.
pub async fn run_report(p: &Provider, t: &ReportTask) -> Result<ReportResult, PipelineError> {
    let data = facts(t);
    let ideas = if may_suggest(t) { MAX_SUGGESTIONS } else { 0 };
    let first = format!(
        "Dane o jednym uczniu z Planera:\n\n{data}\nPrzygotuj dla nauczyciela:\n\
- summary: od 3 do 5 pełnych zdań „jak się uczy”: z czym uczeń pracuje najdłużej i najkrócej; jak idą pytania \
sprawdzające i prace (także nieoddane); gdzie widać trudność, jeśli dane ją pokazują; jedna konkretna rzecz, którą \
nauczyciel może zrobić na następnej lekcji. Pisz „uczeń” w trzeciej osobie. Nie licz średnich. Nie pisz o trudnościach \
ani potrzebach, których dane nie pokazują - gdy wyniki są dobre, napisz, że są dobre. Krótki czas nie znaczy, że coś \
jest za trudne.{}\n\
- suggestions: {}",
        if ideas == 0 {
            " Danych jest jeszcze mało - napisz to wprost."
        } else {
            ""
        },
        if ideas == 0 {
            "pusta lista.".to_string()
        } else {
            format!(
                "najwyżej {ideas} zmiany w zaleceniach, tylko gdy wynikają z kilku lekcji albo z prac; inaczej pusta \
lista. {}. reason: jedno zdanie, na jakich danych opierasz tę zmianę.",
                changes(t)
            )
        }
    );
    let top = by_part(&t.lessons);
    let mut req = Request {
        tier: Tier::Lessons,
        system: SYSTEM.into(),
        user: first.clone(),
        schema: schema(ideas),
        max_tokens: 1_200,
        hint: Hint::PupilReport {
            lessons: t.lessons.len(),
            top: top.first().map(|p| part_name(&p.part).to_string()),
            needs: t.pupil.needs.clone(),
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            req.user = format!("{first}\n\nPoprzednia odpowiedź miała błąd: {last}. Popraw go.");
        }
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<ReportDraft>(&c.text)
            .map_err(|e| e.to_string())
            .and_then(|d| fit(d, &t.pupil.needs, &first))
        {
            Ok(mut draft) => {
                draft.suggestions.truncate(ideas);
                return Ok(ReportResult { draft, usage });
            }
            Err(e) => last = e,
        }
        tracing::warn!(attempt, error = %last, "pupil's summary rejected");
    }
    Err(PipelineError::Invalid(last))
}

#[cfg(test)]
#[path = "pupil_report_tests.rs"]
mod tests;
