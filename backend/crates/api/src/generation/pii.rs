//! Personal-data guard: text sent to the gateway is scrubbed of e-mail addresses, phone
//! numbers and PESEL-like numbers (R05). Teachers are also told not to enter student data.

use regex::Regex;
use std::sync::OnceLock;

/// Replacement marker.
pub const MARK: &str = "[usunięto]";

fn patterns() -> &'static [Regex] {
    static P: OnceLock<Vec<Regex>> = OnceLock::new();
    P.get_or_init(|| {
        [
            r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
            r"\b\d{11}\b",
            r"(?:\+?48[\s-]?)?\b\d{3}[\s-]?\d{3}[\s-]?\d{3}\b",
        ]
        .iter()
        .filter_map(|p| Regex::new(p).ok())
        .collect()
    })
}

/// Scrub personal identifiers from free text.
pub fn scrub(text: &str) -> String {
    patterns().iter().fold(text.to_string(), |acc, re| {
        re.replace_all(&acc, MARK).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scrub_removes_email_pesel_and_phone() {
        let s = scrub("Kontakt: jan.kowalski@szkola.pl, PESEL 02270803628, tel. +48 601 234 567.");
        assert!(!s.contains("kowalski@"));
        assert!(!s.contains("02270803628"));
        assert!(!s.contains("601 234 567"));
    }

    #[test]
    fn test_scrub_keeps_ordinary_text_and_years() {
        let s = "Klasa 4, rok 2026/2027, 121 lekcji, egzamin PGF.08";
        assert_eq!(scrub(s), s);
    }
}
