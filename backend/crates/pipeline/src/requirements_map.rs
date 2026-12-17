//! Podstawa requirements matched to the lessons of a unit by meaning (2026-11-10, user: "should be
//! picked by meaning so we have matching output to the whole"). In the kit rehearsal Bielik, asked
//! for codes inside each lesson, took them in list order. Now the lessons are written first; then
//! one request sees the whole unit (every topic with its goals) and gives each lesson 1-3 codes
//! with a short reason written before them. The grammar allows only the class's own codes. The
//! stages follow from the order: a code's first lesson introduces it, later lessons practise it,
//! and the unit's test lesson checks every requirement the unit worked on.
//!
//! 2026-11-10 (full-year rehearsal of 2HR, 90 lessons): one answer for the whole unit still walked
//! the list - units 1, 2, 6 and 9 got 1.1, 1.2, 1.3, 2.1, 2.2 ... lesson after lesson - and the
//! answer for a 9-lesson unit ran out of tokens (no requirements at all). So now each lesson is
//! one short request: the same prefix (class, requirement list, the unit's topics, the task -
//! cached by llama.cpp, only the last line is read anew) and the lesson to match. And the model
//! picks the requirement by its words, not by a code number: the grammar offers the requirement
//! texts, the code is looked up afterwards. A one-lesson answer cannot walk a list.
//!
//! Checked on the rehearsal's lessons (same day): no more list order, but Bielik still leaned on the
//! first lines of 46 ("posługuje się podstawowymi pojęciami z zakresu reklamy" for most lessons),
//! although its reasons were right. So the map now has two steps: `judge` asks, requirement by
//! requirement, whether the unit develops it at all ("tak", "częściowo", "nie"), and each lesson
//! chooses only among the kept ones. In unit 3 (marketing research) the research requirements
//! (5.x) then went to the research lessons. About 5 s per requirement and 40 s per lesson on a CPU.

mod areas;
mod judge;
mod stages;

use crate::{ATTEMPTS, PipelineError, prompts, prompts_podstawa};
use domain::generation::{ClassContext, LessonDraft, Unit, Usage};
use domain::plan::curriculum::OfficialRequirement;
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;
use serde_json::{Value, json};
pub use stages::tags;

/// Output tokens of one lesson's answer (a short reason and 1-3 requirement texts).
const LESSON_TOKENS: u64 = 90;
/// Characters of the reason (the grammar holds it to this, so the answer is never cut off).
const REASON_CHARS: u64 = 160;

#[derive(Deserialize)]
struct RawMatch {
    #[serde(default)]
    requirements: Vec<String>,
}

/// What the model chooses from, with the code each choice stands for: the requirement texts as the
/// prompt shows them; a text that repeats gets its code, so every choice is unique.
pub fn choices(official: &[OfficialRequirement]) -> Vec<(String, String)> {
    let texts: Vec<String> = official
        .iter()
        .map(|r| prompts_podstawa::short(&r.text))
        .collect();
    official
        .iter()
        .zip(&texts)
        .map(|(r, t)| {
            let twice = texts.iter().filter(|x| *x == t).count() > 1;
            let choice = if twice {
                format!("{t} ({})", r.code)
            } else {
                t.clone()
            };
            (choice, r.code.clone())
        })
        .collect()
}

/// The answer's schema: a short reason first, then 0-3 requirements from the list (none when
/// nothing fits, e.g. an organisational lesson).
pub fn schema(choices: &[String]) -> Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["reason", "requirements"],
        "properties": {
            "reason": { "type": "string", "maxLength": REASON_CHARS },
            "requirements": { "type": "array", "maxItems": 3,
                "items": { "type": "string", "enum": choices } } }
    })
}

