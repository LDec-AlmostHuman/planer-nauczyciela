//! Line-level helpers of the rozkład parser (Phase 17): OCR crumbs and table borders, Word table
//! cells, page furniture, light clean-up of topic text.

/// Table borders read as "|" at the start, and a crumb in front of a real number
/// ("m  45.  Test kolażowy" -> "45.  Test kolażowy"), are removed before parsing.
pub(super) fn tidy_line(raw: &str) -> String {
    let line = raw.trim().trim_start_matches(['|', '[', ']']).trim_start();
    let mut parts = line.splitn(3, char::is_whitespace);
    if let (Some(first), Some(_)) = (parts.next(), parts.next()) {
        let rest = line[first.len()..].trim_start();
        let second = rest.split_whitespace().next().unwrap_or_default();
        let crumb = first.chars().count() <= 3 && !first.chars().any(|c| c.is_ascii_digit());
        let numbered = second
            .trim_end_matches(['.', ',', ')'])
            .parse::<u32>()
            .is_ok();
        if crumb && numbered {
            return rest.to_string();
        }
    }
    line.to_string()
}

/// A cell holding only a lesson number ("12." / "12").
pub(super) fn number_only(line: &str) -> Option<u32> {
    let n = line.trim_end_matches(['.', ')']);
    (!n.is_empty() && n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit()))
        .then(|| n.parse().ok())
        .flatten()
}

/// Lines that are never topics: page furniture, the closing note, OCR crumbs.
pub(super) fn is_noise(line: &str) -> bool {
    let lower = line.to_lowercase();
    let letters = line.chars().filter(|c| c.is_alphabetic()).count();
    letters < 3
        || lower.starts_with("rozkład materiału")
        || lower.starts_with("strona ")
        || lower == "nr"
        || lower.starts_with("nr lekcji")
        || lower.starts_with("temat lekcji")
        || lower.starts_with("lekcji")
        || (lower.starts_with("nr") && lower.contains("temat"))
}

/// Light OCR clean-up: "Za|iczenie" -> "Zaliczenie" ("|" inside a word), a standalone "|"
/// (a table border) dropped, single spaces, no stray edge marks.
pub(super) fn clean(s: &str) -> String {
    s.split_whitespace()
        .filter(|w| *w != "|")
        .map(|w| {
            let n = w.chars().count();
            w.chars()
                .enumerate()
                .map(|(i, c)| {
                    if c == '|' && i > 0 && i + 1 < n {
                        'l'
                    } else {
                        c
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| c == '|' || c == '_')
        .trim()
        .to_string()
}

/// Phase 22 (C3): an hours cell - "2 godz.", "2 h", "(2godz)" - with its number (1-40). A bare
/// number is a lesson number (`number_only`).
pub(super) fn hours_cell(line: &str) -> Option<u32> {
    let s = line
        .trim()
        .trim_matches(|c| c == '(' || c == ')')
        .trim()
        .to_lowercase();
    let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
    let unit = s[digits.len()..].trim().trim_end_matches('.');
    let n: u32 = digits.parse().ok()?;
    let units = ["godz", "godziny", "godzin", "godzina", "h"];
    (units.contains(&unit) && (1..=40).contains(&n)).then_some(n)
}

/// Phase 22 (C3): a topic ending in its hours ("Temat (2 godz.)", "Temat - 2 h") without them,
/// and the hours.
pub(super) fn hours_suffix(topic: &str) -> (String, Option<u32>) {
    let words: Vec<&str> = topic.split_whitespace().collect();
    for take in [2, 1] {
        if words.len() <= take {
            continue;
        }
        let (head, tail) = words.split_at(words.len() - take);
        if let Some(h) = hours_cell(&tail.join(" ")) {
            let head = head
                .join(" ")
                .trim_end_matches([' ', '-', '\u{2013}', ',', ':', '('])
                .to_string();
            return (head, Some(h));
        }
    }
    (topic.to_string(), None)
}
