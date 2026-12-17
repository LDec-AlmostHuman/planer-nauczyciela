//! A podstawa's reading lists in the prompts (Phase 25 B3, 2026-12-12, the user: "the studio and
//! the year plan suggest texts from them and mark the obligatory ones").
//!
//! Each item is shown with the code a lesson keeps - a catalogue reading's when it is one, so its
//! cover stays - and under its list's heading, which says when the act makes the list obligatory.
//! The obligatory lists come first and whole; of the others (polski LO: 129 items, about 10,000
//! characters - more than a local model's prompt holds beside the rest) only the items nearest
//! the task. The act's notes go with their list ("W każdej klasie obowiązkowo jest poznawana co
//! najmniej jedna pozycja książkowa …").

use domain::plan::readings::{ReadingGroup, ReadingItem};

/// How much of the lists a prompt shows.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Obligatory items at most (None: all) - the nearest the task first.
    pub obligatory: Option<usize>,
    /// Items of the other lists at most.
    pub others: usize,
}

/// The year plan's lessons step: every obligatory item, a dozen of the others.
pub const PLAN: Limits = Limits {
    obligatory: None,
    others: 12,
};

/// The studio's proposal, one lesson in a prompt already holding the requirements and the
/// teacher's sources: the items nearest the lesson.
pub const LESSON: Limits = Limits {
    obligatory: Some(12),
    others: 6,
};

/// The lists as the prompt shows them: `words` the task's (a dział's title and goals, a lesson's
/// topic and notes), `keep` codes shown whatever their score (the plan's reading of the lesson).
pub fn block(groups: &[ReadingGroup], words: &str, keep: &[&str], limits: Limits) -> String {
    let shown = choose(groups, words, keep, limits);
    let mut out = String::new();
    for (g, items) in groups.iter().zip(&shown) {
        if items.is_empty() && g.note.is_none() {
            continue;
        }
        let mut head = g.heading();
        if g.extended() {
            head.push_str(" (zakres rozszerzony)");
        }
        if g.obligatory {
            head.push_str(" - lektury obowiązkowe");
        }
        let total = g.items.len();
        if !g.obligatory && items.len() < total && !items.is_empty() {
            head.push_str(&format!(" - wybrane {} z {total}", items.len()));
        }
        out.push_str(&match (head.is_empty(), &g.note) {
            (true, Some(n)) => format!("{n}\n"),
            (false, Some(n)) => format!("{head}: {n}\n"),
            (_, None) => format!("{head}:\n"),
        });
        for i in items {
            out.push_str(&format!("{} = {}\n", i.lesson_code(), i.text));
        }
    }
    out
}

/// The items each group shows, in the act's order.
fn choose<'a>(
    groups: &'a [ReadingGroup],
    words: &str,
    keep: &[&str],
    limits: Limits,
) -> Vec<Vec<&'a ReadingItem>> {
    let task = crate::prompts_podstawa::stems(words);
    let score = |i: &ReadingItem| -> usize {
        let own = crate::prompts_podstawa::stems(&i.text);
        own.iter().filter(|s| task.contains(s)).count()
    };
    let kept = |i: &ReadingItem| keep.contains(&i.code.as_str()) || keep.contains(&i.lesson_code());
    let pick = |obligatory: bool, max: Option<usize>| -> Vec<(usize, usize)> {
        let mut all: Vec<(usize, usize, usize)> = Vec::new();
        for (gi, g) in groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.obligatory == obligatory)
        {
            for (ii, i) in g.items.iter().enumerate() {
                let s = if kept(i) { usize::MAX } else { score(i) };
                all.push((s, gi, ii));
            }
        }
        if let Some(max) = max {
            // The nearest first; in a tie, the act's order. An item sharing no word with the task
            // is left out of a short list unless it is kept.
            all.sort_by(|a, b| b.0.cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            if !obligatory {
                all.retain(|x| x.0 > 0);
            }
            all.truncate(max);
        }
        all.into_iter().map(|(_, g, i)| (g, i)).collect()
    };
    let mut chosen = pick(true, limits.obligatory);
    chosen.extend(pick(false, Some(limits.others)));
    groups
        .iter()
        .enumerate()
        .map(|(gi, g)| {
            g.items
                .iter()
                .enumerate()
                .filter(|(ii, _)| chosen.contains(&(gi, *ii)))
                .map(|(_, i)| i)
                .collect()
        })
        .collect()
}

/// The rule of the year plan's `reading` field.
pub fn plan_rule(groups: &[ReadingGroup], words: &str) -> String {
    format!(
        "\nLektury z podstawy programowej - jeśli lekcja dotyczy jednej z pozycji, wpisz jej kod (przed znakiem =) w \
polu \"reading\", w przeciwnym razie null. Lektury obowiązkowe mają pierwszeństwo; lista obejmuje cały etap \
edukacyjny, więc plan jednego roku nie musi objąć wszystkich:\n{}",
        block(groups, words, &[], PLAN)
    )
}

/// The rule of the studio proposal's `readings` field, with the plan's reading of the lesson.
pub fn proposal_rule(groups: &[ReadingGroup], words: &str, lesson: Option<&str>) -> String {
    let keep: Vec<&str> = lesson.into_iter().collect();
    let plan = lesson
        .and_then(|code| domain::plan::readings::find(groups, code))
        .map(|(_, i)| {
            format!(
                " W rozkładzie ta lekcja dotyczy lektury {} ({}) - podaj ją.",
                i.lesson_code(),
                i.text
            )
        })
        .unwrap_or_default();
    format!(
        "Lektury z podstawy programowej (kod = pozycja):\n{}W polu readings podaj 0-2 kody lektur z tej listy, \
na których lekcja pracuje; pustą listę, gdy żadnej.{plan}\n",
        block(groups, words, &keep, LESSON)
    )
}

/// The codes a lesson may keep: every item's own and catalogue code of the class's lists.
pub fn codes(groups: &[ReadingGroup]) -> Vec<&str> {
    groups
        .iter()
        .flat_map(|g| &g.items)
        .flat_map(|i| [Some(i.code.as_str()), i.catalog.as_deref()])
        .flatten()
        .collect()
}

/// A proposal's readings as the class's lists have them (Phase 25 B3): each code the model named -
/// the list's or the catalogue's - with the act's text and mark, the lesson's code (a catalogue
/// reading's when it is one); unknown codes dropped, each once, at most two.
pub(crate) fn resolve(
    named: &[domain::studio::proposal::ProposalReading],
    lists: &[domain::plan::readings::ReadingGroup],
) -> Vec<domain::studio::proposal::ProposalReading> {
    let mut out: Vec<domain::studio::proposal::ProposalReading> = Vec::new();
    for r in named {
        if let Some((g, i)) = domain::plan::readings::find(lists, r.code.trim())
            && !out.iter().any(|o| o.code == i.lesson_code())
        {
            out.push(domain::studio::proposal::ProposalReading {
                code: i.lesson_code().to_string(),
                text: i.text.clone(),
                obligatory: g.obligatory,
            });
        }
    }
    out.truncate(2);
    out
}

#[cfg(test)]
#[path = "prompts_readings_tests.rs"]
mod tests;
