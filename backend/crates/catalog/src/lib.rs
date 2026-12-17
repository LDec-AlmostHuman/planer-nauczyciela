//! Reference codes (school types, forms of study, voivodeships, subjects, qualifications).
//! Only codes live here; human-readable labels are in the frontend `translations.ts`.

pub mod pl;
pub mod primary;
pub mod readings;
pub mod special;
pub mod variants;

use serde::Serialize;

/// School types below higher education.
pub const SCHOOL_TYPES: &[&str] = &[
    "sp",
    "sp_dor",
    // Phase 25 B7 (2026-12-12): szkoła podstawowa for pupils with a moderate or severe
    // intellectual disability (`special`).
    "spec_sp",
    "lo",
    "lo_dor",
    "technikum",
    "bs1",
    "bs2",
    "policealna",
    "kkz",
    "spec_pdp",
];

/// School types that teach vocational qualifications.
pub const VOCATIONAL: &[&str] = &["technikum", "bs1", "bs2", "policealna", "kkz"];

/// Forms of study. `zaoczna` is planned in zjazdy, the others weekly.
pub const STUDY_FORMS: &[&str] = &["dzienna", "wieczorowa", "zaoczna"];

/// The 16 voivodeships (ASCII codes).
pub const VOIVODESHIPS: &[&str] = &[
    "dolnoslaskie",
    "kujawsko_pomorskie",
    "lubelskie",
    "lubuskie",
    "lodzkie",
    "malopolskie",
    "mazowieckie",
    "opolskie",
    "podkarpackie",
    "podlaskie",
    "pomorskie",
    "slaskie",
    "swietokrzyskie",
    "warminsko_mazurskie",
    "wielkopolskie",
    "zachodniopomorskie",
];

/// Subjects (extendable; `inny` = other).
pub const SUBJECTS: &[&str] = &[
    "polski",
    "angielski",
    "niemiecki",
    // Phase 25 stage 3b (2026-12-11): the modern languages sharing the one podstawa.
    "francuski",
    "hiszpanski",
    "rosyjski",
    "wloski",
    "matematyka",
    "fizyka",
    "historia",
    "biologia",
    "chemia",
    "geografia",
    "informatyka",
    "biznes_zarzadzanie",
    // Phase 25 (2026-12-11): the other general-education subjects of liceum and technikum.
    "lacinski",
    "lacinski_antyk",
    "filozofia",
    "wos",
    "edukacja_obywatelska",
    "muzyka",
    "plastyka",
    "historia_muzyki",
    "historia_tanca",
    "historia_sztuki",
    "wf",
    "edb",
    "edukacja_zdrowotna",
    "zdrowie_seksualne",
    "etyka",
    "jezyk_mniejszosci",
    "kaszubski",
    // Phase 25 stage 3d (2026-12-11): the special school preparing for work - one podstawa for
    // the whole school (2026/1012 Zał. 2), not per subject.
    "przysposobienie_pdp",
    // Phase 25 stage 4a (2026-12-11): subjects of szkoła podstawowa (2026/378, 2026/958).
    "przyroda",
    "zajecia_praktyczno_techniczne",
    "ksztalcenie_obronne",
    // Stage 4b (2026-12-11): classes I-III (catalog::primary::EARLY_EDUCATION).
    "edukacja_wczesnoszkolna",
    // Stage 4c (2026-12-11): a subject of the old primary text only (2017/356 Zał. 2).
    "technika",
    // Phase 25 B7 (2026-12-12): the school type `spec_sp` - the whole podstawa and its zajęcia
    // (`special::AREAS`; wychowanie fizyczne is above).
    "ksztalcenie_spec_sp",
    "porozumiewanie_sie",
    "edukacja_srodowiskowa",
    "edukacja_spoleczna",
    "edukacja_osobista_zdrowotna",
    "edukacja_artystyczna",
    "marketing_reklama",
    "inny",
];

