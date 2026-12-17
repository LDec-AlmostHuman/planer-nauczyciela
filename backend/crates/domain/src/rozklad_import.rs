//! Phase 17 (the pilot teacher, 2026-11-10): read a teacher's own "rozkład materiału" - a numbered list of
//! lesson topics (his template: "Nr lekcji | Temat lekcji", bold checkpoint rows) - from text: a
//! PDF text layer, OCR of a scan or photo (Tesseract in the browser) or a Word document.
//! OCR scrambles the lesson numbers ("I2", "J", "13," for 75), so rows are numbered by position;
//! a short token before the topic only marks where a row starts. Pure function, no IO.

use serde::Serialize;

/// One lesson of the imported rozkład.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportedTopic {
    /// Lesson number (position in the list, 1-based).
    pub seq: u32,
    /// Topic as written (light OCR clean-up only).
    pub topic: String,
    /// Checkpoint lesson (Ćwiczenia, Utrwalenie, Zaliczenie...), shown in bold.
    pub checkpoint: Option<&'static str>,
    /// Phase 22 (C3): hours of the topic ("2 godz." in an hours column or after the topic).
    pub hours: u32,
}

/// Parsed list and how trustworthy its numbering was.
#[derive(Debug, Clone, Serialize)]
pub struct ImportResult {
    /// Topics in order.
    pub topics: Vec<ImportedTopic>,
    /// Share of rows whose own number matched their position (1.0 = clean text, e.g. Word).
    pub numbering: f32,
}

/// Parse a rozkład from text (one row per line; wrapped topic lines are joined).
pub fn parse(text: &str) -> ImportResult {
    // Rows: the number as written, the topic and its hours.
    let mut rows: Vec<(Option<u32>, String, u32)> = Vec::new();
    // Word tables: the number and the topic are separate paragraphs ("1." then "Czym są dane?").
    let mut pending: Option<u32> = None;
    for raw in text.lines() {
        let fixed = tidy_line(raw);
        let line = fixed.as_str();
        // Phase 22 (C3): an hours cell ("2 godz.") belongs to the row before it.
        if let Some(h) = hours_cell(line) {
            if let Some(last) = rows.last_mut() {
                last.2 = h;
            }
            continue;
        }
        if let Some(n) = number_only(line) {
            // Phase 22 (C3): two number cells in a row ("2", then "2." of the next row) - the
            // first was the hours column of the row before.
            if let (Some(h @ 1..=9), Some(last)) = (pending, rows.last_mut()) {
                last.2 = h;
            }
            pending = Some(n);
            continue;
        }
        if line.is_empty() || is_noise(line) {
            continue;
        }
        // A lone number before a line that is itself a numbered row was a crumb (browser OCR
        // read a stray "6" above the pilot teacher's table), not a table cell.
        let numbered = row_start(line, false).filter(|(n, _)| n.is_some());
        if let (Some(n), None) = (pending.take(), &numbered) {
            rows.push((Some(n), clean(line), 1));
        } else if let Some((number, topic)) = numbered.or_else(|| row_start(line, rows.is_empty()))
        {
            rows.push((number, topic, 1));
        } else if let Some(last) = rows.last_mut() {
            // A wrapped topic continues in lower case ("...systemem" / "oceniania").
            if line.chars().next().is_some_and(char::is_lowercase) {
                last.1.push(' ');
                last.1.push_str(&clean(line));
            }
        }
    }
    let total = rows.len().max(1) as f32;
    let matching = rows
        .iter()
        .enumerate()
        .filter(|(i, (n, _, _))| *n == Some(*i as u32 + 1))
        .count() as f32;
    let topics = rows
        .into_iter()
        .enumerate()
        .map(|(i, (_, topic, hours))| {
            // Phase 22 (C3): "Temat (2 godz.)" - the hours written after the topic.
            let (topic, own) = hours_suffix(&topic);
            ImportedTopic {
                seq: i as u32 + 1,
                checkpoint: checkpoint(&topic),
                topic,
                hours: own.unwrap_or(hours),
            }
        })
        .collect();
    ImportResult {
        topics,
        numbering: matching / total,
    }
}

/// A new row: "12. Topic", "I2 Topic" (OCR digits), "=zf      Topic" (OCR crumb before a wide
/// gap). Before the first row only rows that start with a digit count (title lines are skipped).
fn row_start(line: &str, first: bool) -> Option<(Option<u32>, String)> {
    let (token, rest) = line.split_once(char::is_whitespace)?;
    let gap = rest.len() - rest.trim_start().len() >= 2;
    let rest = rest
        .trim_start()
        .trim_start_matches(['|', '.', ',', ';', ':', '-'])
        .trim_start();
    if token.chars().count() > 4 || rest.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return None;
    }
    let digit = token.chars().any(|c| c.is_ascii_digit());
    let lookalike = token
        .chars()
        .all(|c| "IlJj|O0%[](),.;:".contains(c) || c.is_ascii_digit());
    if first && !digit {
        return None;
    }
    if !(digit || lookalike || gap) {
        return None;
    }
    let number = token
        .trim_end_matches(['.', ',', ')', ';', ':'])
        .parse::<u32>()
        .ok();
    Some((number, clean(rest)))
}

/// Checkpoint kind of a topic (diacritics may be missing after OCR: "Cwiczenia").
pub fn checkpoint(topic: &str) -> Option<&'static str> {
    let t: String = topic
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            other => other,
        })
        .collect();
    let starts = |p: &str| t.starts_with(p);
    if starts("omowienie zaliczenia") || starts("omowienie sprawdzianu") || starts("poprawa") {
        Some("review_test")
    // Not "Test ...": in the pilot teacher's rozkład "Test maski" or "Test zwierciadła" are research methods.
    } else if starts("zalicz") || starts("sprawdzian") || starts("kartkowka") {
        Some("test")
    } else if starts("cwiczenia") {
        Some("practice")
    } else if starts("utrwalenie") || starts("powtorzenie") {
        Some("revision")
    } else if starts("podsumowanie") {
        Some("summary")
    } else {
        None
    }
}

mod lines;
use lines::{clean, hours_cell, hours_suffix, is_noise, number_only, tidy_line};

/// Phase 22 (C3): a checked topic line "Temat (2 godz.)" - the form the parse list and the simple
/// rozkład export print - as the topic and its hours.
pub fn split_hours(topic: &str) -> (String, Option<u32>) {
    hours_suffix(topic)
}

/// Phase 22 (C3/C4): the hours in a table cell - "2", "2 godz.", "2 h" (1-40).
pub fn hours_value(cell: &str) -> Option<u32> {
    let c = cell.trim();
    match c.parse::<u32>() {
        Ok(n) => (1..=40).contains(&n).then_some(n),
        Err(_) => hours_cell(c),
    }
}

/// Phase 22 (C4, the pilot teacher's prototype: "wklej tabelę", "Temat lekcji · Godziny" copied from Excel):
/// text as pasted or read from a file. A table copied from Excel or Word - cells separated by
/// tabs - is read by its columns (`rozklad_table`), other text line by line.
pub fn read(text: &str) -> ImportResult {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let tabbed = lines.iter().filter(|l| l.contains('\t')).count();
    if lines.len() >= 2 && tabbed * 2 >= lines.len() {
        let rows: Vec<Vec<String>> = lines
            .iter()
            .map(|l| l.split('\t').map(str::to_string).collect())
            .collect();
        return parse(&crate::rozklad_table::text(&rows));
    }
    parse(text)
}

#[cfg(test)]
mod tests;
