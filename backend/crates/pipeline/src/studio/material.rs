//! Material task: one material of the pack, built from the approved proposal.

use super::{prompts, prompts_item, schemas};
use crate::{ATTEMPTS, PipelineError};
use domain::generation::Usage;
use domain::studio::{MaterialResult, MaterialTask, validate_material};
use llm::{Hint, Provider, Request, Tier};

pub(super) fn user(task: &MaterialTask) -> String {
    format!("{}{}{}", head(task), part(task), format_note(task))
}

/// What only the request with this schema says: the full note's named fields (`note.rs`) and the
/// usual worksheet's three lists (`worksheet.rs`). The pack
/// for the teacher's chat has its own schema, so `part` does not.
fn format_note(task: &MaterialTask) -> String {
    match (task.kind.as_str(), counted(task)) {
        ("note", Some("standard")) => super::note::ASK.into(),
        ("worksheet", Some("standard")) => super::worksheet::ask(task),
        _ => String::new(),
    }
}

/// The wzór whose counts go to the schema; none when the teacher's words may ask for others.
fn counted(task: &MaterialTask) -> Option<&str> {
    let style = task.input.settings.styles.get(&task.kind);
    if task.revision.is_some() || style.is_some_and(|s| !s.note.trim().is_empty()) {
        return None;
    }
    let preset = style.map_or("", |s| s.preset.as_str());
    Some(if preset.is_empty() {
        "standard"
    } else {
        preset
    })
}

/// Phase 22: what every material of the lesson shares - the brief, the approved proposal and the
/// materials already made. Said once in the pack prompt for the teacher's chat (`pack.rs`).
pub(super) fn head(task: &MaterialTask) -> String {
    head_with(task, prompts_item::RELATED_CHARS)
}

pub(super) fn head_with(task: &MaterialTask, related_chars: usize) -> String {
    format!(
        "{}{}\nZatwierdzona propozycja lekcji (JSON):\n{}\n{}\n",
        prompts::brief(&task.context, &task.input, &task.sources),
        prompts::culture_rule(prompts::culture_wanted(
            &task.input,
            Some(&task.proposal),
            task.revision.as_ref().map_or("", |r| r.note.as_str()),
        )),
        serde_json::to_string(&task.proposal).unwrap_or_default(),
        prompts_item::related(&task.related, related_chars),
    )
}

/// Phase 22: what this material asks for - its instructions, wzór and the "Popraw" note.
pub(super) fn part(task: &MaterialTask) -> String {
    let mut s = format!(
        "Przygotuj materiał: {}\n{}\nMateriał musi być spójny z propozycją: te same cele, kryteria, fazy, przykłady i dane liczbowe.",
        task.kind,
        prompts::material(&task.kind)
    );
    // 2026-12-15: the minutes the lesson has for the worksheet, before the teacher's own words.
    s.push_str(&super::worksheet::time(task));
    // Phase 21 (the pilot teacher: "wybierz wzór"): the teacher's wzór of this material.
    s.push_str(&domain::studio::styles::prompt(
        &task.kind,
        task.input.settings.styles.get(&task.kind),
    ));
    // Phase 21: "Popraw" - the next version of the current one, changed as the teacher asks.
    if let Some(r) = &task.revision {
        s.push_str(&format!(
            "\nTo jest poprawka istniejącego materiału. Uwaga nauczyciela: {}\nPoprzednia wersja (JSON):\n{}\nZmień to, czego dotyczy uwaga; resztę zachowaj bez zmian.",
            r.note.trim(),
            serde_json::to_string(&r.previous).unwrap_or_default()
        ));
    }
    s
}

/// Phase 22 E3: the schema with the counts of the teacher's wzór (`schemas::material_counted`),
/// unless a "Jak ma wyglądać?" or "Popraw" note may ask for other ones - Bielik follows the
/// counts of a grammar, not those of a prompt.
pub(super) fn schema(task: &MaterialTask) -> serde_json::Value {
    match counted(task) {
        Some(preset) => {
            let mut s = schemas::material_counted(&task.kind, preset);
            super::worksheet::fewer(task, &mut s);
            s
        }
        None => schemas::material(&task.kind),
    }
}

/// The material's prompt again, with why the last answer was not taken (at the end, so a local
/// model's prompt cache still holds everything before it). After an answer that broke off, the
/// materials already made are named in fewer words: more of the context is left for the answer.
pub(super) fn retry_user(task: &MaterialTask, reason: &str) -> String {
    let request = if reason == CUT {
        format!(
            "{}{}{}",
            head_with(task, prompts_item::RELATED_SHORT),
            part(task),
            format_note(task)
        )
    } else {
        user(task)
    };
    format!(
        "{request}\n\nTwoja poprzednia odpowiedź nie przeszła sprawdzenia ({reason}). Przygotuj materiał jeszcze raz \
i popraw ten błąd."
    )
}

