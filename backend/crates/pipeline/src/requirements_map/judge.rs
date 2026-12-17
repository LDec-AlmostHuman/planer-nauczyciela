//! Step 1 of the requirements map (2026-11-10, rehearsal of 2HR on Bielik 11B): which of the
//! class's requirements does this unit develop at all? One short question per requirement -
//! "tak", "częściowo" or "nie" - with the unit's lessons as the same (cached) prefix. A small model
//! answers such a three-way question reliably: in the rehearsal it ruled out BHP, the foreign
//! language and the law for a unit on marketing research and kept the research requirements (5.x),
//! where a choice among all 46 had leaned on the top of the list. Step 2 (`run_map`) then chooses
//! per lesson from this shortlist only.
//!
//! Same evening, unit 1 (data, Excel, Access - hardly in PGF.08): with three levels 27 of 46 were
//! "częściowo" and Excel lessons got "psychologia reklamy". Now four levels: "słabo" takes the
//! loose links, and only "tak" and "częściowo" make the shortlist - "słabo" only when nothing
//! better is there. An empty shortlist leaves the unit's lessons without requirements, which is
//! the honest answer for a unit outside the podstawa.
//!
//! Phase 25 step 10 (2026-12-12): a list longer than `areas::AREA_FIRST` is asked area by area
//! first (`areas`): the areas' shortlist (the same rule as the requirements') is asked about
//! requirement by requirement, each question naming its area; the rest is "nie" unasked.
//!
//! Phase 25 B5 (2026-12-12; the user: "Cap the shortlist"): on edukacja wczesnoszkolna Bielik on
//! the CPU kept 120 requirements, so the lesson step's first prompt took 25 minutes (one dział of
//! five lessons, 51 minutes in all). A local model's shortlist keeps at most `LOCAL_SHORTLIST`,
//! the judge's best answers first (`capped`); a cloud model keeps it whole. A weaker match can be
//! missed - the price of the time saved.
//!
//! Same day, the rehearsal of the cap (EW, the same dział): 28 minutes instead of 51, but the
//! judge had said "częściowo" to 115 of 117, and filling the 40 in the document's order took 38
//! from area 1 (polonistyczna) alone - the maths lesson got no requirement, the nature walk
//! polonistyczna ones. So within a level the cap goes round the headings: the first of each
//! heading, then the second of each, and so on (`capped`); a stronger area breaks ties within a
//! round. The heading is the one the requirement stands under (1.3.a: 1.3), not its area (1):
//! round the areas, Bielik gave every lesson its own subject, but the song lesson only movement -
//! music (8.4, 8.5) comes late in its area. Replayed on the judge's answers of both runs, the
//! cap kept 6-7 of the 15 tags the model had chosen from the whole list in the document's order,
//! 9 round the areas, 10 round the headings; what it loses is a heading's third requirement, not
//! a heading.

use super::areas::{self, Area};
use crate::{ATTEMPTS, PipelineError, prompts, prompts_podstawa};
use domain::generation::{ClassContext, LessonDraft, Unit, Usage};
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;
use serde_json::{Value, json};

/// The answers, strongest first; the shortlist takes "tak" and "częściowo" (see the module note).
pub const ANSWERS: [&str; 4] = ["tak", "częściowo", "słabo", "nie"];
/// Output tokens of one answer.
pub const ANSWER_TOKENS: u64 = 8;
/// Phase 25 B5: most requirements a local model's lesson step chooses from (see the module note).
pub const LOCAL_SHORTLIST: usize = 40;

#[derive(Deserialize)]
struct RawJudge {
    ocena: String,
}

/// The answer's schema.
pub fn schema() -> Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["ocena"],
        "properties": { "ocena": { "type": "string", "enum": ANSWERS } }
    })
}

/// The class and the unit's lessons - the start of every question about the unit, so the model
/// server reads it once (its prompt cache), for the areas and the requirements alike.
fn head(c: &ClassContext, unit: &Unit, lessons: &[LessonDraft]) -> String {
    let list: Vec<String> = lessons
        .iter()
        .enumerate()
        .map(|(k, l)| {
            let goals: Vec<&str> = l.objectives.iter().take(2).map(String::as_str).collect();
            format!("{}. {} - cele: {}", k + 1, l.topic, goals.join("; "))
        })
        .collect();
    format!(
        "Klasa:\n{}\nDział {} \"{}\" - lekcje:\n{}\n\n",
        prompts::base_facts(c),
        unit.index,
        unit.title,
        list.join("\n")
    )
}

