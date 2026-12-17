//! Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): what a lesson shared with a class
//! shows its pupils, the class code and the "Sala lekcyjna" link. Pupils have no accounts and
//! nothing about them is kept; these rules only shape the teacher's content for them.
//!
//! The pupils get the kinds `for_pupils` of an approved pack, without what belongs to the
//! teacher: task answers (they make the answer key), the case study's answers, slide notes and
//! spreadsheet formulas (the pupils' file leaves them to be written, `pupilCells` in the
//! frontend). The review's check question keeps its answer, hint and feedback: pupils check
//! themselves on their page and nothing goes back to the server.

use super::kinds::for_pupils;
use serde_json::Value;

/// The class code's characters: capitals and digits without 0, O, 1 and I, read aloud and typed
/// on a phone without mix-ups.
pub const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Characters of a class code (32^8, about 10^12 codes; wrong codes are rate-limited).
pub const CODE_LEN: usize = 8;

/// The longest meeting link kept.
pub const MEETING_URL_MAX: usize = 500;

/// A typed code as stored: capitals, spaces and dashes dropped; `None` when it cannot be one.
pub fn normalize_code(input: &str) -> Option<String> {
    let code: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (code.len() == CODE_LEN && code.bytes().all(|b| CODE_ALPHABET.contains(&b))).then_some(code)
}

/// A code as shown and dictated: "ABCD-EFGH".
pub fn display_code(code: &str) -> String {
    let (a, b) = code.split_at(code.len().min(CODE_LEN / 2));
    if b.is_empty() {
        a.to_string()
    } else {
        format!("{a}-{b}")
    }
}

/// A meeting link that is not an https link of a sensible length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidMeetingUrl;

/// The "Sala lekcyjna" link as kept: `None` when cleared; an error unless it is an https link
/// of a sensible length without spaces (Teams, Meet, Zoom or the school's own service).
pub fn meeting_url(input: &str) -> Result<Option<String>, InvalidMeetingUrl> {
    let url = input.trim();
    if url.is_empty() {
        return Ok(None);
    }
    let ok = url.len() <= MEETING_URL_MAX
        && url.strip_prefix("https://").is_some_and(|rest| {
            rest.split('/')
                .next()
                .is_some_and(|host| host.contains('.'))
        })
        && !url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '<');
    if ok {
        Ok(Some(url.to_string()))
    } else {
        Err(InvalidMeetingUrl)
    }
}

/// Whether a kind goes to the pupils' page.
pub fn shared_kind(kind: &str) -> bool {
    for_pupils(kind)
}

/// A pupils' material as they get it: the teacher's fields removed (see the module's doc).
pub fn view(kind: &str, content: &Value) -> Value {
    let mut v = content.clone();
    match kind {
        "worksheet" | "adapted" => drop_each(&mut v, "tasks", "answer"),
        "examples" => {
            if let Some(cs) = v.get_mut("case_study") {
                drop_each(cs, "questions", "answer");
            }
        }
        "presentation" => drop_each(&mut v, "slides", "notes"),
        "spreadsheet" => {
            for sheet in items(&mut v, "sheets") {
                for row in items(sheet, "rows") {
                    if let Some(cells) = row.as_array_mut() {
                        for cell in cells {
                            if cell
                                .as_str()
                                .is_some_and(|s| s.trim_start().starts_with('='))
                            {
                                *cell = Value::String(String::new());
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    v
}

/// The elements of an array field (none when it is missing or not an array).
fn items<'a>(v: &'a mut Value, field: &str) -> impl Iterator<Item = &'a mut Value> {
    v.get_mut(field)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
}

/// Remove `key` from every object of the array `field`.
fn drop_each(v: &mut Value, field: &str, key: &str) {
    for item in items(v, field) {
        if let Some(o) = item.as_object_mut() {
            o.remove(key);
        }
    }
}

#[cfg(test)]
#[path = "pupil_tests.rs"]
mod tests;
