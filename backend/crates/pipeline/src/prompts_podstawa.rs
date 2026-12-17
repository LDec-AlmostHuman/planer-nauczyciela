//! The class's podstawa in the prompts (2026-11-10, user: "make all match the new podstawa"):
//! the requirements of the version the class follows - for a vocational class only its
//! qualification, e.g. PGF.08 - listed with their codes, and the codes must come from the list.
//! The portal checks them again; texts are shortened here only to keep small local models
//! (Bielik, 8k context on the Mac) within their context.
//!
//! Phase 25 (2026-12-11): the general-education lists are longer. Język polski LO with zakres
//! rozszerzony is 110 requirements, 4,954 Bielik tokens (llama.cpp's /tokenize) against PGF.08's
//! 1,717; the studio's lesson prompt grew to 6,000 tokens before an answer of about 2,000, the
//! year outline's to 5,672 - at the Mac's 8,192 before any teacher's file. A list longer than
//! PGF.08's (`BLOCK_CHARS`) is therefore narrowed (`View`): the document's official headings with
//! the code ranges under each, then the requirements nearest the task - the lesson's dział in the
//! plan and their subsections, then those sharing the task's rarer words - up to the same size.
//! A list that fits is shown whole, exactly as before. The teacher's own chat gets the whole list
//! (`block`), as a chat model has room for it.

use domain::plan::curriculum::{OfficialRequirement, Section};
use std::collections::HashMap;

/// Characters of the podstawa block in a local model's prompt: PGF.08's 46 lines are 3,712
/// characters (1,717 Bielik tokens), the list the kit's 8k context was checked with.
pub const BLOCK_CHARS: usize = 3_800;

/// Characters of one requirement text in the prompt (PGF.08: 46 lines, about 1.2k tokens).
const TEXT_CHARS: usize = 120;

/// A requirement text as the prompts show it (and the requirements map offers it, `requirements_map`).
pub fn short(text: &str) -> String {
    if text.chars().count() <= TEXT_CHARS {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(TEXT_CHARS).collect();
    if let Some(space) = cut.rfind(' ') {
        cut.truncate(space);
    }
    format!("{cut}\u{2026}")
}

/// The whole list as a prompt block; empty when no podstawa is loaded. Local models get a
/// `View` instead, which is this block whenever it fits.
pub fn block(list: &[OfficialRequirement]) -> String {
    if list.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = list.iter().map(line).collect();
    format!(
        "- Podstawa programowa (wersja obowiązująca klasę), wymagania - kod: treść:\n{}\n",
        lines.join("\n")
    )
}

/// Outline rule: the units together cover the podstawa - its required part, when the act leaves
/// some requirements to the teacher (Phase 25 B2).
pub fn outline_rule(list: &[OfficialRequirement]) -> String {
    if list.is_empty() {
        String::new()
    } else {
        format!("{COVER_ALL}{}", optional_rule(list))
    }
}

/// The units together cover the whole list.
const COVER_ALL: &str = "\n- Działy mają razem objąć wszystkie wymagania z podanej podstawy programowej, w sensownej kolejności.";

/// Phase 25 B2 (2026-12-12): the rule for the requirements the act leaves to the teacher - the
/// 2026 primary text: "wymagania do wyboru, które nauczyciel wybiera do realizacji z klasą, tj.
/// przynajmniej jedno wymaganie w ramach danego działu"; fizyka's footnote: "decyzję o jego
/// zrealizowaniu … podejmuje nauczyciel". Empty when the list has none.
fn optional_rule(list: &[OfficialRequirement]) -> &'static str {
    if has_optional(list) {
        "\n- Wymagania oznaczone jako fakultatywne lub do wyboru wybiera nauczyciel - plan nie musi \
obejmować ich wszystkich; z wymagań do wyboru w dziale obejmuje przynajmniej jedno."
    } else {
        ""
    }
}

/// Whether the act leaves any of these requirements to the teacher.
fn has_optional(list: &[OfficialRequirement]) -> bool {
    list.iter().any(|r| r.optional.is_some())
}

/// Where the codes of the `requirements` field come from.
pub fn codes_rule(list: &[OfficialRequirement]) -> &'static str {
    if list.is_empty() {
        "Kod (np. I.1.2) podaj tylko wtedy, gdy znasz go dokładnie - w przeciwnym razie null."
    } else {
        "Kody bierz wyłącznie z podanej listy podstawy programowej, dokładnie w tej postaci (np. PGF.08.3.6), \
a treść wymagania przepisz z listy; nie używaj kodów spoza listy ani starszych podstaw."
    }
}