/// The prompt: all but the last line is the same for every requirement of the unit. A long
/// list's requirement names its area (`areas`): the same words stand in several of them.
pub fn user(
    c: &ClassContext,
    unit: &Unit,
    lessons: &[LessonDraft],
    requirement: &str,
    area: Option<&str>,
) -> String {
    let area = area.map_or(String::new(), |a| format!(" (obszar: {a})"));
    format!(
        "{}Zadanie: dostaniesz jedno wymaganie z podstawy programowej. Oceń, czy lekcje tego działu rozwijają je \
u uczniów: tak - wyraźnie (to temat lub cel którejś lekcji); częściowo - lekcje ćwiczą wyraźny fragment \
tego wymagania; słabo - tylko luźny, ogólny związek; nie - lekcje go nie dotyczą. Odpowiedz w polu ocena.\n\n\
Wymaganie{}: {}",
        head(c, unit, lessons),
        area,
        prompts_podstawa::short(requirement)
    )
}

/// An area's prompt (`areas`): the same start, then the area with its parts' titles.
pub fn area_user(c: &ClassContext, unit: &Unit, lessons: &[LessonDraft], area: &Area) -> String {
    let parts = if area.parts.is_empty() {
        String::new()
    } else {
        format!(" (w tym: {})", area.parts.join("; "))
    };
    format!(
        "{}Zadanie: dostaniesz jeden obszar podstawy programowej. Oceń, czy lekcje tego działu rozwijają \
u uczniów cokolwiek z tego obszaru: tak - wyraźnie (to temat lub cel którejś lekcji); częściowo - lekcje \
ćwiczą wyraźny fragment tego obszaru; słabo - tylko luźny, ogólny związek; nie - lekcje go nie dotyczą. \
Odpowiedz w polu ocena.\n\nObszar: {}{}",
        head(c, unit, lessons),
        area.title,
        parts
    )
}

/// One answer (index into `ANSWERS`); an unusable one counts as `fallback`.
async fn ask(
    p: &Provider,
    req: &Request,
    usage: &mut Usage,
    fallback: usize,
    what: &str,
) -> Result<usize, PipelineError> {
    for attempt in 1..=ATTEMPTS {
        let a = p.complete(req).await?;
        usage.input_tokens += a.input_tokens;
        usage.output_tokens += a.output_tokens;
        match serde_json::from_str::<RawJudge>(&a.text) {
            Ok(j) => {
                tracing::debug!(code = %what, answer = %j.ocena, "requirement judged");
                return Ok(ANSWERS
                    .iter()
                    .position(|a| *a == j.ocena)
                    .unwrap_or(fallback));
            }
            Err(e) => {
                tracing::warn!(attempt, code = %what, error = %e, "requirement judgement rejected")
            }
        }
    }
    Ok(fallback)
}

