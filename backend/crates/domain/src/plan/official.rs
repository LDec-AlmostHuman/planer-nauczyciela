//! The podstawa a class follows, used in generation (2026-11-10, user: "make all match the new
//! podstawa"): the class's part of it goes into the prompts, and the codes the AI writes are
//! checked against it - a known code gets the official text, an unknown one becomes a free tag.

use super::curriculum::{OfficialRequirement, Section};
use std::cmp::Ordering;

/// Longest requirement text stored on a lesson (see `valid_requirements`).
const TEXT_MAX: usize = 300;

/// Code prefix of a vocational qualification: `pgf08` -> `PGF.08.`.
pub fn qualification_prefix(q: &str) -> Option<String> {
    let split = q.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = q.split_at(split);
    // Phase 24 B: letters only, as the frontend's rule - a teacher's own qualification name
    // ("inna (wpisz)") has no prefix, so the class sees the whole document.
    (!letters.is_empty()
        && letters.chars().all(|c| c.is_ascii_alphabetic())
        && digits.chars().all(|c| c.is_ascii_digit()))
    .then(|| format!("{}.{digits}.", letters.to_uppercase()))
}

/// Code prefix of a zakres rozszerzony requirement in the general-education podstawa (Phase 25):
/// `ZR I.1.1` (the CKE style); the basic range has plain codes, `I.1.1`.
pub const EXTENDED_PREFIX: &str = "ZR ";

/// Value of a Roman section number ("IV" -> 4), so section XI sorts after section IX.
fn roman(s: &str) -> Option<u32> {
    let digit = |c| match c {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        'C' => Some(100),
        _ => None,
    };
    let values: Vec<u32> = s.chars().map(digit).collect::<Option<_>>()?;
    let mut total = 0;
    for (i, v) in values.iter().enumerate() {
        match values.get(i + 1) {
            Some(next) if next > v => total -= *v as i64,
            _ => total += *v as i64,
        }
    }
    (!values.is_empty() && total > 0).then_some(total as u32)
}

/// Sort value of one code part: a number or a Roman section number, doubled, so a joint section
/// (informatyka's "I+II" - one zakres rozszerzony block for działy I and II, 2026-12-11) can sit
/// right after its last dział: 2 × 2 + 1.
fn part_value(p: &str) -> Option<u32> {
    if let Some((_, last)) = p.rsplit_once('+') {
        let all = p.split('+').all(|x| roman(x).is_some());
        return all.then(|| roman(last)).flatten().map(|v| v * 2 + 1);
    }
    p.parse::<u32>().ok().or_else(|| roman(p)).map(|v| v * 2)
}

