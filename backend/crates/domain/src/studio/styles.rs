//! Phase 21 (plan H7, the pilot teacher: "wybierz wzór"; "Jak chcesz żeby wyglądał scenariusz? albo Jak ma
//! wyglądać karta pracy? (nauczyciel może wpisać swoje wskazówki lub wziąć co proponuje AI)"):
//! the wzór of each material - a preset and the teacher's own words. Chosen in "Nowa lekcja",
//! kept in the lesson's settings, added to that material's prompt, and remembered per teacher
//! as the default for the next lesson.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The wzór of one material kind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialStyle {
    /// Preset code (`PRESETS`); empty or `standard` is the usual layout.
    #[serde(default)]
    pub preset: String,
    /// "Jak ma wyglądać?" in the teacher's words.
    #[serde(default)]
    pub note: String,
}

impl MaterialStyle {
    /// Nothing chosen: the usual layout and no words of the teacher's.
    pub fn is_plain(&self) -> bool {
        (self.preset.is_empty() || self.preset == "standard") && self.note.trim().is_empty()
    }
}

/// Wzór per material kind.
pub type Styles = BTreeMap<String, MaterialStyle>;

/// Longest "Jak ma wyglądać?" text.
pub const NOTE_MAX: usize = 600;

/// (kind, preset code, what the material looks like - Polish, for the prompt). `standard` is
/// the layout each kind's own prompt describes, so it adds nothing. The kinds the pilot teacher marked
/// "wybierz wzór": scenario, presentation, worksheet, note, quiz, test.
///
/// Phase 22 (the pilot teacher's prototype): the note's usual layout is the full study note ("Teoria",
/// 1000-1400 words); the one-page note it used to be is the wzór `page`. The worksheet's usual
/// layout has his parts A, B and C, so `levels` now keeps all three parts in the lesson.
pub const PRESETS: [(&str, &str, &str); 19] = [
    ("scenario", "standard", ""),
    (
        "scenario",
        "short",
        "scenariusz skrócony - najwyżej jedna strona: cele i przebieg w krótkich krokach (co robi nauczyciel, co robią uczniowie), bez rozbudowanych wyjaśnień; przykładowe odpowiedzi i typowe błędy tylko przy najważniejszym kroku.",
    ),
    (
        "scenario",
        "detailed",
        "scenariusz szczegółowy - przy każdym kroku dokładne słowa nauczyciela, pytania do klasy z oczekiwanymi odpowiedziami, typowe błędy uczniów i sposób reagowania, czas co do minuty oraz wskazówki do pracy z uczniami w różnym tempie.",
    ),
    ("presentation", "standard", ""),
    (
        "presentation",
        "short",
        "prezentacja krótka - 5-7 slajdów, tylko najważniejsze treści, najwyżej 3 punkty na slajdzie.",
    ),
    (
        "presentation",
        "visual",
        "prezentacja obrazowa - mało tekstu (2-3 krótkie punkty), na każdym slajdzie przykład, schemat albo opis ilustracji do pokazania; w notatkach to, co mówi nauczyciel.",
    ),
    ("worksheet", "standard", ""),
    (
        "worksheet",
        "practice",
        "karta ćwiczeń - 8-12 krótkich zadań do przećwiczenia, od najprostszych do trudniejszych, z jednym przykładem rozwiązanym na początku.",
    ),
    (
        "worksheet",
        "levels",
        "karta na trzech poziomach - części A (podstawowy), B (rozszerzony) i C (dla chętnych), po 2-3 zadania w każdej części, wszystkie do zrobienia na lekcji (bez pracy domowej).",
    ),
    ("note", "standard", ""),
    (
        "note",
        "page",
        "zamiast pełnej notatki - notatka na jedną stronę A4: 2-5 sekcji z krótkimi punktami (proste, pełne zdania), pole text puste lub najwyżej dwa zdania, słowniczek 3-6 pojęć.",
    ),
    (
        "note",
        "glossary",
        "zamiast pełnej notatki - słowniczek: przede wszystkim pojęcia z wyjaśnieniami i przykładami (8-15 pojęć w terms); sekcje tylko jako krótkie wprowadzenie.",
    ),
    (
        "note",
        "notebook",
        "zamiast pełnej notatki - notatka do zeszytu: krótkie punkty do przepisania (razem do 120 słów), pole text puste, najwyżej 3 pojęcia w słowniczku.",
    ),
    ("quiz", "standard", ""),
    (
        "quiz",
        "closed",
        "kartkówka zamknięta - tylko pytania wyboru (kind choice) z 3-4 odpowiedziami do wyboru, szybkie do sprawdzenia.",
    ),
    (
        "quiz",
        "open",
        "kartkówka otwarta - krótkie pytania otwarte i obliczenia, odpowiedź w 1-3 zdaniach.",
    ),
    ("test", "standard", ""),
    (
        "test",
        "closed",
        "test wyboru - wszystkie zadania zamknięte (kind choice) z czterema odpowiedziami do wyboru.",
    ),
    (
        "test",
        "exam",
        "w stylu egzaminu - zadania jak w arkuszach CKE (egzamin ósmoklasisty albo matura, zależnie od etapu): zamknięte i otwarte, polecenia w języku arkuszy, przy zadaniach otwartych zasady przyznawania punktów.",
    ),
];

