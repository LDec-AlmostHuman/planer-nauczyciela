//! Step A1: a pupil's profile - the zalecenia the teacher ticks, a short note, and the pupil's own
//! "Jak chcesz się uczyć?". Planer keeps what to do for the pupil, not why.

use serde::{Deserialize, Serialize};

/// The longest note (characters).
pub const NOTE_MAX: usize = 300;

/// A zalecenie the teacher can tick: its code and the Polish name (prompts and documents).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Need {
    /// Code in the API and the database.
    pub code: &'static str,
    /// Polish name.
    pub name: &'static str,
}

/// The zalecenia, in the order the teacher sees them (the user's list, 2026-12-12).
pub const NEEDS: [Need; 8] = [
    Need {
        code: "more_time",
        name: "więcej czasu",
    },
    Need {
        code: "shorter_texts",
        name: "krótsze teksty",
    },
    Need {
        code: "step_by_step",
        name: "polecenia krok po kroku",
    },
    Need {
        code: "plain_language",
        name: "prosty język",
    },
    Need {
        code: "large_print",
        name: "większy druk",
    },
    Need {
        code: "visual_support",
        name: "wsparcie wizualne",
    },
    Need {
        code: "fewer_tasks",
        name: "mniej zadań naraz",
    },
    Need {
        code: "extended",
        name: "poziom rozszerzony",
    },
];

/// The ticked zalecenia as kept: each once, in the list's order; `None` when one is unknown.
pub fn clean_needs(ticked: &[String]) -> Option<Vec<String>> {
    if ticked.iter().any(|t| NEEDS.iter().all(|n| n.code != t)) {
        return None;
    }
    Some(
        NEEDS
            .iter()
            .filter(|n| ticked.iter().any(|t| t == n.code))
            .map(|n| n.code.to_string())
            .collect(),
    )
}

/// The note as kept (trimmed, one line); `None` when it is too long.
pub fn clean_note(note: &str) -> Option<String> {
    let n = note.split_whitespace().collect::<Vec<_>>().join(" ");
    (n.chars().count() <= NOTE_MAX).then_some(n)
}

/// The pupil's "Jak chcesz się uczyć?" (the four settings of the pupils' pages).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choices {
    /// Prosty język.
    #[serde(default)]
    pub plain: bool,
    /// Instrukcje krok po kroku.
    #[serde(default)]
    pub steps: bool,
    /// Większy tekst.
    #[serde(default)]
    pub large: bool,
    /// Tryb skupienia: one part at a time.
    #[serde(default)]
    pub focus: bool,
}

impl Choices {
    /// Until the pupil chooses: the settings the teacher's zalecenia speak for, so the page helps
    /// from the first sign-in. `None` when none of them is a page setting.
    pub fn from_needs(needs: &[String]) -> Option<Self> {
        let has = |code: &str| needs.iter().any(|n| n == code);
        let c = Self {
            plain: has("plain_language"),
            steps: has("step_by_step"),
            large: has("large_print"),
            focus: has("fewer_tasks"),
        };
        (c != Self::default()).then_some(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(codes: &[&str]) -> Vec<String> {
        codes.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn test_ticked_needs_are_kept_once_in_order() {
        assert_eq!(
            clean_needs(&v(&["large_print", "more_time", "large_print"])),
            Some(v(&["more_time", "large_print"]))
        );
        assert_eq!(clean_needs(&[]), Some(Vec::new()));
        assert_eq!(clean_needs(&v(&["more_time", "dysleksja"])), None);
    }

    #[test]
    fn test_the_note_is_one_short_line() {
        assert_eq!(
            clean_note("  pracuje\n wolniej  ").as_deref(),
            Some("pracuje wolniej")
        );
        assert!(clean_note(&"ż".repeat(NOTE_MAX)).is_some());
        assert_eq!(clean_note(&"ż".repeat(NOTE_MAX + 1)), None);
    }

    #[test]
    fn test_page_settings_follow_the_needs_until_the_pupil_chooses() {
        assert_eq!(Choices::from_needs(&v(&["more_time", "extended"])), None);
        assert_eq!(
            Choices::from_needs(&v(&["plain_language", "large_print"])),
            Some(Choices {
                plain: true,
                large: true,
                ..Choices::default()
            })
        );
    }
}
