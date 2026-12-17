//! "Działy w tym roku" (Phase 25 B4, 2026-12-12; the user: "Yes, a 'Działy w tym roku' choice") -
//! a podstawa spans the whole stage (historia LO: 59 działy the teacher splits between the
//! years), so a class says which of its działy it covers this school year, and the year plan, the
//! requirements map and the studio use only those.
//!
//! A dział is a top-level heading of the class's part of the podstawa: "I" … "LIX", a zakres
//! rozszerzony's own "ZR XVII" (geografia), the new primary text's "1" … "7", "D" and "F". A
//! requirement belongs to the dział above its heading (`official::heading_of`).
//!
//! The choice is kept with the document it was made for ("lo/historia", the text and the subject
//! as `catalog::primary::document` names them, not the version): dział codes repeat from subject
//! to subject, so a choice made for historia must not narrow geografia after the class's subject
//! changes. A new version of the same podstawa keeps it; codes it no longer has are left out.

use super::curriculum::{OfficialRequirement, Section};
use super::official::heading_of;
use serde::{Deserialize, Serialize};

/// Most działy a choice may name (historia LO has 59).
pub const MAX_CODES: usize = 120;

/// The działy a class covers this school year, and the podstawa document they were chosen for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChosenDzialy {
    /// The document's key, "lo/historia" (`text/subject`).
    pub document: String,
    /// Codes of the chosen działy.
    pub codes: Vec<String>,
}

impl ChosenDzialy {
    /// The codes when the choice was made for `document`; none (every dział) otherwise.
    pub fn for_document(&self, document: &str) -> &[String] {
        if self.document == document {
            &self.codes
        } else {
            &[]
        }
    }
}

/// The działy: the headings with no heading above them, in the document's order.
pub fn top_level(sections: &[Section]) -> Vec<&Section> {
    sections
        .iter()
        .filter(|s| {
            !sections
                .iter()
                .any(|o| o.code != s.code && s.code.starts_with(&format!("{}.", o.code)))
        })
        .collect()
}

/// The dział a heading code belongs to.
fn dzial_of<'a>(heading: &str, tops: &[&'a Section]) -> Option<&'a str> {
    tops.iter()
        .find(|t| heading == t.code || heading.starts_with(&format!("{}.", t.code)))
        .map(|t| t.code.as_str())
}

/// The class's part of its podstawa narrowed to the działy chosen for this year, with their
/// headings. Codes that are no dział of these sections are ignored; when none is left - nothing
/// chosen, or a choice the document no longer has - everything stays. A requirement under no
/// dział stays too (it cannot be told apart).
pub fn this_year(
    list: Vec<OfficialRequirement>,
    sections: Vec<Section>,
    codes: &[String],
) -> (Vec<OfficialRequirement>, Vec<Section>) {
    let tops = top_level(&sections);
    let chosen: Vec<&str> = tops
        .iter()
        .map(|t| t.code.as_str())
        .filter(|c| codes.iter().any(|x| x == c))
        .collect();
    if chosen.is_empty() || chosen.len() == tops.len() {
        return (list, sections);
    }
    let keep = |heading: &str| dzial_of(heading, &tops).is_none_or(|d| chosen.contains(&d));
    let list = list
        .into_iter()
        .filter(|r| keep(heading_of(&r.code, &sections)))
        .collect();
    let sections = sections.iter().filter(|s| keep(&s.code)).cloned().collect();
    (list, sections)
}

/// A choice the API takes: at most `MAX_CODES` short, non-empty codes, each once.
pub fn valid(codes: &[String]) -> bool {
    codes.len() <= MAX_CODES
        && codes.iter().enumerate().all(|(i, c)| {
            !c.trim().is_empty() && c.chars().count() <= 30 && !codes[..i].contains(c)
        })
}

#[cfg(test)]
#[path = "dzialy_tests.rs"]
mod tests;