/// Characters of a headings part shown whole with its code ranges (polski's 12 headings are 639).
/// Historia's 59 działy are 4,799 (2026-12-11) - more than the whole block - so a longer one is
/// shown as titles for the year plan, or as the działy nearest the task.
const HEAD_CHARS: usize = BLOCK_CHARS / 3;

/// Characters of the działy as bare titles, for the year plan (historia's 59: 2,901).
const TITLES_CHARS: usize = BLOCK_CHARS * 4 / 5;

/// Działy a lesson of a long podstawa sees with their codes: its own and the nearest by words.
/// Uncapped, historia's "Rewolucja francuska - przyczyny i skutki" took in sixteen (2026-12-11),
/// down to "przyczyny i skutki" and the "franc" of "franciszkanów".
const NEAR_DZIALY: usize = 6;

/// What a narrowed list shows first.
#[derive(Debug, Default, Clone, Copy)]
pub struct Focus<'a> {
    /// Codes the task works on - the lesson's dział in the plan - shown first, with the rest of
    /// their subsections.
    pub codes: &'a [String],
    /// The task's own words (topic, notes, the teacher's prompt): requirements sharing its rarer
    /// word stems follow.
    pub text: &'a str,
    /// The year plan (Phase 25, historia): it chooses the działy of the year, so a podstawa with
    /// too many headings to list with their codes still shows every dział's title.
    pub outline: bool,
}

/// How the headings of a narrowed list are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Heads {
    /// Every heading with the code ranges under it (polski).
    All,
    /// The top-level działy as titles - the year plan of a long podstawa (historia).
    Titles,
    /// The działy nearest the task, with their code ranges - a lesson of a long podstawa.
    Near,
}

/// The podstawa as one local-model prompt shows it.
pub struct View<'a> {
    list: &'a [OfficialRequirement],
    sections: &'a [Section],
    /// The headings part (empty when not narrowed or without headings).
    head: String,
    heads: Heads,
    /// Requirements shown, in code order: all of them when the list fits.
    shown: Vec<&'a OfficialRequirement>,
    narrowed: bool,
    /// Phase 25 B4: the list is the działy the teacher chose for this school year.
    this_year: bool,
}

impl<'a> View<'a> {
    /// The whole list when it fits `BLOCK_CHARS`, else the headings and the nearest requirements.
    pub fn new(list: &'a [OfficialRequirement], sections: &'a [Section], focus: Focus) -> Self {
        if block(list).chars().count() <= BLOCK_CHARS {
            return View {
                list,
                sections,
                head: String::new(),
                heads: Heads::All,
                shown: list.iter().collect(),
                narrowed: false,
                this_year: false,
            };
        }
        let order = order(list, focus);
        let all = head_all(list, sections);
        let titles = head_titles(list, sections);
        let (head, heads) = if all.chars().count() <= HEAD_CHARS {
            (all, Heads::All)
        } else if focus.outline && titles.chars().count() <= TITLES_CHARS {
            (titles, Heads::Titles)
        } else {
            (head_near(list, sections, &order), Heads::Near)
        };
        let mut room = BLOCK_CHARS.saturating_sub(head.chars().count() + 120);
        let mut chosen: Vec<usize> = Vec::new();
        for i in order {
            let cost = line(&list[i]).chars().count() + 1;
            if cost <= room {
                room -= cost;
                chosen.push(i);
            }
        }
        chosen.sort_unstable();
        View {
            list,
            sections,
            head,
            heads,
            shown: chosen.into_iter().map(|i| &list[i]).collect(),
            narrowed: true,
            this_year: false,
        }
    }

    /// Phase 25 B4 (2026-12-12): the list is the działy the teacher chose for this school year
    /// ("Działy w tym roku"), so a long one is no longer split by the model - the plan covers them.
    pub fn this_year(self, this_year: bool) -> Self {
        View { this_year, ..self }
    }

