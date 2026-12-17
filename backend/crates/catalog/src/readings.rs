//! Set readings (lektury). Codes and bibliographic facts; covers are drawn by the frontend
//! (typographic SVG, replaceable by photos later).

use serde::Serialize;

/// One reading.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Reading {
    /// Code.
    pub code: &'static str,
    /// Title.
    pub title: &'static str,
    /// Author.
    pub author: &'static str,
    /// Year of the first edition.
    pub year: u16,
}

/// Catalogue (extendable).
pub const READINGS: &[Reading] = &[
    Reading {
        code: "pan_tadeusz",
        title: "Pan Tadeusz",
        author: "Adam Mickiewicz",
        year: 1834,
    },
    Reading {
        code: "balladyna",
        title: "Balladyna",
        author: "Juliusz Słowacki",
        year: 1839,
    },
    Reading {
        code: "dziady_iii",
        title: "Dziady cz. III",
        author: "Adam Mickiewicz",
        year: 1832,
    },
    Reading {
        code: "kordian",
        title: "Kordian",
        author: "Juliusz Słowacki",
        year: 1834,
    },
    Reading {
        code: "lalka",
        title: "Lalka",
        author: "Bolesław Prus",
        year: 1890,
    },
    Reading {
        code: "wesele",
        title: "Wesele",
        author: "Stanisław Wyspiański",
        year: 1901,
    },
];

/// Find a reading by code.
pub fn reading(code: &str) -> Option<&'static Reading> {
    READINGS.iter().find(|r| r.code == code)
}

/// "Title - Author" label for documents.
pub fn label(code: &str) -> Option<String> {
    reading(code).map(|r| format!("{} - {}", r.title, r.author))
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_known_and_unknown_codes() {
        assert_eq!(
            super::label("balladyna").as_deref(),
            Some("Balladyna - Juliusz Słowacki")
        );
        assert!(super::reading("nieznana").is_none());
    }
}
