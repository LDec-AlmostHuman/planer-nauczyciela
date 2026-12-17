//! 2026-12-14 (final check before the pilot teacher's test): the full study note asked for in named fields.
//! the pilot teacher wants 1000-1400 words in his six sections. What Bielik 11B did with a list of sections,
//! seen in its raw answers:
//! - a shortest text of 1,100 characters: it could not close the text where it ended, so it wrote
//!   the JSON of the next fields into it (pupils would read "}, {title: ...") and 9,400 tokens;
//! - no shortest text: 413 words;
//! - 3-4 paragraphs and six sections required: the missing ones were filled with the glossary, the
//!   lesson's goal and pieces of the request;
//! - each part as a list of at least two or three sentences: "rozwiniecie]: [" among them;
//! - English field names: "kilku common mistakes" in the pupils' text.
//!
//! So: the six sections as Polish-named fields of their own, each in four parts, and no shortest
//! length anywhere. 440-750 words, no leak in any answer, 80-160 s instead of six minutes. The parts
//! are joined into the note's usual `sections` before anything else sees it.

use serde_json::{Map, Value, json};

/// the pilot teacher's six sections, in his order.
const SECTIONS: [&str; 6] = [
    "czym_jest",
    "dlaczego_wazne",
    "krok_po_kroku",
    "czym_nie_jest",
    "typowe_bledy",
    "podsumowanie",
];
/// The parts of a section's text, in the order they are joined; a summary has the first two.
const PARTS: [(&str, u64); 4] = [
    ("wyjasnienie", 900),
    ("rozwiniecie", 900),
    ("przyklad", 700),
    ("wskazowka", 500),
];

/// What the prompt adds where the schema has these fields.
pub(super) const ASK: &str = "\nW tym formacie notatka ma sześć sekcji w osobnych polach (zamiast listy sections i pola text): \
czym_jest, dlaczego_wazne, krok_po_kroku, czym_nie_jest, typowe_bledy, podsumowanie. W każdej: tytul; wyjasnienie - co to znaczy, \
prostymi słowami, akapit z 4-6 pełnych zdań; rozwiniecie - szczegóły, przyczyny i skutki albo kolejne kroki, drugi akapit z 4-6 \
innych zdań; przyklad - jeden konkretny przykład z danymi, cytatem lub z życia, omówiony do końca w 3-5 zdaniach; wskazowka - na \
co zwrócić uwagę, 2-3 zdania; punkty - do zapamiętania. Każde pole mówi coś nowego - nie powtarzaj zdań.";

/// The note's `properties` with the six sections in place of the list, and their names for
/// `required`.
pub(super) fn fields(note: &mut Value) {
    let text = |max: u64| json!({ "type": "string", "maxLength": max });
    let mut props = Map::new();
    props.insert("title".into(), note["properties"]["title"].clone());
    for name in SECTIONS {
        let mut section = Map::new();
        section.insert("tytul".into(), text(150));
        for (part, max) in PARTS
            .iter()
            .take(if name == "podsumowanie" { 2 } else { 4 })
        {
            section.insert((*part).into(), text(*max));
        }
        section.insert(
            "punkty".into(),
            json!({ "type": "array", "minItems": 2, "maxItems": 5, "items": text(200) }),
        );
        let required: Vec<&String> = section.keys().collect();
        props.insert(
            name.into(),
            json!({ "type": "object", "additionalProperties": false, "required": required, "properties": section }),
        );
    }
    for list in ["terms", "remember"] {
        props.insert(list.into(), note["properties"][list].clone());
    }
    note["required"] = props.keys().map(|k| json!(k)).collect();
    note["properties"] = Value::Object(props);
}

/// The named sections joined into the note's `sections`; a note that has the list stays as it is
/// (another wzór, "Popraw", a pasted chat answer).
pub(super) fn joined(v: &mut Value) {
    let Some(note) = v.as_object_mut().filter(|n| !n.contains_key("sections")) else {
        return;
    };
    let sections: Vec<Value> = SECTIONS
        .iter()
        .filter_map(|name| note.remove(*name))
        .map(|s| {
            let text: Vec<&str> = PARTS
                .iter()
                .filter_map(|(part, _)| s[*part].as_str())
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .collect();
            json!({ "title": s["tytul"], "text": text.join("\n\n"), "points": s["punkty"] })
        })
        .collect();
    if !sections.is_empty() {
        note.insert("sections".into(), Value::Array(sections));
    }
}

#[cfg(test)]
mod tests {
    use super::joined;
    use serde_json::json;

    #[test]
    fn test_the_named_sections_become_the_notes_list() {
        let mut v = json!({ "title": "N", "terms": [], "remember": ["b"],
            "podsumowanie": { "tytul": "Podsumowanie", "wyjasnienie": "Koniec.", "rozwiniecie": "", "punkty": [] },
            "czym_jest": { "tytul": "Czym to jest", "wyjasnienie": "Jeden. ", "rozwiniecie": "Dwa.", "przyklad": "Trzy.", "wskazowka": "Cztery.", "punkty": ["p"] } });
        joined(&mut v);
        assert_eq!(
            v,
            json!({ "title": "N", "terms": [], "remember": ["b"], "sections": [
                { "title": "Czym to jest", "text": "Jeden.\n\nDwa.\n\nTrzy.\n\nCztery.", "points": ["p"] },
                { "title": "Podsumowanie", "text": "Koniec.", "points": [] } ] })
        );
    }

    #[test]
    fn test_a_note_with_a_list_stays_as_it_is() {
        let note =
            json!({ "terms": [], "sections": [{ "title": "X", "text": "Y", "points": [] }] });
        let mut v = note.clone();
        joined(&mut v);
        assert_eq!(v, note);
    }
}