    /// The prompt block; empty when no podstawa is loaded.
    pub fn block(&self) -> String {
        if !self.narrowed {
            return block(self.list);
        }
        let mut s = self.head.clone();
        if !self.shown.is_empty() {
            let lines: Vec<String> = self.shown.iter().map(|r| line(r)).collect();
            s.push_str(&format!(
                "- Wymagania podstawy najbliższe temu zadaniu (wybrane z {}) - kod: treść:\n{}\n",
                self.list.len(),
                lines.join("\n")
            ));
        }
        s
    }

    /// Where the codes of the `requirements` field come from.
    pub fn codes_rule(&self) -> String {
        match (self.narrowed, self.shown.first()) {
            (false, _) => codes_rule(self.list).to_string(),
            (true, Some(first)) => format!(
                "Kody bierz wyłącznie z podanej listy wymagań, dokładnie w tej postaci (np. {}), \
a treść wymagania przepisz z listy; nie używaj kodów spoza listy ani starszych podstaw.",
                first.code
            ),
            (true, None) => "Listy wymagań nie ma w tym poleceniu: kod ustaw na null, a treść \
wymagania nazwij krótko własnymi słowami."
                .to_string(),
        }
    }

    /// Outline rule: the units together cover the podstawa - its działy when it is narrowed. A
    /// podstawa with too many działy to list with their codes is split between the years by the
    /// teacher (historia 2024, "Warunki i sposób realizacji": 59 działy, "przyjęty przez
    /// nauczyciela podział … w danych klasach"), so one year's plan takes its part of them.
    pub fn outline_rule(&self) -> String {
        if !self.narrowed {
            return outline_rule(self.list);
        }
        let rule = match self.heads {
            Heads::All if !self.sections.is_empty() => "\n- Działy planu mają razem objąć \
wszystkie działy podanej podstawy programowej, w sensownej kolejności."
                .to_string(),
            Heads::All => COVER_ALL.to_string(),
            Heads::Titles | Heads::Near if self.this_year => format!(
                "\n- Te {} działów podstawy nauczyciel wybrał na ten rok szkolny: działy planu mają razem \
objąć je wszystkie, w kolejności podstawy.",
                top_level(self.sections).count()
            ),
            Heads::Titles | Heads::Near => format!(
                "\n- Podstawa ma {} działów, a ich podział między klasy ustala nauczyciel: plan obejmuje \
kolejne działy podstawy właściwe dla tej klasy w tym roku szkolnym - gdy polecenie nauczyciela je \
wskazuje, dokładnie te - w kolejności podstawy.",
                top_level(self.sections).count()
            ),
        };
        format!("{rule}{}", optional_rule(self.list))
    }
}