/// The prompt: everything but the last line is the same for all lessons of the unit.
fn user(c: &ClassContext, unit: &Unit, lessons: &[LessonDraft], i: usize, list: &str) -> String {
    let topics: Vec<String> = lessons
        .iter()
        .enumerate()
        .map(|(k, l)| format!("{}. {}", k + 1, l.topic))
        .collect();
    let l = &lessons[i];
    let goals: Vec<&str> = l.objectives.iter().take(3).map(String::as_str).collect();
    format!(
        "Klasa:\n{}\nWymagania podstawy programowej, które rozwija ten dział (do wyboru):\n{}\n\nDział {} \"{}\" - lekcje:\n{}\n\n\
Zadanie: dla podanej niżej lekcji wybierz z listy wymagań 0-3, które ta lekcja naprawdę rozwija - według jej \
tematu i celów; kolejność listy nie ma znaczenia. Jeśli żadne nie pasuje do treści lekcji (np. lekcja \
organizacyjna), zostaw pustą listę. Lekcja ćwiczeń lub utrwalenia dostaje wymagania lekcji, które \
utrwala; lekcja zaliczeniowa - wymagania, które sprawdza. Najpierw w polu reason napisz krótko (do 12 słów), \
czego uczy ta lekcja, potem w polu requirements przepisz dokładnie wybrane wymagania z listy.\n\n\
Lekcja {}: {} - cele: {}",
        prompts::base_facts(c),
        list,
        unit.index,
        unit.title,
        topics.join("\n"),
        i + 1,
        l.topic,
        goals.join("; ")
    )
}

/// Match the unit's requirements: the unit's shortlist (`judge`), then lesson by lesson; returns
/// the codes per lesson (empty for a lesson whose answers were all unusable).
pub async fn run_map(
    p: &Provider,
    c: &ClassContext,
    unit: &Unit,
    lessons: &[LessonDraft],
) -> Result<(Vec<Vec<String>>, Usage), PipelineError> {
    let n = lessons.len();
    // Phase 25 step 10: a long list's areas are asked first (`areas`), and the lesson step's
    // list is grouped under them.
    let areas = areas::areas(c);
    let before = areas.len() + c.podstawa.len();
    let steps = (before + n) as u32;
    // Phase 25 B5: a local model's lesson step chooses from a capped shortlist.
    let cap = p.is_local().then_some(judge::LOCAL_SHORTLIST);
    let (keep, mut usage) =
        judge::relevant(p, c, unit, lessons, &areas, steps, LESSON_TOKENS, cap).await?;
    let all = choices(&c.podstawa);
    let pairs: Vec<(String, String)> = keep.iter().map(|i| all[*i].clone()).collect();
    let list: Vec<String> = pairs.iter().map(|(t, _)| t.clone()).collect();
    let shown = areas::block(&areas, &keep, &list);
    let mut out = vec![Vec::new(); n];
    if list.is_empty() {
        // The unit lies outside the podstawa: its lessons stay without requirements.
        llm::progress::set_step(0, 0);
        llm::progress::set_label(None, None);
        return Ok((out, usage));
    }
    for (i, mine) in out.iter_mut().enumerate() {
        llm::progress::set_step((before + i) as u32 + 1, steps);
        llm::progress::set_label(Some("requirements"), Some(LESSON_TOKENS * (n - i) as u64));
        let req = Request {
            tier: Tier::Lessons,
            system: prompts::SYSTEM.into(),
            user: user(c, unit, lessons, i, &shown),
            schema: schema(&list),
            max_tokens: 400,
            hint: Hint::RequirementsMap {
                lesson: i as u32 + 1,
                choices: list.clone(),
            },
        };
        for attempt in 1..=ATTEMPTS {
            let r = p.complete(&req).await?;
            usage.input_tokens += r.input_tokens;
            usage.output_tokens += r.output_tokens;
            tracing::debug!(lesson = i + 1, answer = %r.text, "requirements match");
            match serde_json::from_str::<RawMatch>(&r.text) {
                Ok(m) => {
                    for t in m.requirements {
                        let code = pairs.iter().find(|(x, _)| *x == t).map(|(_, k)| k.clone());
                        if let Some(k) = code
                            && !mine.contains(&k)
                            && mine.len() < 3
                        {
                            mine.push(k);
                        }
                    }
                    break;
                }
                Err(e) => {
                    tracing::warn!(attempt, lesson = i + 1, error = %e, "requirements match rejected")
                }
            }
        }
    }
    llm::progress::set_step(0, 0);
    llm::progress::set_label(None, None);
    Ok((out, usage))
}

#[cfg(test)]
mod tests;