/// Run the material task; the content is validated against the kind's shape.
pub async fn run_material(
    p: &Provider,
    task: &MaterialTask,
) -> Result<MaterialResult, PipelineError> {
    // Phase 21: the registry says which kinds need the stronger tier (answers, points, formulas).
    let careful = domain::studio::kind_of(&task.kind).is_some_and(|k| k.careful);
    let tier = if careful {
        Tier::Outline
    } else {
        Tier::Lessons
    };
    let mut req = Request {
        tier,
        system: prompts::SYSTEM.into(),
        user: user(task),
        schema: schema(task),
        max_tokens: 12_000,
        hint: Hint::StudioMaterial {
            // The demo shows the teacher's note in the new version, so it does differ.
            topic: match &task.revision {
                Some(r) => format!("{} (po uwadze: {})", task.input.topic, r.note.trim()),
                None => task.input.topic.clone(),
            },
            kind: task.kind.clone(),
        },
    };
    let mut usage = Usage::default();
    // 2026-12-14: a local model writes the full note a section at a time (`note_parts.rs`). When
    // that does not work out, the one request below is still a good note.
    if p.is_local() && task.kind == "note" && counted(task) == Some("standard") {
        match super::note_parts::written(p, task, &mut usage).await {
            Ok(v) => {
                let content = super::fit::fitted(&task.kind, v);
                match validate_material(&task.kind, &content) {
                    Ok(()) => return Ok(MaterialResult { content, usage }),
                    Err(e) => tracing::warn!(error = %e, "note in sections rejected"),
                }
            }
            Err(PipelineError::Invalid(e)) => {
                tracing::warn!(error = %e, "note in sections rejected");
            }
            Err(e) => return Err(e),
        }
    }
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            // Phase 22 E3 (real-model check): the same request gave Bielik the same rejected
            // exit ticket three times; the reason makes the next attempt a different one.
            req.user = retry_user(task, &last);
        }
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<serde_json::Value>(&c.text) {
            Ok(v) => {
                let mut content = super::fit::fitted(&task.kind, v);
                super::fit::drop_repeated_tasks(&task.kind, &mut content);
                // Not where the teacher's own words may set other times.
                if task.kind == "quiz" && counted(task).is_some() {
                    super::twins::short_quiz(&mut content);
                }
                if task.kind == "worksheet" && counted(task).is_some() {
                    super::worksheet::fit_time(task.proposal.work_minutes(), &mut content);
                }
                match validate_material(&task.kind, &content)
                    .and_then(|()| filled(&task.kind, &content))
                {
                    // Phase 27 (the pilot teacher's test 3: "Popraw i żadna zmiana się nie pojawiła"): the
                    // same content again is not a correction.
                    Ok(())
                        if task
                            .revision
                            .as_ref()
                            .is_some_and(|r| r.previous == content) =>
                    {
                        last = UNCHANGED.into();
                    }
                    Ok(()) => {
                        super::repair::questions(
                            p,
                            &task.kind,
                            &task.context,
                            &task.input,
                            &mut content,
                            &mut usage,
                        )
                        .await;
                        super::twins::apart(p, task, &mut content, &mut usage).await;
                        return Ok(MaterialResult { content, usage });
                    }
                    Err(e) => last = e,
                }
            }
            Err(e) if e.is_eof() => last = CUT.into(),
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, kind = %task.kind, error = %last, "studio material rejected");
    }
    if last == UNCHANGED {
        return Err(PipelineError::Unchanged);
    }
    Err(PipelineError::Invalid(last))
}

/// Phase 27 (the real-model run of the pilot teacher's test 4, 2026-12-14): Bielik gave a lesson plan with its
/// goals and no step at all, and it passed as a good one. The material's main list must hold
/// something; a note made of a glossary only has no sections.
pub(super) fn filled(kind: &str, content: &serde_json::Value) -> Result<(), String> {
    let list = domain::studio::kind_of(kind).map_or("", |k| k.items.0);
    let empty = content
        .get(list)
        .and_then(|l| l.as_array())
        .is_some_and(Vec::is_empty);
    if kind != "note" && empty {
        return Err(format!(
            "lista {list} jest pusta - wpisz w niej elementy materiału"
        ));
    }
    Ok(())
}

/// 2026-12-14 (final check of 059, Bielik with an 8k context): the answer filled the model's
/// context and broke off mid-sentence; asked again the same way it broke off three times.
pub(super) const CUT: &str = "odpowiedź była za długa i urwała się przed końcem - napisz wyraźnie krócej, najwyżej połowę tej długości";

/// Why an answer equal to the current version is asked for again (also told to the model).
pub(super) const UNCHANGED: &str =
    "materiał jest taki sam jak poprzednia wersja - uwaga nauczyciela nie została uwzględniona";