/// Compare codes part by part, numbers as numbers ("PGF.08.2.9" before "PGF.08.2.10"), Roman
/// section numbers by value ("IX.1" before "X.1"), a joint section after its last dział ("II.4"
/// before "I+II.1" before "III.1"); zakres rozszerzony codes after the basic ones.
pub fn code_order(a: &str, b: &str) -> Ordering {
    let key = |s: &str| -> (bool, Vec<(u32, String)>) {
        let (extended, rest) = match s.strip_prefix(EXTENDED_PREFIX) {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let parts = rest
            .split('.')
            .filter(|p| !p.is_empty())
            .map(|p| (part_value(p).unwrap_or(u32::MAX), p.to_string()))
            .collect();
        (extended, parts)
    };
    key(a).cmp(&key(b))
}

/// The requirements of the class: only its qualification's codes when the document has them
/// (technik reklamy: PGF.07 or PGF.08), otherwise the whole document; a class in zakres
/// podstawowy without the zakres rozszerzony codes (Phase 25), and an extended class of a
/// document whose zakres rozszerzony stands alone (`standalone`, biologia) with those only; in
/// code order.
pub fn for_class(
    all: &[OfficialRequirement],
    qualification: Option<&str>,
    extended: bool,
    standalone: bool,
) -> Vec<OfficialRequirement> {
    let prefix = qualification.and_then(qualification_prefix);
    let own: Vec<OfficialRequirement> = match &prefix {
        Some(p) => all
            .iter()
            .filter(|r| r.code.starts_with(p.as_str()))
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    let mut list = if own.is_empty() { all.to_vec() } else { own };
    list.retain(|r| {
        let ext = r.code.starts_with(EXTENDED_PREFIX);
        if extended { ext || !standalone } else { !ext }
    });
    list.sort_by(|a, b| code_order(&a.code, &b.code));
    list
}

/// The subsection a code belongs to, with its `ZR ` prefix ("ZR I.1.3" -> "ZR I.1"); a code
/// without one is its own.
pub fn parent(code: &str) -> &str {
    code.rsplit_once('.').map_or(code, |(p, _)| p)
}

/// The heading a code sits under - exactly one (Phase 25):
/// - a zakres rozszerzony part with działy of its own first (geografia: "ZR I.1" under "ZR I",
///   whose title is not "I"'s);
/// - a heading's own unnumbered requirement under that heading ("ZR III.2" under "III.2", not
///   also under "III");
/// - an item under its parent ("I.1.3" under "I.1", "IV.2" under "IV").
pub fn heading_of<'a>(code: &'a str, sections: &[Section]) -> &'a str {
    let has = |c: &str| sections.iter().any(|s| s.code == c);
    if code.starts_with(EXTENDED_PREFIX) {
        if has(code) {
            return code;
        }
        if has(parent(code)) {
            return parent(code);
        }
    }
    let body = code.trim_start_matches(EXTENDED_PREFIX);
    if has(body) { body } else { parent(body) }
}

/// The headings of a class's list: those with a requirement of it under them or under one of
/// their subsections, in the document's order (Phase 25: a basic class of biologia sees none
/// of the zakres rozszerzony's own działy).
pub fn sections_for_class(sections: &[Section], list: &[OfficialRequirement]) -> Vec<Section> {
    let used: Vec<&str> = list.iter().map(|r| heading_of(&r.code, sections)).collect();
    sections
        .iter()
        .filter(|s| {
            let below = format!("{}.", s.code);
            used.iter().any(|u| *u == s.code || u.starts_with(&below))
        })
        .cloned()
        .collect()
}

/// Same code despite spacing, case or a trailing dot ("pgf.08.3.6." = "PGF.08.3.6"; "ZR.I.1.1" =
/// "zr I.1.1" = "ZR I.1.1").
fn norm(code: &str) -> String {
    // Phase 25 B2 (2026-12-12): an optional requirement's "(wymaganie fakultatywne)" copied
    // with its code is not part of it - no code has a parenthesis.
    let code = code.split('(').next().unwrap_or(code).trim();
    let upper = code.to_uppercase();
    let code = match upper.strip_prefix("ZR.") {
        Some(rest) => format!("ZR{rest}"),
        None => upper,
    };
    code.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .trim_end_matches('.')
        .to_uppercase()
}

/// Official text cut to what a lesson tag holds.
fn fitted(text: &str) -> String {
    if text.chars().count() <= TEXT_MAX {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(TEXT_MAX - 1).collect();
    if let Some(space) = cut.rfind(' ') {
        cut.truncate(space);
    }
    format!("{cut}\u{2026}")
}

/// Align one tag with the podstawa (no podstawa loaded: left as it is).
pub fn align(code: &mut Option<String>, text: &mut String, official: &[OfficialRequirement]) {
    if official.is_empty() {
        return;
    }
    let Some(given) = code.as_deref().map(norm) else {
        return;
    };
    match official.iter().find(|o| norm(&o.code) == given) {
        Some(o) => {
            *code = Some(o.code.clone());
            *text = fitted(&o.text);
        }
        None => *code = None,
    }
}

/// Align the requirement tags of a lesson.
pub fn align_tags(tags: &mut [super::LessonRequirement], official: &[OfficialRequirement]) {
    for t in tags {
        align(&mut t.code, &mut t.text, official);
    }
}

#[cfg(test)]
mod tests;