/// Indices of the list, nearest the task first: the focus codes, the rest of their
/// subsections, then by the rarer stems shared with the task's words.
fn order(list: &[OfficialRequirement], focus: Focus) -> Vec<usize> {
    let mut order: Vec<usize> = Vec::new();
    let push = |i: usize, order: &mut Vec<usize>| {
        if !order.contains(&i) {
            order.push(i);
        }
    };
    for code in focus.codes {
        if let Some(i) = list.iter().position(|r| &r.code == code) {
            push(i, &mut order);
        }
    }
    let parents: Vec<&str> = order.iter().map(|&i| parent(&list[i].code)).collect();
    for p in parents {
        for (i, r) in list.iter().enumerate() {
            if parent(&r.code) == p {
                push(i, &mut order);
            }
        }
    }
    let words = stems(focus.text);
    let mut df: HashMap<String, usize> = HashMap::new();
    let per: Vec<Vec<String>> = list.iter().map(|r| stems(&r.text)).collect();
    for s in per.iter().flatten() {
        *df.entry(s.clone()).or_default() += 1;
    }
    let mut scored: Vec<(f64, usize)> = per
        .iter()
        .enumerate()
        .map(|(i, own)| {
            let score: f64 = own
                .iter()
                .filter(|s| words.contains(s))
                .map(|s| 1.0 / df[s] as f64)
                .sum();
            (score, i)
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, i) in scored {
        push(i, &mut order);
    }
    order
}

/// Every heading with the code ranges under it; empty for a document without headings.
fn head_all(list: &[OfficialRequirement], sections: &[Section]) -> String {
    if sections.is_empty() {
        return String::new();
    }
    let mut s = String::from(
        "- Podstawa programowa (wersja obowiązująca klasę) - działy i kody wymagań:\n",
    );
    for sec in sections {
        s.push_str(&heading_line(list, sections, sec));
    }
    s
}

/// The top-level działy as titles in one paragraph, with the form of their codes.
fn head_titles(list: &[OfficialRequirement], sections: &[Section]) -> String {
    let titles: Vec<String> = top_level(sections)
        .map(|s| format!("{}. {}", s.code, s.title))
        .collect();
    let example = list.first().map_or("I.1", |r| r.code.as_str());
    format!(
        "- Podstawa programowa (wersja obowiązująca klasę) - {} działów (kod wymagania: dział i numer, \
np. {example}):\n{}\n",
        titles.len(),
        titles.join("; ")
    )
}

/// The headings of the requirements nearest the task, in code order, within `HEAD_CHARS`.
fn head_near(list: &[OfficialRequirement], sections: &[Section], order: &[usize]) -> String {
    let mut room = HEAD_CHARS;
    let mut chosen: Vec<usize> = Vec::new();
    for &i in order {
        let code = heading_of(&list[i].code, sections);
        let Some(k) = sections.iter().position(|s| s.code == code) else {
            continue;
        };
        if chosen.contains(&k) {
            continue;
        }
        let cost = heading_line(list, sections, &sections[k]).chars().count();
        if cost > room || chosen.len() == NEAR_DZIALY {
            break;
        }
        room -= cost;
        chosen.push(k);
    }
    chosen.sort_unstable();
    let mut s = format!(
        "- Podstawa programowa (wersja obowiązująca klasę) - {} działów; działy najbliższe temu \
zadaniu i kody ich wymagań:\n",
        top_level(sections).count()
    );
    for k in chosen {
        s.push_str(&heading_line(list, sections, &sections[k]));
    }
    s
}

/// "I.1. Czytanie utworów literackich: I.1.1-I.1.15, ZR I.1.1-ZR I.1.10\n".
fn heading_line(list: &[OfficialRequirement], sections: &[Section], sec: &Section) -> String {
    let own: Vec<&str> = list
        .iter()
        .filter(|r| heading_of(&r.code, sections) == sec.code)
        .map(|r| r.code.as_str())
        .collect();
    let ranges: Vec<String> = [false, true]
        .iter()
        .filter_map(|&ext| range(own.iter().filter(|c| c.starts_with(EXTENDED) == ext)))
        .collect();
    if ranges.is_empty() {
        format!("{}. {}\n", sec.code, sec.title)
    } else {
        format!("{}. {}: {}\n", sec.code, sec.title, ranges.join(", "))
    }
}

/// The top-level działy ("I", not "I.1").
fn top_level(sections: &[Section]) -> impl Iterator<Item = &Section> {
    sections.iter().filter(|s| !s.code.contains('.'))
}

/// Prefix of a zakres rozszerzony code (`domain::plan::official::EXTENDED_PREFIX`).
const EXTENDED: &str = "ZR ";

/// One requirement line as the prompts show it. An optional one says so after its text, not by
/// its code (Phase 25 B2: the code is copied back and must stay the list's; a known code gets
/// its official text back in `domain::plan::official::align`).
fn line(r: &OfficialRequirement) -> String {
    match &r.optional {
        Some(word) => format!("{}: {} (wymaganie {word})", r.code, short(&r.text)),
        None => format!("{}: {}", r.code, short(&r.text)),
    }
}

// The subsection and heading of a code: one rule for the prompts, the portal and the data
// checks (Phase 25, `domain::plan::official` - with the zakres rozszerzony's own działy).
use domain::plan::official::{heading_of, parent};

/// "I.1.1-I.1.15" (or the one code) of codes already in code order.
fn range<'b>(mut codes: impl Iterator<Item = &'b &'b str>) -> Option<String> {
    let first = codes.next()?;
    Some(match codes.last() {
        Some(last) => format!("{first}-{last}"),
        None => first.to_string(),
    })
}

/// Lower-case stems of the words of four letters or more (the first five letters: Polish endings
/// vary, "ojczyzna", "ojczyzny" and "ojczyźnie" meet in "ojczy").
pub(crate) fn stems(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in text.split(|c: char| !c.is_alphabetic()) {
        if w.chars().count() >= 4 {
            let s: String = w.to_lowercase().chars().take(5).collect();
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "prompts_podstawa_tests.rs"]
mod tests;
