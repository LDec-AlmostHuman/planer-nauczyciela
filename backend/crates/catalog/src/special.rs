//! Phase 25 B7 (2026-12-12; the user: "Yes, as its own option"): szkoła podstawowa for pupils
//! with a moderate or severe intellectual disability - a school type of its own, with the
//! podstawa of its own (Dz.U. 2026 poz. 378 Zał. 3). § 5: from 2026/2027 in every class at once,
//! so it has one text and no class bands, unlike szkoła podstawowa's (`crate::primary`).
//!
//! The act: "Całość działań edukacyjnych ma charakter zintegrowany" - a class follows the whole
//! text, whatever its subject is called, unless it is one of the zajęcia the act names, whose
//! document holds its area (with porozumiewanie się, to be practised in all of them). Etyka is
//! one of the zajęcia too, but the act gives it no list: it follows the whole.

/// The class school type, and the one its documents are stored under.
pub const SCHOOL_TYPE: &str = "spec_sp";

/// The whole text's document, and the class subject that names it.
pub const WHOLE: &str = "ksztalcenie_spec_sp";

/// The zajęcia with a list of their own, each a document (`materials/build/podstawa_docs_spec_sp`).
pub const AREAS: &[&str] = &[
    "porozumiewanie_sie",
    "edukacja_srodowiskowa",
    "edukacja_spoleczna",
    "edukacja_osobista_zdrowotna",
    "edukacja_artystyczna",
    "wf",
];

/// The document a class of this school type follows in `subject`.
pub fn key(subject: &str) -> &str {
    if AREAS.contains(&subject) {
        subject
    } else {
        WHOLE
    }
}

/// A key a document of this school type may be stored under.
pub fn is_key(key: &str) -> bool {
    key == WHOLE || AREAS.contains(&key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primary::{class_school_types, document, following_subjects, text_for};

    #[test]
    fn test_a_class_follows_its_area_or_the_whole_in_every_grade_and_year() {
        let d = |s: &str, g, y: &str| document(s, SCHOOL_TYPE, g, y, None);
        let pair = |k: &str| (SCHOOL_TYPE.to_string(), k.to_string());
        for (g, y) in [(1, "2026/2027"), (5, "2026/2027"), (8, "2029/2030")] {
            assert_eq!(text_for(SCHOOL_TYPE, "polski", g, y), SCHOOL_TYPE);
            assert_eq!(d("wf", g, y), pair("wf"));
            assert_eq!(d("edukacja_spoleczna", g, y), pair("edukacja_spoleczna"));
            for s in [WHOLE, "etyka", "polski", "angielski", "inny"] {
                assert_eq!(d(s, g, y), pair(WHOLE), "{s}");
            }
        }
        // The ordinary primary school keeps its own WF.
        assert_eq!(document("wf", "sp", 4, "2026/2027", None).1, "wf.iv");
    }

    #[test]
    fn test_its_documents_and_the_classes_a_new_version_reaches() {
        assert!(crate::SCHOOL_TYPES.contains(&SCHOOL_TYPE));
        for k in AREAS.iter().chain([&WHOLE]) {
            assert!(crate::SUBJECTS.contains(k), "{k} is offered as a subject");
            assert!(crate::variants::is_podstawa_subject(k, SCHOOL_TYPE));
            assert_ne!(crate::pl::subject(k), "przedmiot ogólny", "{k}");
        }
        assert!(!crate::variants::is_podstawa_subject("polski", SCHOOL_TYPE));
        assert!(!crate::variants::is_podstawa_subject("wf.iv", SCHOOL_TYPE));
        assert_eq!(class_school_types(SCHOOL_TYPE), [SCHOOL_TYPE]);
        // A class of any subject may follow the whole; `document` then tells which do.
        assert!(following_subjects(WHOLE).contains(&"etyka"));
        assert_eq!(
            following_subjects("edukacja_spoleczna"),
            ["edukacja_spoleczna"]
        );
    }
}