/// Vocational qualifications related to the first focus (marketing & advertising).
pub const QUALIFICATIONS: &[&str] = &["pgf07", "pgf08", "han01", "han02"];

/// All codes for the `/api/reference` endpoint.
#[derive(Debug, Serialize)]
pub struct Catalog {
    /// School types.
    pub school_types: &'static [&'static str],
    /// Forms of study.
    pub study_forms: &'static [&'static str],
    /// Voivodeships.
    pub voivodeships: &'static [&'static str],
    /// Subjects.
    pub subjects: &'static [&'static str],
    /// Qualifications.
    pub qualifications: &'static [&'static str],
    /// Set readings.
    pub readings: &'static [readings::Reading],
    /// Phase 25 stage 3b: the subjects whose podstawa has official variants, with them; stage 3c:
    /// per school type (`variants["bs2"]["angielski"]`).
    pub variants: std::collections::BTreeMap<
        &'static str,
        std::collections::BTreeMap<&'static str, &'static [&'static str]>,
    >,
    /// Phase 25 stage 4a: szkoła podstawowa's rule of which text a class follows
    /// (`primary::table`) - its variants are those of that text's document school type.
    pub new_text_from: std::collections::BTreeMap<
        &'static str,
        std::collections::BTreeMap<&'static str, Vec<Option<i32>>>,
    >,
    /// Phase 25 stage 4b: per document school type, the classes that follow edukacja
    /// wczesnoszkolna (`primary::EARLY_GRADES`) - they choose no variant.
    pub early_grades: std::collections::BTreeMap<&'static str, (u8, u8)>,
    /// Phase 25 stage 4d: the new primary text's level for each old-text language variant, for a
    /// class copied to a year of the new text (`variants::NEW_TEXT_LEVELS`).
    pub new_text_levels: std::collections::BTreeMap<&'static str, &'static str>,
}

/// The full catalog.
pub fn catalog() -> Catalog {
    Catalog {
        school_types: SCHOOL_TYPES,
        study_forms: STUDY_FORMS,
        voivodeships: VOIVODESHIPS,
        subjects: SUBJECTS,
        qualifications: QUALIFICATIONS,
        readings: readings::READINGS,
        variants: variants::all(),
        new_text_from: primary::table(),
        early_grades: [
            (primary::NEW_TEXT, primary::EARLY_GRADES),
            (primary::OLD_TEXT, primary::EARLY_GRADES),
        ]
        .into(),
        new_text_levels: variants::NEW_TEXT_LEVELS.iter().copied().collect(),
    }
}

/// True when `code` is in `list`.
pub fn valid(list: &[&str], code: &str) -> bool {
    list.contains(&code)
}

/// Phase 24 B (Phase 20 revision 2, item 16 - "inna (wpisz)"): a code from `list`, or the
/// teacher's own name for something the list does not have - one line, not blank, at most `max`
/// characters. The name is stored in place of the code; labels show it as written.
pub fn code_or_own(list: &[&str], value: &str, max: usize) -> bool {
    valid(list, value)
        || (!value.trim().is_empty()
            && value.chars().count() <= max
            && !value.contains(['\n', '\r']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_code_or_the_teachers_own_name() {
        assert!(code_or_own(QUALIFICATIONS, "pgf08", 120));
        assert!(code_or_own(
            QUALIFICATIONS,
            "Technik grafiki i poligrafii cyfrowej",
            120
        ));
        assert!(!code_or_own(QUALIFICATIONS, "   ", 120));
        assert!(!code_or_own(QUALIFICATIONS, "dwie\nlinie", 120));
        assert!(!code_or_own(QUALIFICATIONS, &"x".repeat(121), 120));
    }

    #[test]
    fn test_sixteen_voivodeships() {
        assert_eq!(VOIVODESHIPS.len(), 16);
    }

    #[test]
    fn test_vocational_types_are_school_types() {
        assert!(VOCATIONAL.iter().all(|v| valid(SCHOOL_TYPES, v)));
    }
}