/// Indices of the class's requirements the unit develops: "tak" and "częściowo", else "słabo",
/// else none; at most `cap` of them (`capped`).
/// `step` and `steps` count the progress across both steps of the map.
#[allow(clippy::too_many_arguments)]
pub async fn relevant(
    p: &Provider,
    c: &ClassContext,
    unit: &Unit,
    lessons: &[LessonDraft],
    areas: &[Area],
    steps: u32,
    lesson_tokens: u64,
    cap: Option<usize>,
) -> Result<(Vec<usize>, Usage), PipelineError> {
    let total = c.podstawa.len();
    let mut usage = Usage::default();
    // Phase 25 step 10: the areas of a long list first; only the areas' shortlist is asked about
    // requirement by requirement. An unusable answer counts as "częściowo" (kept).
    let before = areas.len();
    let mut area_level = Vec::with_capacity(before);
    for (k, a) in areas.iter().enumerate() {
        llm::progress::set_step(k as u32 + 1, steps);
        llm::progress::set_label(
            Some("requirements_unit"),
            Some(
                ANSWER_TOKENS * (before - k + total) as u64 + lesson_tokens * lessons.len() as u64,
            ),
        );
        let req = Request {
            tier: Tier::Lessons,
            system: prompts::SYSTEM.into(),
            user: area_user(c, unit, lessons, a),
            schema: schema(),
            max_tokens: 30,
            hint: Hint::AreaJudge { area: k as u32 + 1 },
        };
        area_level.push(ask(p, &req, &mut usage, 1, &format!("obszar {}", a.title)).await?);
    }
    let skip = areas::skipped(areas, &shortlist(&area_level), total);
    let of = areas::area_of(areas, total);
    // Level of each requirement (index into `ANSWERS`).
    let mut level = Vec::with_capacity(total);
    for (i, r) in c.podstawa.iter().enumerate() {
        if skip[i] {
            level.push(ANSWERS.len() - 1);
            continue;
        }
        llm::progress::set_step((before + i) as u32 + 1, steps);
        // What is left to ask: the skipped requirements cost nothing.
        let left = skip[i..].iter().filter(|s| !**s).count();
        llm::progress::set_label(
            Some("requirements_unit"),
            Some(ANSWER_TOKENS * left as u64 + lesson_tokens * lessons.len() as u64),
        );
        let req = Request {
            tier: Tier::Lessons,
            system: prompts::SYSTEM.into(),
            user: user(
                c,
                unit,
                lessons,
                &r.text,
                of[i].map(|k| areas[k].title.as_str()),
            ),
            schema: schema(),
            max_tokens: 30,
            hint: Hint::RequirementsJudge {
                requirement: i as u32 + 1,
            },
        };
        // An unusable answer counts as "częściowo": step 2 decides.
        level.push(ask(p, &req, &mut usage, 1, &r.code).await?);
    }
    // The level of each requirement's area breaks ties within a round (none asked: "tak").
    let by_area: Vec<usize> = of.iter().map(|a| a.map_or(0, |k| area_level[k])).collect();
    let heads: Vec<&str> = c.podstawa.iter().map(|r| heading(&r.code)).collect();
    Ok((
        capped(shortlist(&level), &level, &by_area, &heads, cap),
        usage,
    ))
}

/// The heading a requirement stands under: its code without the last number or letter ("1.3.a":
/// "1.3", "ZR I.1.3": "ZR I.1" - zakres rozszerzony goes its own round).
pub fn heading(code: &str) -> &str {
    code.rsplit_once('.').map_or(code, |(h, _)| h)
}

/// Phase 25 B5: at most `cap` of the shortlist (see the module note) - the stronger answers
/// first ("tak" before "częściowo"); within a level round the headings (`heads`): the first of
/// each, then the second of each…; within a round the stronger answer about the area,
/// then the document's order. Given back in the document's order; no cap: the whole shortlist.
pub fn capped(
    keep: Vec<usize>,
    level: &[usize],
    area_level: &[usize],
    heads: &[&str],
    cap: Option<usize>,
) -> Vec<usize> {
    let Some(cap) = cap.filter(|c| keep.len() > *c) else {
        return keep;
    };
    // The round of each kept requirement: its place among the kept ones of its heading and level.
    let mut seen: std::collections::HashMap<(usize, &str), usize> = Default::default();
    let mut ranked: Vec<(usize, usize, usize, usize)> = keep
        .iter()
        .map(|&i| {
            let n = seen
                .entry((level[i], heads.get(i).copied().unwrap_or("")))
                .or_insert(0);
            *n += 1;
            (level[i], *n, area_level.get(i).copied().unwrap_or(0), i)
        })
        .collect();
    ranked.sort_unstable();
    let mut out: Vec<usize> = ranked.into_iter().take(cap).map(|r| r.3).collect();
    out.sort_unstable();
    out
}

/// The shortlist from the levels: "tak" and "częściowo", else "słabo", else nothing.
pub fn shortlist(level: &[usize]) -> Vec<usize> {
    let pick = |max: usize, min: usize| -> Vec<usize> {
        (0..level.len())
            .filter(|i| level[*i] >= min && level[*i] <= max)
            .collect()
    };
    let strong = pick(1, 0);
    if strong.is_empty() {
        pick(2, 2)
    } else {
        strong
    }
}