/// A wzór the teacher may keep for this kind: a kind the assistant makes, a known preset, a
/// note of reasonable length.
pub fn valid(kind: &str, s: &MaterialStyle) -> bool {
    super::kinds::is_generated(kind)
        && (s.preset.is_empty() || PRESETS.iter().any(|(k, c, _)| *k == kind && *c == s.preset))
        && s.note.chars().count() <= NOTE_MAX
}

/// The prompt lines for this material's wzór (empty when nothing was chosen).
pub fn prompt(kind: &str, s: Option<&MaterialStyle>) -> String {
    let Some(s) = s else {
        return String::new();
    };
    let mut out = String::new();
    if let Some((_, _, text)) = PRESETS
        .iter()
        .find(|(k, c, t)| *k == kind && *c == s.preset && !t.is_empty())
    {
        out.push_str(&format!("\nWzór wybrany przez nauczyciela: {text}"));
    }
    let note = s.note.trim();
    if !note.is_empty() {
        out.push_str(&format!(
            "\nJak ma wyglądać ten materiał (wskazówki nauczyciela - mają pierwszeństwo przed wzorem): {note}"
        ));
    }
    out
}

/// `saved` with this lesson's choices on top, kind by kind (the teacher's defaults for the next
/// lesson); a kind chosen with the usual layout and no words drops its saved wzór.
pub fn remembered(saved: &Styles, chosen: &Styles) -> Styles {
    let mut out = saved.clone();
    for (k, s) in chosen {
        if s.is_plain() {
            out.remove(k);
        } else {
            out.insert(k.clone(), s.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(preset: &str, note: &str) -> MaterialStyle {
        MaterialStyle {
            preset: preset.into(),
            note: note.into(),
        }
    }

    #[test]
    fn test_presets_cover_pilot_kinds_and_start_with_standard() {
        for kind in [
            "scenario",
            "presentation",
            "worksheet",
            "note",
            "quiz",
            "test",
        ] {
            let codes: Vec<&str> = PRESETS
                .iter()
                .filter(|p| p.0 == kind)
                .map(|p| p.1)
                .collect();
            assert_eq!(codes.first(), Some(&"standard"), "{kind}");
            assert!(codes.len() >= 3, "{kind}");
        }
    }

    #[test]
    fn test_valid_prompt_and_remembered() {
        assert!(valid("scenario", &style("short", "")));
        assert!(valid("spreadsheet", &style("", "Dane o budżecie klasy")));
        assert!(
            !valid("scenario", &style("visual", "")),
            "a preset of another kind"
        );
        assert!(!valid("answer_key", &style("", "x")), "built, not made");
        assert!(!valid("quiz", &style("", &"a".repeat(NOTE_MAX + 1))));
        assert_eq!(prompt("quiz", Some(&style("standard", " "))), "");
        assert!(style("standard", " ").is_plain());
        let p = prompt("quiz", Some(&style("closed", "Bez pytań o daty")));
        assert!(
            p.contains("kartkówka zamknięta") && p.contains("Bez pytań o daty"),
            "{p}"
        );
        let saved = Styles::from([
            ("quiz".into(), style("open", "")),
            ("test".into(), style("exam", "")),
        ]);
        let chosen = Styles::from([("quiz".into(), style("closed", "x"))]);
        let r = remembered(&saved, &chosen);
        assert_eq!(r["quiz"], style("closed", "x"));
        assert_eq!(r["test"], style("exam", ""));
        // Back to the usual layout: nothing kept for that kind.
        let r = remembered(&r, &Styles::from([("test".into(), style("standard", ""))]));
        assert!(!r.contains_key("test"));
    }
}
