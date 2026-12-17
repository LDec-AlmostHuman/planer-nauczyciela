//! Proposal task: single design, alternatives ("Pokaż różne możliwości") or a quick tweak.
//!
//! 2026-11-18 (the pilot teacher's test on the M4, Bielik 11B): quick changes ("Prościej", "Więcej
//! przykładów", his own note) left the proposal as it was. The change request came first, then the
//! whole proposal as JSON and then the generic rules of a first proposal - the last thing the model
//! read was not the request, and copying the proposal was the easy way out; nothing noticed that
//! the result was unchanged. Now the proposal comes first, the request last (and once more at the
//! very end), without the generic rules; an unchanged answer is a failed attempt, and after all
//! attempts the teacher is told so (`PipelineError::Unchanged`).

use super::{prompts, schemas};
use crate::{ATTEMPTS, PipelineError};
use catalog::pl;
use domain::generation::Usage;
use domain::studio::{DesignResult, DesignTask, Proposal};
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;

#[derive(Deserialize)]
struct Raw {
    proposals: Vec<Proposal>,
}

pub(super) fn user(task: &DesignTask) -> String {
    let mut s = prompts::brief(&task.context, &task.input, &task.sources);
    s.push_str(prompts::culture_rule(culture(task)));
    let n = task.variants.max(1);
    if let Some(t) = &task.tweak {
        let added = added(task);
        let ask = format!(
            "{}{}{}",
            prompts::tweak(&t.kind),
            if t.note.trim().is_empty() {
                String::new()
            } else {
                format!(" Uwaga nauczyciela: {}", t.note.trim())
            },
            if added.is_empty() {
                String::new()
            } else {
                format!(
                    " Do pakietu dochodzi osobny materiał: {} - zaplanuj w fazach i ćwiczeniach, kiedy uczniowie go \
używają, i wpisz go w materials tych faz.",
                    added
                        .iter()
                        .map(|k| domain::studio::kind_of(k).map_or(*k, |k| k.name))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        );
        s.push_str(&format!(
            "\nObecna propozycja lekcji (JSON):\n{}\n\nZADANIE: popraw tę propozycję. {ask}\n\
Zmień wyraźnie to, czego dotyczy prośba nauczyciela (sformułowania, ćwiczenia, przykłady i działania w fazach \
lekcji); resztę zostaw bez zmian. Nie zwracaj propozycji bez zmian i nie wpisuj do warnings, że otrzymałeś \
polecenie. Fazy lekcji muszą nadal sumować się do {} minut.\nNajważniejsze - prośba nauczyciela: {ask}",
            serde_json::to_string(&t.proposal).unwrap_or_default(),
            task.input.duration
        ));
        return s;
    } else if n > 1 {
        s.push_str(&format!("\nZaproponuj {n} wyraźnie różne sposoby przeprowadzenia tej lekcji (różne formy i ćwiczenia główne), każdy kompletny."));
    } else {
        s.push_str("\nZaproponuj jedną lekcję.");
    }
    s.push_str(&format!(
        "\nFazy lekcji muszą sumować się do {} minut. W pack_scope wybierz materiały spośród: {} - tylko potrzebne do tego przebiegu. \
Scenariusz animacji (animation_script) dodaj tylko wtedy, gdy animacja realnie pomaga osiągnąć cel - inaczej null.\n{}",
        task.input.duration,
        offered(),
        if culture(task) {
            prompts::CULTURE
        } else {
            "Pole culture_refs zostaw puste."
        }
    ));
    s
}

/// Phase 27: references to culture are wanted in this proposal, or were there before the change.
fn culture(task: &DesignTask) -> bool {
    let t = task.tweak.as_ref();
    prompts::culture_wanted(
        &task.input,
        t.map(|t| &t.proposal),
        t.map_or("", |t| t.note.as_str()),
    )
}

/// Phase 27 (the pilot teacher's test 3: "gotowy szablon … w formie oddzielnego pliku", and no change): the
/// materials the teacher's note asks for that the pack does not have yet.
fn added(task: &DesignTask) -> Vec<&'static str> {
    let Some(t) = &task.tweak else {
        return Vec::new();
    };
    let lesson = format!("{}\n{}", task.input.topic, task.input.notes);
    domain::studio::asks::materials(&t.note, &lesson)
        .into_iter()
        .filter(|k| !t.proposal.pack_scope.iter().any(|s| s == k))
        .collect()
}

/// Run the proposal task and normalise the result (duration, scope).
pub async fn run_design(p: &Provider, task: &DesignTask) -> Result<DesignResult, PipelineError> {
    let n = if task.tweak.is_some() {
        1
    } else {
        task.variants.clamp(1, 3)
    };
    let req = Request {
        tier: Tier::Outline,
        system: prompts::SYSTEM.into(),
        user: user(task),
        schema: schemas::proposals(u32::from(n)),
        max_tokens: 6_000 * u32::from(n),
        hint: Hint::StudioDesign {
            topic: task.input.topic.clone(),
            duration: task.input.duration,
            variants: n,
            tweak: task.tweak.as_ref().map(|t| t.kind.clone()),
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<Raw>(&c.text) {
            Ok(raw) if !raw.proposals.is_empty() => {
                // Phase 27: a change keeps the pack the proposal has (the teacher may have edited
                // it) and adds what the note asks for.
                let scope: Vec<String> = match &task.tweak {
                    Some(t) if !t.proposal.pack_scope.is_empty() => t
                        .proposal
                        .pack_scope
                        .iter()
                        .cloned()
                        .chain(added(task).into_iter().map(String::from))
                        .collect(),
                    _ => task.input.settings.pack_scope.clone(),
                };
                let culture = culture(task);
                // Phase 20: the teacher's lesson form is a decision, not the model's choice.
                // Phase 24 A: the form is the chosen method now (from the list or the teacher's
                // own text), so the proposal names it.
                let form = task
                    .input
                    .settings
                    .method
                    .as_deref()
                    .map(str::trim)
                    .filter(|m| *m != "auto" && !m.is_empty());
                let proposals: Vec<Proposal> = raw
                    .proposals
                    .into_iter()
                    .take(usize::from(n))
                    .map(|mut pr| {
                        pr.fit_duration(task.input.duration);
                        if !scope.is_empty() {
                            pr.pack_scope = scope.clone();
                        }
                        pr.normalise_scope();
                        if !culture {
                            pr.culture_refs.clear();
                        }
                        if let Some(f) = form {
                            pr.form = pl::teaching_method(f).0.to_string();
                        }
                        // Phase 25 B3: only the class's lists' texts, whole, at most two.
                        pr.readings = crate::prompts_readings::resolve(
                            &pr.readings,
                            &task.context.podstawa_readings,
                        );
                        pr
                    })
                    .collect();
                if let Some(t) = &task.tweak
                    && proposals.first().is_some_and(|p| same(p, &t.proposal))
                {
                    last = UNCHANGED.into();
                    tracing::warn!(attempt, kind = %t.kind, "studio change returned the proposal unchanged");
                    continue;
                }
                return Ok(DesignResult { proposals, usage });
            }
            Ok(_) => last = "no proposals".into(),
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "studio proposal rejected");
    }
    if last == UNCHANGED {
        return Err(PipelineError::Unchanged);
    }
    Err(PipelineError::Invalid(last))
}

const UNCHANGED: &str = "unchanged";

/// The same proposal, apart from the model's warnings.
fn same(a: &Proposal, b: &Proposal) -> bool {
    let strip = |p: &Proposal| {
        let mut v = serde_json::to_value(p).unwrap_or_default();
        if let Some(o) = v.as_object_mut() {
            o.remove("warnings");
        }
        v
    };
    strip(a) == strip(b)
}

/// Phase 21: the kinds a proposal may choose, from the registry (the teacher's own choice of
/// the pack replaces the model's anyway; the animation is added only when chosen).
fn offered() -> String {
    domain::studio::KINDS
        .iter()
        .filter(|k| k.offered && k.generated && !k.multimedia)
        .map(|k| k.code)
        .collect::<Vec<_>>()
        .join(", ")
}
