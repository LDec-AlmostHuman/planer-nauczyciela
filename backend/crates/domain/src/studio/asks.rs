//! Phase 27 (the pilot teacher's tests 3 and 4, 2026-12-14): what a teacher's own words ask for that a model
//! alone did not deliver. He asked "Popraw" for "gotowy szablon do wypełnienia przez uczniów oraz
//! zadanie w formie oddzielnego pliku" and nothing changed: the pack of materials was fixed at
//! the wizard's choice, so no new file could ever come. And culture references came up in lessons
//! that had not asked for them. These are plain word rules, so they work the same with every
//! assistant; the page has the same rule for the pack hint (`frontend/src/lib/studio-asks.ts`).

/// Lower case without Polish diacritics, so "Ćwiczeń" and "cwiczen" read the same.
fn plain(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c => c,
        })
        .collect()
}

/// Words that ask for something new; without one a note only describes ("uprość slajdy").
const ASK: [&str; 13] = [
    "dodaj",
    "dodac",
    "dolacz",
    "przygotuj",
    "utworz",
    "stworz",
    "zrob",
    "wygeneruj",
    "potrzebuj",
    "potrzebn",
    "chce",
    "gotow",
    "osobn",
];

/// Words just before a material that turn the request round ("bez kartkówki").
const NOT: [&str; 7] = ["bez", "usun", "nie", "zamiast", "skresl", "wyrzuc", "pomin"];

/// Word beginnings that name a material, in the registry's codes.
const NAMES: [(&str, &str); 12] = [
    ("excel", "spreadsheet"),
    ("exel", "spreadsheet"),
    ("xlsx", "spreadsheet"),
    ("arkusz kalkulac", "spreadsheet"),
    ("arkusza kalkulac", "spreadsheet"),
    ("kart pracy", "worksheet"),
    ("karta pracy", "worksheet"),
    ("karte pracy", "worksheet"),
    ("karty pracy", "worksheet"),
    ("kartkowk", "quiz"),
    ("sprawdzian", "test"),
    ("notatk", "note"),
];

/// True when `stem` starts a word of `text` and the two words before it do not refuse it.
fn named(text: &str, stem: &str) -> bool {
    named_within(text, stem, 2)
}

/// `named`, with the number of words before it in which a refusal counts.
fn named_within(text: &str, stem: &str, words: usize) -> bool {
    text.match_indices(stem).any(|(i, _)| {
        let before = &text[..i];
        before
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric())
            && !before
                .rsplit(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .take(words)
                .any(|w| {
                    NOT.iter()
                        .any(|n| w == *n || (n.len() > 3 && w.starts_with(n)))
                })
    })
}

/// Materials the teacher's note asks to add. `lesson` is what they wrote before (the topic and the
/// notes): a "szablon" of a lesson on spreadsheets is a spreadsheet, any other one a worksheet.
pub fn materials(note: &str, lesson: &str) -> Vec<&'static str> {
    let note = plain(note);
    let asks = ASK.iter().any(|a| named(&note, a)) || named(&note, "szablon");
    if !asks {
        return Vec::new();
    }
    let mut out: Vec<&'static str> = Vec::new();
    let mut add = |k: &'static str| {
        if !out.contains(&k) {
            out.push(k);
        }
    };
    for (stem, kind) in NAMES {
        if named(&note, stem) {
            add(kind);
        }
    }
    let lesson = plain(lesson);
    let sheets = NAMES
        .iter()
        .any(|(s, k)| *k == "spreadsheet" && (named(&lesson, s) || named(&note, s)))
        || named(&lesson, "arkusz");
    if named(&note, "szablon") {
        add(if sheets { "spreadsheet" } else { "worksheet" });
    }
    // "zadanie w formie oddzielnego pliku": a file with tasks is the worksheet.
    let file = named(&note, "plik") && (named(&note, "oddzieln") || named(&note, "osobn"));
    if file && (named(&note, "zadan") || named(&note, "cwicz")) {
        add("worksheet");
    }
    out
}

/// The teacher's words ask for references to culture or pop culture.
pub fn culture(text: &str) -> bool {
    let t = plain(text);
    ["popkultur", "kultur", "film", "serial", "komiks", "piosen"]
        .iter()
        // "bez nawiązań do filmów": the refusal stands three words before.
        .any(|s| named_within(&t, s, 3))
}

/// The note asks for one slide to become two.
pub fn split(note: &str) -> bool {
    let t = plain(note);
    ["podziel", "podzial", "rozdziel", "rozbij"]
        .iter()
        .any(|s| named(&t, s))
        || ["dwa slajdy", "2 slajdy", "dwoch slajd"]
            .iter()
            .any(|s| t.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LESSON: &str = "Tworzenie baz danych w kampanii reklamowej. Ćwiczenia tworzenia baz \
        danych w arkuszu kalkulacyjnym. Indywidualna praca na komputerach, w programie exel.";

    #[test]
    fn test_pilot_note_asks_for_a_spreadsheet_and_a_worksheet() {
        let note =
            "gotowy szablon do wypełnienia przez uczniów oraz zadanie w formie oddzielnego pliku";
        assert_eq!(materials(note, LESSON), ["spreadsheet", "worksheet"]);
        // The same words in a lesson without spreadsheets.
        assert_eq!(materials(note, "Inwokacja"), ["worksheet"]);
    }

    #[test]
    fn test_named_materials_and_refused_ones() {
        assert_eq!(materials("Dodaj kartkówkę", ""), ["quiz"]);
        assert_eq!(
            materials("Przygotuj ćwiczenia z użyciem Exela", ""),
            ["spreadsheet"]
        );
        assert!(materials("Przygotuj lekcję bez kartkówki", "").is_empty());
        assert!(materials("Usuń kartkówkę i dodaj przykład", "").is_empty());
        assert!(materials("Uprość polecenia w karcie pracy", LESSON).is_empty());
        assert!(materials("Dodaj pracę w parach na początku", LESSON).is_empty());
    }

    #[test]
    fn test_culture_only_when_asked_for() {
        assert!(culture("Dodaj nawiązanie do popkultury"));
        assert!(culture("pokaż fragment filmu"));
        assert!(!culture("bez nawiązań do filmów i bez popkultury"));
        assert!(!culture(LESSON));
    }

    #[test]
    fn test_split_of_a_slide() {
        assert!(split("Podziel ten slajd na dwa"));
        assert!(split("zrób z tego 2 slajdy"));
        assert!(!split("Użyj liczb z karty pracy"));
    }
}
