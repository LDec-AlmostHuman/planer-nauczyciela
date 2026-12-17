//! Phase 17 (user 2026-11-10: "excel is a must"): a rozkład from a spreadsheet (xlsx, csv) - rows
//! of cells. The topic column is the one headed "Temat" (the pilot teacher's template: "Nr lekcji | Temat
//! lekcji"), else the column with the longest texts (teachers add "Dział", "Godziny", "Uwagi"...).
//! The result is plain "N. topic" lines for `rozklad_import::parse`. Phase 22 (C3/C4): with the
//! hours column ("Godz.", "Godziny", "Liczba godzin", or a column of small numbers that do not
//! count the lessons), a topic of several hours is written "N. topic (2 godz.)".

use crate::rozklad_import::hours_value;

/// Plain rozkład text from table rows (first matching header row is skipped).
pub fn text(rows: &[Vec<String>]) -> String {
    let rows: Vec<&Vec<String>> = rows
        .iter()
        .filter(|r| r.iter().any(|c| !c.trim().is_empty()))
        .collect();
    let header = rows
        .iter()
        .position(|r| r.iter().any(|c| c.to_lowercase().contains("temat")));
    let column = match header.and_then(|h| {
        rows[h]
            .iter()
            .position(|c| c.to_lowercase().contains("temat"))
    }) {
        Some(c) => c,
        None => longest_column(&rows),
    };
    let body: Vec<&Vec<String>> = rows
        .iter()
        .skip(header.map_or(0, |h| h + 1))
        .copied()
        .collect();
    let hours = match header {
        Some(h) => rows[h].iter().position(|c| is_hours_header(c)),
        None => hours_column(&body, column),
    };
    let mut out = String::new();
    let mut n = 0;
    for r in body {
        let topic = r.get(column).map(|c| c.trim()).unwrap_or_default();
        if topic.chars().filter(|c| c.is_alphabetic()).count() < 2 {
            continue;
        }
        n += 1;
        let topic = topic.split_whitespace().collect::<Vec<_>>().join(" ");
        match hours.and_then(|c| r.get(c)).and_then(|c| hours_value(c)) {
            Some(h) if h > 1 => out.push_str(&format!("{n}. {topic} ({h} godz.)\n")),
            _ => out.push_str(&format!("{n}. {topic}\n")),
        }
    }
    out
}

/// "Godz.", "Godziny", "Liczba godzin", "h".
fn is_hours_header(cell: &str) -> bool {
    let c = cell.trim().to_lowercase();
    c.contains("godz") || c == "h"
}

/// Without a header: the first column other than the topics whose cells are all hours (small
/// numbers) and that does not number the lessons 1, 2, 3...
fn hours_column(body: &[&Vec<String>], topic: usize) -> Option<usize> {
    let width = body.iter().map(|r| r.len()).max().unwrap_or(0);
    (0..width).filter(|c| *c != topic).find(|&c| {
        let cells: Vec<&str> = body
            .iter()
            .filter_map(|r| r.get(c))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let numbers = cells.iter().all(|s| hours_value(s).is_some());
        let counting = cells
            .iter()
            .enumerate()
            .all(|(i, s)| s.parse::<usize>().is_ok_and(|n| n == i + 1));
        !cells.is_empty() && numbers && !(counting && cells.len() > 1)
    })
}

/// Column whose cells hold the most letters (the topics).
fn longest_column(rows: &[&Vec<String>]) -> usize {
    let width = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    (0..width)
        .max_by_key(|&c| {
            rows.iter()
                .map(|r| {
                    r.get(c)
                        .map_or(0, |v| v.chars().filter(|ch| ch.is_alphabetic()).count())
                })
                .sum::<usize>()
        })
        .unwrap_or(0)
}

