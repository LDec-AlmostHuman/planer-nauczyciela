//! 2026-12-11: a studio design made from a year-plan lesson is linked to that lesson
//! (`lesson_designs.lesson_id`). Making the plan's lessons again - a new outline approved, "Utwórz
//! ponownie", the rozkład imported again - deletes the old lessons, and the link went with them:
//! the class page lost the pack's "Gotowa" and the lesson its "Pakiet lekcji". The design keeps
//! its topic, so it is linked again to the new lesson of the same topic - only when exactly one
//! topic of the new plan matches, so a repeated topic ("Sprawdzian") is never guessed.

use std::collections::HashMap;

/// The studio keeps the first 200 characters of a lesson's topic (`from_lesson.rs`).
pub const TOPIC_CHARS: usize = 200;

/// A topic as compared: its first `TOPIC_CHARS` characters, without case and extra spaces.
pub fn key(topic: &str) -> String {
    let cut: String = topic.chars().take(TOPIC_CHARS).collect();
    cut.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Each design that lost its lesson (`orphans`: id and topic) with the one lesson of the plan
/// that starts the same topic (`lessons`: id, topic, and whether it continues the topic before -
/// a topic of several hours is linked by its first hour, as `from_lesson.rs` links it).
pub fn matches<D: Copy, L: Copy>(
    orphans: &[(D, &str)],
    lessons: &[(L, &str, bool)],
) -> Vec<(D, L)> {
    let mut by_key: HashMap<String, Option<L>> = HashMap::new();
    for &(id, topic, cont) in lessons {
        if !cont {
            by_key
                .entry(key(topic))
                .and_modify(|v| *v = None)
                .or_insert(Some(id));
        }
    }
    orphans
        .iter()
        .filter(|(_, topic)| !key(topic).is_empty())
        .filter_map(|&(d, topic)| by_key.get(&key(topic)).copied().flatten().map(|l| (d, l)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_design_finds_the_lesson_of_its_topic() {
        let lessons = [
            (1, "Inwokacja", false),
            (2, "Księga I  -  Gospodarstwo", false),
            (3, "Księga I  -  Gospodarstwo", true),
        ];
        let orphans = [
            ("a", "  inwokacja "),
            ("b", "Księga I - Gospodarstwo"),
            ("c", "Romantyzm"),
        ];
        assert_eq!(matches(&orphans, &lessons), [("a", 1), ("b", 2)]);
    }

    #[test]
    fn test_a_repeated_topic_or_an_empty_one_is_not_guessed() {
        let lessons = [
            (1, "Sprawdzian", false),
            (2, "Lekcja", false),
            (3, "Sprawdzian", false),
        ];
        let orphans = [("a", "Sprawdzian"), ("b", " "), ("c", "Lekcja")];
        assert_eq!(matches(&orphans, &lessons), [("c", 2)]);
    }

    #[test]
    fn test_a_long_topic_matches_by_what_the_studio_kept() {
        let long = "x".repeat(250);
        let kept: String = long.chars().take(TOPIC_CHARS).collect();
        assert_eq!(
            matches(&[("a", kept.as_str())], &[(1, long.as_str(), false)]),
            [("a", 1)]
        );
    }
}
