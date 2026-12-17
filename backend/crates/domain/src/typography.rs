//! Polish typography for displayed and exported text (2026-11-04, Phase 14): ordinary spaces that
//! must not break a line become no-break spaces (U+00A0). Stored content is never changed - the
//! rule is applied only where text is shown or written into a document, so the data, prompts and
//! search stay plain. The same rules live in `frontend/src/lib/typography.ts`; keep both in sync
//! (shared cases in the tests of both).
//!
//! A space becomes U+00A0 when:
//! - it follows a single-letter word (a, i, o, u, w, z) - no "sierotki" at line ends,
//! - it follows a common abbreviation (nr, np., ok., s., tj. ...) - "nr 5", "np. Balladyna",
//! - it sits between a number and the next word or unit - "45 min", "3 lekcje", "10 %",
//! - it follows an ordinal number before a lower-case word - "od 12. minuty", "3. klasa",
//! - it follows an initial and precedes a capital - "A. Mickiewicz",
//! - it precedes a spaced dash - "lekcja - powtórka" never starts a line with the dash.

use serde_json::Value;

/// No-break space.
pub const NBSP: char = '\u{a0}';

const SINGLE: &[char] = &['a', 'i', 'o', 'u', 'w', 'z', 'A', 'I', 'O', 'U', 'W', 'Z'];
const OPENING: &[char] = &['(', '[', '{', '„', '“', '"', '«', '‹', '‘', '\''];
const DASHES: &[char] = &['-', '–', '—'];
const ABBREVIATIONS: &[&str] = &[
    "nr", "np.", "ok.", "s.", "str.", "tj.", "tzw.", "tzn.", "św.", "dr", "prof.", "pkt", "ust.",
    "art.", "ul.", "godz.", "ks.", "§",
];

/// Apply the no-break rules to one string.
pub fn polish(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' && glue(&chars, i) {
            out.push(NBSP);
        } else {
            out.push(c);
        }
    }
    out
}

/// Apply the rules to every string inside a JSON value (document templates take JSON input).
pub fn polish_json(value: &mut Value) {
    match value {
        Value::String(s) => *s = polish(s),
        Value::Array(items) => items.iter_mut().for_each(polish_json),
        Value::Object(map) => map.values_mut().for_each(polish_json),
        _ => {}
    }
}

/// Should the space at `i` be a no-break space?
fn glue(chars: &[char], i: usize) -> bool {
    let next = chars.get(i + 1).copied();
    let Some(next) = next else { return false };
    if next.is_whitespace() {
        return false;
    }
    let word = word_before(chars, i);
    if word.is_empty() {
        return false;
    }
    let last = *word.last().unwrap_or(&' ');
    if word.len() == 1 && SINGLE.contains(&last) {
        return true;
    }
    let lower: String = word.iter().collect::<String>().to_lowercase();
    if ABBREVIATIONS.contains(&lower.as_str()) {
        return true;
    }
    if last.is_ascii_digit() && (next.is_alphabetic() || next == '%') {
        return true;
    }
    if ordinal(word) && next.is_lowercase() {
        return true;
    }
    if word.len() == 2 && word[0].is_uppercase() && word[1] == '.' && next.is_uppercase() {
        return true;
    }
    DASHES.contains(&next) && chars.get(i + 2).is_none_or(|c| c.is_whitespace())
}

/// "12." - an ordinal number (a sentence ending in a number is followed by a capital instead).
fn ordinal(word: &[char]) -> bool {
    word.len() >= 2
        && word[word.len() - 1] == '.'
        && word[..word.len() - 1].iter().all(char::is_ascii_digit)
}

/// The word that ends right before position `i`, without opening punctuation.
fn word_before(chars: &[char], i: usize) -> &[char] {
    let mut start = i;
    while start > 0 && !chars[start - 1].is_whitespace() && !OPENING.contains(&chars[start - 1]) {
        start -= 1;
    }
    &chars[start..i]
}

#[cfg(test)]
mod tests;
