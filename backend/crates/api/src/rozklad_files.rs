//! Phase 17: text of a teacher's rozkład file read on the server - Word (.docx), Excel (.xlsx),
//! CSV, plain text and Markdown (user 2026-11-10: text formats are more reliable than scans;
//! "excel is a must"). PDFs and images are read in the browser (pdf.js, Tesseract). Old binary
//! .xls/.doc are not read - the UI asks to save them as .xlsx/.docx.

use regex::Regex;
use std::io::Read;
use std::sync::OnceLock;

/// Rozkład text of a file, or None when the server does not read this kind of file.
pub fn text(file_name: &str, bytes: &[u8]) -> Option<String> {
    let name = file_name.to_lowercase();
    let ext = name.rsplit('.').next().unwrap_or_default();
    match ext {
        "docx" => crate::routes::studio::extract::docx(bytes),
        "txt" | "md" => Some(utf8(bytes)),
        "csv" => Some(domain::rozklad_table::text(&domain::rozklad_table::csv(
            &utf8(bytes),
        ))),
        "xlsx" => xlsx_rows(bytes).map(|rows| domain::rozklad_table::text(&rows)),
        _ => None,
    }
}

/// UTF-8 text without a byte-order mark (invalid bytes replaced).
fn utf8(bytes: &[u8]) -> String {
    let b = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    String::from_utf8_lossy(b).into_owned()
}

fn part(zip: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, name: &str) -> Option<String> {
    let entry = zip.by_name(name).ok()?;
    let mut s = String::new();
    entry.take(50 * 1024 * 1024).read_to_string(&mut s).ok()?;
    Some(s)
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("valid regex"))
}

/// Rows of the first worksheet of an .xlsx file (shared strings, inline strings and numbers).
pub fn xlsx_rows(bytes: &[u8]) -> Option<Vec<Vec<String>>> {
    static SI: OnceLock<Regex> = OnceLock::new();
    static T: OnceLock<Regex> = OnceLock::new();
    static ROW: OnceLock<Regex> = OnceLock::new();
    static CELL: OnceLock<Regex> = OnceLock::new();
    static V: OnceLock<Regex> = OnceLock::new();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let shared: Vec<String> = part(&mut zip, "xl/sharedStrings.xml")
        .map(|xml| {
            re(&SI, r"(?s)<si>(.*?)</si>")
                .captures_iter(&xml)
                .map(|c| {
                    re(&T, r"(?s)<t[^>]*>(.*?)</t>")
                        .captures_iter(&c[1])
                        .map(|t| unescape(&t[1]))
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default();
    let sheet_name = (0..zip.len())
        .filter_map(|i| zip.by_index(i).ok().map(|f| f.name().to_string()))
        .filter(|n| n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml"))
        .min_by_key(|n| {
            n.len() * 1000
                + n.chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>()
                    .parse::<usize>()
                    .unwrap_or(0)
        })?;
    let sheet = part(&mut zip, &sheet_name)?;
    let mut rows = Vec::new();
    for r in re(&ROW, r"(?s)<row[^>]*>(.*?)</row>").captures_iter(&sheet) {
        let mut row: Vec<String> = Vec::new();
        for c in
            re(&CELL, r#"(?s)<c r="([A-Z]+)\d+"([^>]*?)(?:/>|>(.*?)</c>)"#).captures_iter(&r[1])
        {
            let col = column(&c[1]);
            let attrs = &c[2];
            let inner = c.get(3).map_or("", |m| m.as_str());
            let value = if attrs.contains(r#"t="s""#) {
                re(&V, r"<v>(.*?)</v>")
                    .captures(inner)
                    .and_then(|v| v[1].parse::<usize>().ok())
                    .and_then(|i| shared.get(i).cloned())
                    .unwrap_or_default()
            } else if attrs.contains(r#"t="inlineStr""#) {
                re(&T, r"(?s)<t[^>]*>(.*?)</t>")
                    .captures_iter(inner)
                    .map(|t| unescape(&t[1]))
                    .collect()
            } else {
                re(&V, r"<v>(.*?)</v>")
                    .captures(inner)
                    .map(|v| unescape(&v[1]))
                    .unwrap_or_default()
            };
            if row.len() <= col {
                row.resize(col + 1, String::new());
            }
            row[col] = value;
        }
        rows.push(row);
    }
    Some(rows)
}

/// "A" -> 0, "B" -> 1, "AA" -> 26.
fn column(letters: &str) -> usize {
    letters
        .bytes()
        .fold(0, |n, b| n * 26 + usize::from(b - b'A') + 1)
        - 1
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::{column, text};

    #[test]
    fn test_columns_and_plain_text() {
        assert_eq!((column("A"), column("B"), column("AA")), (0, 1, 26));
        let t = text(
            "rozklad.md",
            "\u{feff}# Rozkład\n\n1. Czym są dane?\n2. Zaliczenie\n".as_bytes(),
        )
        .unwrap();
        assert!(t.starts_with("# Rozkład"));
        assert!(text("stary.xls", b"x").is_none());
    }
}
