//! Phase 22 (the pilot teacher's prototype: "Wklej pełny pakiet JSON → Wczytaj pakiet"): reading what the
//! teacher pasted back from their own ChatGPT or Claude chat. The answer's JSON object is taken
//! out of the code fence and the sentences around it; a cut answer (chats stop long answers) is
//! told apart from text that is not JSON, so the teacher learns what to do. A pack answer is split
//! among the waiting materials by their codes; each part is then checked like a model's answer.

use serde_json::{Map, Value};

/// Why a pasted text cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteError {
    /// Nothing pasted.
    Empty,
    /// No JSON object in the text.
    NotJson,
    /// The JSON object is cut off before its end (the chat stopped the answer).
    Cut,
}

impl PasteError {
    /// Stable code for the teacher's message.
    pub fn code(self) -> &'static str {
        match self {
            PasteError::Empty => "paste_empty",
            PasteError::NotJson => "paste_not_json",
            PasteError::Cut => "paste_cut",
        }
    }
}

/// Longest paste taken (a full pack is about 100-200 KB of JSON).
pub const MAX_PASTE: usize = 1_000_000;

/// The JSON object in the pasted text.
pub fn read(text: &str) -> Result<Map<String, Value>, PasteError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(PasteError::Empty);
    }
    // A text without a single straight quote had them all turned into typographic ones (a word
    // processor, a chat app's text view): those are the JSON's own quotes.
    if !text.contains('"') && text.contains(['\u{201c}', '\u{201d}', '\u{201e}']) {
        let fixed: String = text
            .chars()
            .map(|c| match c {
                '\u{201c}' | '\u{201d}' | '\u{201e}' => '"',
                c => c,
            })
            .collect();
        return read(&fixed);
    }
    let start = text.find('{').ok_or(PasteError::NotJson)?;
    if let Some(end) = text.rfind('}').filter(|e| *e > start)
        && let Ok(Value::Object(m)) = serde_json::from_str(&text[start..=end])
    {
        return Ok(m);
    }
    if open_at_end(&text[start..]) {
        Err(PasteError::Cut)
    } else {
        Err(PasteError::NotJson)
    }
}

/// True when the JSON from its first `{` leaves an object, array or string open at the end.
fn open_at_end(json: &str) -> bool {
    let (mut depth, mut in_str, mut escaped) = (0i32, false, false);
    for c in json.chars() {
        match (in_str, escaped, c) {
            (true, true, _) => escaped = false,
            (true, false, '\\') => escaped = true,
            (true, false, '"') => in_str = false,
            (true, false, _) => {}
            (false, _, '"') => in_str = true,
            (false, _, '{' | '[') => depth += 1,
            (false, _, '}' | ']') => depth -= 1,
            _ => {}
        }
    }
    in_str || depth > 0
}

/// The parts of a pasted answer for the waiting jobs (their material codes, `None` for a job that
/// is not a material): one job takes the whole object (or its field named by the job's code, when
/// the teacher pasted a pack answer of one material); several take the fields named by their codes.
pub fn split(answer: &Map<String, Value>, kinds: &[Option<&str>]) -> Vec<Option<Value>> {
    let field = |k: Option<&str>| {
        k.and_then(|k| answer.get(k))
            .filter(|v| v.is_object())
            .cloned()
    };
    match kinds {
        [one] => vec![Some(
            field(*one).unwrap_or_else(|| Value::Object(answer.clone())),
        )],
        _ => kinds.iter().map(|k| field(*k)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_the_json_is_read_out_of_the_chat_answer() {
        let a = "Oto pakiet:\n```json\n{\"note\": {\"title\": \"N\"}}\n```\nPowodzenia!";
        assert_eq!(read(a).unwrap()["note"]["title"], "N");
        assert_eq!(read("  "), Err(PasteError::Empty));
        assert_eq!(read("Nie mogę tego zrobić."), Err(PasteError::NotJson));
        assert_eq!(read("{\"a\": 1,, }"), Err(PasteError::NotJson));
    }

    #[test]
    fn test_typographic_quotes_of_a_word_processor_are_read() {
        let a = "{\u{201e}note\u{201d}: {\u{201c}title\u{201d}: \u{201e}N\u{201d}}}";
        assert_eq!(read(a).unwrap()["note"]["title"], "N");
        // Polish quotes inside a proper JSON's strings stay as they are.
        let b = "{\"title\": \"Inwokacja \u{201e}Pana Tadeusza\u{201d}\"}";
        assert_eq!(
            read(b).unwrap()["title"],
            "Inwokacja \u{201e}Pana Tadeusza\u{201d}"
        );
    }

    #[test]
    fn test_a_cut_answer_is_told_apart() {
        assert_eq!(
            read("```json\n{\"note\": {\"title\": \"N\", \"sections\": [{\"t"),
            Err(PasteError::Cut)
        );
        assert_eq!(
            read("{\"note\": {\"title\": \"Klamra } w tekście"),
            Err(PasteError::Cut)
        );
        assert_eq!(read("{\"a\": {\"b\": [1, 2]}"), Err(PasteError::Cut));
    }

    #[test]
    fn test_a_pack_is_split_by_codes() {
        let pack = json!({ "note": { "title": "N" }, "examples": { "examples": [] } });
        let pack = pack.as_object().unwrap();
        let parts = split(pack, &[Some("note"), Some("examples"), Some("adapted")]);
        assert_eq!(parts[0], Some(json!({ "title": "N" })));
        assert_eq!(parts[1], Some(json!({ "examples": [] })));
        assert_eq!(parts[2], None, "missing from the answer: still waiting");
    }

    #[test]
    fn test_one_job_takes_the_whole_answer_or_its_own_field() {
        let one = json!({ "examples": [1], "case_study": {} });
        let one = one.as_object().unwrap();
        assert_eq!(
            split(one, &[Some("examples")])[0],
            Some(Value::Object(one.clone()))
        );
        let pack = json!({ "note": { "title": "N" } });
        let pack = pack.as_object().unwrap();
        assert_eq!(
            split(pack, &[Some("note")])[0],
            Some(json!({ "title": "N" }))
        );
        assert_eq!(split(pack, &[None])[0], Some(Value::Object(pack.clone())));
    }
}