/// Rows of a CSV file (separator `;`, `,` or tab - whichever the first lines use most; quotes
/// around cells allowed, Polish Excel saves CSV with `;`).
pub fn csv(text: &str) -> Vec<Vec<String>> {
    // Several lines: a title row above the table has no separators at all.
    let head: Vec<&str> = text.lines().take(10).collect();
    let sep = [',', '\t', ';']
        .into_iter()
        .max_by_key(|s| head.iter().map(|l| l.matches(*s).count()).sum::<usize>())
        .unwrap_or(';');
    text.lines().map(|l| split_csv(l, sep)).collect()
}

fn split_csv(line: &str, sep: char) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            c if c == sep && !quoted => cells.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    cells.push(cur);
    cells
}

#[cfg(test)]
mod tests {
    use super::{csv, text};
    use crate::rozklad_import::parse;

    fn row(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn test_topic_column_by_header() {
        let rows = vec![
            row(&["Rozkład materiału ZKR", "", ""]),
            row(&["Lp.", "Dział", "Temat lekcji", "Godz."]),
            row(&["1", "Dane", "Czym są dane?", "1"]),
            row(&["2", "Dane", "Zaliczenie", "1"]),
        ];
        let r = parse(&text(&rows));
        let topics: Vec<&str> = r.topics.iter().map(|t| t.topic.as_str()).collect();
        assert_eq!(topics, ["Czym są dane?", "Zaliczenie"]);
        assert_eq!(r.topics[1].checkpoint, Some("test"));
    }

    #[test]
    fn test_without_header_the_longest_column_wins() {
        let rows = vec![
            row(&["1", "Źródła pochodzenia danych", "1"]),
            row(&["2", "Dane wtórne", "1"]),
        ];
        assert_eq!(
            parse(&text(&rows)).topics[0].topic,
            "Źródła pochodzenia danych"
        );
    }

    #[test]
    fn test_the_hours_column_by_header_or_by_its_numbers() {
        // Phase 22 (C3/C4): "Temat lekcji · Godziny".
        let rows = vec![
            row(&["Temat lekcji", "Godziny"]),
            row(&["Czym są dane?", "2"]),
            row(&["Dane pierwotne", "1 godz."]),
        ];
        let got: Vec<(String, u32)> = parse(&text(&rows))
            .topics
            .into_iter()
            .map(|t| (t.topic, t.hours))
            .collect();
        assert_eq!(
            got,
            [("Czym są dane?".into(), 2), ("Dane pierwotne".into(), 1)]
        );
        // No header: lesson numbers 1, 2, 3 are not hours; the column of 2, 1, 3 is.
        let rows = vec![
            row(&["1", "Czym są dane?", "2"]),
            row(&["2", "Dane pierwotne", "1"]),
            row(&["3", "Projekt", "3"]),
        ];
        let hours: Vec<u32> = parse(&text(&rows)).topics.iter().map(|t| t.hours).collect();
        assert_eq!(hours, [2, 1, 3]);
    }

    #[test]
    fn test_a_pasted_excel_table_is_read_by_its_columns() {
        let r = crate::rozklad_import::read(
            "Temat lekcji\tGodziny\nCzym są dane, informacje?\t2\n\nSprawdzian\t1\n",
        );
        let got: Vec<(&str, u32)> = r
            .topics
            .iter()
            .map(|t| (t.topic.as_str(), t.hours))
            .collect();
        assert_eq!(got, [("Czym są dane, informacje?", 2), ("Sprawdzian", 1)]);
        // Text without tabs is read line by line as before.
        assert_eq!(
            crate::rozklad_import::read("1. Dane osobowe\n2. Ankieta\n")
                .topics
                .len(),
            2
        );
    }

    #[test]
    fn test_polish_excel_csv_with_semicolons_and_quotes() {
        let rows = csv("Rozkład ZKR\nNr lekcji;Temat lekcji\n1;\"Badania; ankiety\"\n2;Wywiad\n");
        assert_eq!(
            rows[2],
            vec!["1".to_string(), "Badania; ankiety".to_string()]
        );
        let topics: Vec<String> = parse(&text(&rows))
            .topics
            .into_iter()
            .map(|t| t.topic)
            .collect();
        assert_eq!(topics, ["Badania; ankiety", "Wywiad"]);
    }
}
