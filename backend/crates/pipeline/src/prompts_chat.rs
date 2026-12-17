//! Phase 22 (B5, the pilot teacher's prototype: the rozkład in the teacher's own ChatGPT or Claude chat): the
//! lessons prompt for the chat. The model pipeline writes a dział in parts and matches the
//! podstawa's requirements afterwards (built for Bielik's 8k context); a chat model takes a whole
//! dział - or several działy in one answer - with the requirement codes inline. The facts and
//! rules are those of `prompts::lessons_user`, so the chat and the assistant plan alike.

use crate::lesson_steps::{CONTINUES_RULE, STEPS_RULE};
use crate::lessons_parts::{Part, ends_unit, task_line};
use crate::prompts::{
    CULTURE_REFS, class_facts_full, lesson_extras, readings_hint, requirements_inline,
};
use domain::generation::{ClassContext, Outline, Unit};

/// One dział asked for: the unit, the whole of it as one part, and its fixed topics (an
/// imported rozkład).
pub struct UnitAsk<'a> {
    /// The dział.
    pub unit: &'a Unit,
    /// All its lessons.
    pub part: Part,
    /// `lessons::fixed_topics` of the dział (empty when the model chooses the topics).
    pub fixed: String,
}

/// The pack's field of a dział ("dzial_3").
pub fn unit_key(index: u32) -> String {
    format!("dzial_{index}")
}

fn ask(a: &UnitAsk) -> String {
    format!(
        "{}\nCele działu: {}\n{}{}",
        task_line(a.unit, &a.part),
        a.unit.goals.join("; "),
        a.unit
            .milestone
            .as_ref()
            .filter(|_| ends_unit(a.unit, &a.part))
            .map(|m| format!("Ostatnia lekcja działu: {} ({}).\n", m.title, m.kind))
            .unwrap_or_default(),
        a.fixed
    )
}

/// The user text: the class with its podstawa, the teacher's prompt, the plan with the asked
/// działy marked, what to write for each of them, and the lessons' rules.
pub fn lessons_chat_user(
    c: &ClassContext,
    prompt: &str,
    outline: &Outline,
    asks: &[UnitAsk],
) -> String {
    let marked = |u: &Unit| asks.iter().any(|a| a.unit.index == u.index);
    // Phase 25 B3: the reading lists' items nearest the asked działy.
    let words: String = asks
        .iter()
        .map(|a| format!("{} {} ", a.unit.title, a.unit.goals.join(" ")))
        .collect();
    let plan: Vec<String> = outline
        .units
        .iter()
        .map(|u| {
            let mark = if marked(u) { "-> " } else { "   " };
            format!("{mark}{}. {} ({} lekcji)", u.index, u.title, u.lessons)
        })
        .collect();
    let body = match asks {
        [one] => ask(one),
        many => {
            let keys: Vec<String> = many.iter().map(|a| unit_key(a.unit.index)).collect();
            let mut s = format!(
                "Rozpisz w jednej odpowiedzi działy oznaczone strzałką ({}). Odpowiedz jednym obiektem JSON, w \
którym każdy dział jest polem dzial_N (N - numer działu) z tablicą lessons. Działy mają być spójne ze sobą i nie \
powtarzać tematów.\n",
                keys.join(", ")
            );
            for a in many {
                s.push_str(&format!("\n### {}\n{}", unit_key(a.unit.index), ask(a)));
            }
            s
        }
    };
    format!(
        "Klasa:\n{}\nPolecenie nauczyciela:\n\"\"\"\n{}\n\"\"\"\n\nPlan roku:\n{}\n\n{}\n\
Dla każdej lekcji podaj: temat i 2-4 cele operacyjne (\"Uczeń ...\"). {}{}{}{}\
Lekcje mają tworzyć spójną całość i nie powtarzać tematów.{}{}",
        class_facts_full(c),
        prompt.trim(),
        plan.join("\n"),
        body.trim_end(),
        STEPS_RULE,
        CONTINUES_RULE,
        lesson_extras(c),
        CULTURE_REFS,
        requirements_inline(c),
        readings_hint(c, &words),
    )
}
