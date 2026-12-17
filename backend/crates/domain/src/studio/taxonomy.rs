//! Phase 24 A (Phase 20 revision 2, item 12; the user, 2026-12-11: "one shared", "merge into one
//! list"): one taxonomy for "Dostosuj", each option once.
//!
//! Before: "Forma lekcji" (advanced level) and the pilot teacher's "Metoda dydaktyczna" (Phase 21, every
//! level) were two lists for the same thing - how the lesson is organised - and "projekt" was a
//! form, a method and a check type, "warsztaty" a method and an exercise, "debata" and "gra
//! symulacyjna" a form and an exercise, "powtórzenie" a method and a stage. Now:
//! - **Metoda dydaktyczna** ([`METHODS`], or the teacher's own text) - how the lesson is organised;
//! - **Rodzaje ćwiczeń** ([`EXERCISES`]) - what pupils produce;
//! - **Sprawdzenie wiedzy** ([`CHECKS`]);
//! - **Etap** (`knowledge_level`) unchanged.
//!
//! Lessons saved before keep their meaning: [`normalize`] moves the old values into the new lists
//! when a design is read or created.

use super::DesignInput;

/// How the lesson is organised - the pilot teacher's methods and the former lesson forms, each once.
pub const METHODS: [&str; 12] = [
    "theory_example_practice",
    "problem",
    "project",
    "case_study",
    "discussion_teamwork",
    "debate",
    "workshop",
    "flipped",
    "experiment",
    "text_analysis",
    "game",
    "mixed",
];

/// What pupils produce.
pub const EXERCISES: [&str; 4] = ["exercises", "roleplay", "essay", "presentation"];

/// How knowledge is checked.
pub const CHECKS: [&str; 4] = ["none", "questions", "kartkowka", "sprawdzian"];

/// A former lesson form as a method (`new_knowledge` was the expository lesson - "teoria ->
/// przykład -> praktyka"; the other forms kept their codes).
fn form_as_method(form: &str) -> Option<&'static str> {
    match form {
        "new_knowledge" => Some("theory_example_practice"),
        other => METHODS.iter().copied().find(|m| *m == other),
    }
}

/// A former exercise type that is a method now.
fn exercise_as_method(code: &str) -> Option<&'static str> {
    match code {
        "oxford_debate" => Some("debate"),
        "simulation_game" => Some("game"),
        "workshop" => Some("workshop"),
        _ => None,
    }
}

/// True when no method is chosen ("dobierze asystent").
fn no_method(m: &Option<String>) -> bool {
    m.as_deref()
        .is_none_or(|m| m.trim().is_empty() || m == "auto")
}

/// Moves values of the former lists into the one taxonomy. The method the teacher chose wins;
/// a former form, method-like exercise or the "projekt" check fills it only when it is empty -
/// the first one found, in that order. Idempotent; the teacher's own method text stays.
pub fn normalize(i: &mut DesignInput) {
    let s = &mut i.settings;
    // "powtórzenie wiadomości" was a method and a stage - it is the stage "powtarza materiał".
    if s.method.as_deref() == Some("revision") {
        s.method = None;
        i.knowledge_level = "revise".into();
    }
    if let Some(form) = s.form.take()
        && no_method(&s.method)
    {
        s.method = form_as_method(&form).map(str::to_string);
    }
    let mut moved = None;
    s.exercise_types.retain(|e| match exercise_as_method(e) {
        Some(m) => {
            moved.get_or_insert(m);
            false
        }
        None => true,
    });
    if let Some(m) = moved
        && no_method(&s.method)
    {
        s.method = Some(m.into());
    }
    if s.check_type.as_deref() == Some("project") {
        s.check_type = None;
        if no_method(&s.method) {
            s.method = Some("project".into());
        }
    }
}

#[cfg(test)]
#[path = "taxonomy_tests.rs"]
mod tests;
