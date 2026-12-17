//! Phase 25 stage 3b (2026-12-11): subjects whose podstawa programowa has official variants, a
//! text of its own each (2018/467 Zał. 1 and 3 as replaced by 2024/1019). A class picks its
//! variant ("Wariant"); the document it follows is found under `podstawa_subject`.
//!
//! - Język obcy nowożytny: one podstawa for every modern language, in the variants the
//!   regulation names - in liceum and technikum III.1.P with III.1.R (the first language
//!   continued from the primary school; the class's "rozszerzony" box picks III.1.R), III.DJ (a
//!   bilingual class, from the start in class I), III.2.0 (the second language from the start)
//!   and III.2 (the second language continued); in branżowa szkoła II stopnia (stage 3c)
//!   III.BS2.1, III.BS2.2 and III.BS2.0 (the language of BS I, first, second or begun there);
//!   in branżowa szkoła I stopnia (stage 3d, 2026/1012) III.BS1.1, III.BS1.2 and III.BS1.0 (the
//!   primary school's first or second language continued, or one begun in class I).
//! - Język łaciński (liceum and technikum): "nauka języka od podstaw" and "kontynuacja ze szkoły
//!   podstawowej".
//!
//! Stage 3c (2026-12-11): the variants depend on the school type too - each school's annex names
//! its own. Stage 4 (2026-12-11): in szkoła podstawowa, on the text the class follows - the
//! school type here is a document school type (`crate::primary`): the new text's język obcy
//! nowożytny is written per CEFR level (A1, A1+, A2, B1); stage 4c: the old one's per variant
//! (II.1, II.2 and their bilingual II.1.DJ, II.2.DJ - 2017/356 Zał. 2 as of 2024/996).

use std::collections::BTreeMap;

/// The modern languages that follow the one podstawa of język obcy nowożytny.
pub const LANGUAGES: &[&str] = &[
    "angielski",
    "niemiecki",
    "francuski",
    "hiszpanski",
    "rosyjski",
    "wloski",
];

/// The podstawa key of język obcy nowożytny (the documents are `jezyk_obcy.<variant>`).
pub const LANGUAGE_PODSTAWA: &str = "jezyk_obcy";

/// The school types of 2018/467 Zał. 1 - liceum (also for adults) and technikum.
const LO_TECHNIKUM: &[&str] = &["lo", "lo_dor", "technikum"];

/// The variants of język obcy nowożytny in liceum and technikum - the most common first: the
/// first language continued.
pub const LANGUAGE_VARIANTS: &[&str] = &["iii1", "iiidj", "iii20", "iii2"];

/// The variants of język obcy nowożytny in branżowa szkoła II stopnia - the most common first:
/// the language of BS I that was the first one in the primary school.
pub const BS2_LANGUAGE_VARIANTS: &[&str] = &["bs21", "bs22", "bs20"];

/// Stage 3d (2026-12-11): the variants of język obcy nowożytny in branżowa szkoła I stopnia
/// (2026/1012) - the first language of the primary school continued first.
pub const BS1_LANGUAGE_VARIANTS: &[&str] = &["bs11", "bs12", "bs10"];

/// Stage 4a (2026-12-11): the levels of język obcy nowożytny in the new primary text (2026/378,
/// Tabela nr 1) - the first language's expected level first (A2; B1 the higher one), then the
/// second language's (A1 in classes VII and VIII; A1+ the higher one). A bilingual class works
/// one level up.
pub const SP_LANGUAGE_VARIANTS: &[&str] = &["a2", "b1", "a1", "a1p"];

/// Stage 4c (2026-12-11): the variants of język obcy nowożytny in the old primary text - the
/// first language (classes IV-VIII) first, then the second (VII and VIII), then the bilingual
/// classes' (VII and VIII).
pub const SP_2017_LANGUAGE_VARIANTS: &[&str] = &["ii1", "ii2", "ii1dj", "ii2dj"];

/// Stage 4d (2026-12-12): the new text's level for a language class of an old-text variant, when
/// its copy for the next school year follows the new text (`primary::crosses`) - 2026/378 Zał. 2,
/// język obcy nowożytny: Tabela nr 1 ("poziom oczekiwany": A2 for the first language in IV-VIII,
/// A1 for the second in VII and VIII) and Tabela nr 2 (in a bilingual class A1 rises to A1+, and
/// A2 is realised as "A2 oraz wybrane wymagania szczegółowe podstawy programowej na poziomie
/// B1"). The teacher may still choose the higher level ("poziom wyższy").
pub const NEW_TEXT_LEVELS: &[(&str, &str)] = &[
    ("ii1", "a2"),
    ("ii2", "a1"),
    ("ii1dj", "a2"),
    ("ii2dj", "a1p"),
];

/// The new text's level for an old-text variant (`NEW_TEXT_LEVELS`).
pub fn new_text_level(variant: &str) -> Option<&'static str> {
    NEW_TEXT_LEVELS
        .iter()
        .find(|(old, _)| *old == variant)
        .map(|(_, new)| *new)
}

/// The variants of język łaciński - from the start first, as most liceum classes begin it.
pub const LATIN_VARIANTS: &[&str] = &["od_podstaw", "kontynuacja"];

/// The variants of a subject's podstawa in a school type; empty for a subject without variants
/// there.
pub fn variants(subject: &str, school_type: &str) -> &'static [&'static str] {
    let lo = LO_TECHNIKUM.contains(&school_type);
    if LANGUAGES.contains(&subject) {
        match school_type {
            _ if lo => LANGUAGE_VARIANTS,
            "bs1" => BS1_LANGUAGE_VARIANTS,
            "bs2" => BS2_LANGUAGE_VARIANTS,
            crate::primary::NEW_TEXT => SP_LANGUAGE_VARIANTS,
            crate::primary::OLD_TEXT => SP_2017_LANGUAGE_VARIANTS,
            _ => &[],
        }
    } else if subject == "lacinski" && lo {
        LATIN_VARIANTS
    } else {
        &[]
    }
}

/// Every school type with subjects with variants, and those subjects with their variants, for
/// the class form - with the old primary text's (`crate::primary::OLD_TEXT`).
pub fn all() -> BTreeMap<&'static str, BTreeMap<&'static str, &'static [&'static str]>> {
    crate::SCHOOL_TYPES
        .iter()
        .chain(crate::primary::DOCUMENT_ONLY)
        .map(|t| {
            let subjects: BTreeMap<_, _> = crate::SUBJECTS
                .iter()
                .filter(|s| !variants(s, t).is_empty())
                .map(|s| (*s, variants(s, t)))
                .collect();
            (*t, subjects)
        })
        .filter(|(_, subjects)| !subjects.is_empty())
        .collect()
}

/// The podstawa key a class's document is stored under: its subject, or for a subject with
/// variants in its school type `<podstawa>.<variant>` - the class's variant, else the first (a
/// class saved before it had the field, and a quick studio lesson without a class).
pub fn podstawa_subject(subject: &str, school_type: &str, variant: Option<&str>) -> String {
    let list = variants(subject, school_type);
    let Some(first) = list.first() else {
        return subject.to_string();
    };
    let v = variant.filter(|v| list.contains(v)).unwrap_or(first);
    let base = if LANGUAGES.contains(&subject) {
        LANGUAGE_PODSTAWA
    } else {
        subject
    };
    format!("{base}.{v}")
}

/// A key a podstawa document of a school type may be stored under: a subject without variants
/// there, or one variant of a subject with them (`jezyk_obcy.iii20` in liceum, not `angielski`
/// nor `jezyk_obcy`; `jezyk_obcy.bs21` only in branżowa II); stage 4a: a class band of a
/// subject split by band (`polski.iv-vi` in the new primary text, not `polski`).
pub fn is_podstawa_subject(key: &str, school_type: &str) -> bool {
    // Stage 4b: an area of edukacja wczesnoszkolna taught on its own (`wf.i-iii`).
    if crate::primary::is_early_key(key, school_type) {
        return true;
    }
    // B7: the school for pupils with an intellectual disability has its own keys only.
    if school_type == crate::special::SCHOOL_TYPE {
        return crate::special::is_key(key);
    }
    crate::SUBJECTS.iter().any(|s| {
        let bands = crate::primary::bands(s, school_type);
        if !bands.is_empty() {
            return bands.iter().any(|(_, _, b)| key == format!("{s}.{b}"));
        }
        match variants(s, school_type) {
            [] => *s == key,
            list => list
                .iter()
                .any(|v| podstawa_subject(s, school_type, Some(v)) == key),
        }
    })
}

/// The class subjects whose classes may follow a podstawa key (a new version is announced to
/// them; `podstawa_subject` then tells which of their classes do).
pub fn class_subjects(podstawa: &str) -> Vec<&'static str> {
    let base = podstawa.split_once('.').map_or(podstawa, |(b, _)| b);
    if base == LANGUAGE_PODSTAWA {
        return LANGUAGES.to_vec();
    }
    crate::SUBJECTS
        .iter()
        .copied()
        .filter(|s| *s == base)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_class_finds_its_variants_document() {
        let key = podstawa_subject;
        assert_eq!(key("polski", "lo", None), "polski");
        assert_eq!(key("polski", "lo", Some("iii1")), "polski");
        assert_eq!(key("angielski", "lo", Some("iii20")), "jezyk_obcy.iii20");
        assert_eq!(
            key("wloski", "technikum", Some("iiidj")),
            "jezyk_obcy.iiidj"
        );
        // No variant yet, or one of another subject or school: the first.
        assert_eq!(key("niemiecki", "lo_dor", None), "jezyk_obcy.iii1");
        assert_eq!(
            key("niemiecki", "lo", Some("od_podstaw")),
            "jezyk_obcy.iii1"
        );
        assert_eq!(key("niemiecki", "lo", Some("bs22")), "jezyk_obcy.iii1");
        assert_eq!(
            key("lacinski", "lo", Some("kontynuacja")),
            "lacinski.kontynuacja"
        );
        assert_eq!(key("lacinski", "lo", None), "lacinski.od_podstaw");
        assert_eq!(key("lacinski_antyk", "lo", None), "lacinski_antyk");
        // Stage 3c: branżowa II has variants of its own.
        assert_eq!(key("angielski", "bs2", Some("bs22")), "jezyk_obcy.bs22");
        assert_eq!(key("angielski", "bs2", Some("iii1")), "jezyk_obcy.bs21");
        // Stage 3d: and branżowa I.
        assert_eq!(key("wloski", "bs1", Some("bs10")), "jezyk_obcy.bs10");
        assert_eq!(key("wloski", "bs1", None), "jezyk_obcy.bs11");
        // Stage 4a: the new primary text's levels, the first language's expected one first.
        assert_eq!(key("angielski", "sp", Some("a1p")), "jezyk_obcy.a1p");
        assert_eq!(key("angielski", "sp", Some("iii1")), "jezyk_obcy.a2");
        // Stage 4c: the old primary text's variants.
        assert_eq!(
            key("angielski", "sp_2017", Some("ii1dj")),
            "jezyk_obcy.ii1dj"
        );
        assert_eq!(key("angielski", "sp_2017", Some("a2")), "jezyk_obcy.ii1");
        // A school type without variants: the subject itself.
        assert_eq!(key("angielski", "nieznany", Some("iii1")), "angielski");
    }

    #[test]
    fn test_a_document_is_stored_under_a_subject_or_a_variant() {
        assert!(is_podstawa_subject("polski", "lo"));
        assert!(is_podstawa_subject("jezyk_obcy.iii20", "technikum"));
        assert!(is_podstawa_subject("lacinski.kontynuacja", "lo_dor"));
        assert!(is_podstawa_subject("jezyk_obcy.bs20", "bs2"));
        assert!(!is_podstawa_subject("jezyk_obcy.bs20", "lo"));
        assert!(!is_podstawa_subject("jezyk_obcy.iii1", "bs2"));
        assert!(!is_podstawa_subject("angielski", "lo"));
        assert!(!is_podstawa_subject("jezyk_obcy", "lo"));
        assert!(!is_podstawa_subject("jezyk_obcy.iii3", "lo"));
        assert!(!is_podstawa_subject("lacinski", "lo"));
        // Stage 4a: the new primary text's class bands and levels.
        assert!(is_podstawa_subject("polski.iv-vi", "sp"));
        assert!(is_podstawa_subject("wf.v-vi", "sp"));
        assert!(is_podstawa_subject("zdrowie_seksualne.viii", "sp"));
        assert!(is_podstawa_subject("jezyk_obcy.a1p", "sp"));
        assert!(is_podstawa_subject("muzyka", "sp"));
        assert!(!is_podstawa_subject("polski", "sp"));
        assert!(!is_podstawa_subject("wf.iv-vi", "sp"));
        assert!(!is_podstawa_subject("jezyk_obcy.a2", "lo"));
        // Stage 4c: the old primary text's bands and variants.
        assert!(is_podstawa_subject("polski.iv-vi", "sp_2017"));
        assert!(is_podstawa_subject("historia.v-viii", "sp_2017"));
        assert!(is_podstawa_subject("jezyk_obcy.ii2dj", "sp_2017"));
        assert!(is_podstawa_subject("technika", "sp_2017"));
        assert!(is_podstawa_subject("wf.i-iii", "sp_2017"));
        assert!(!is_podstawa_subject("polski", "sp_2017"));
        assert!(!is_podstawa_subject("historia.iv-vi", "sp_2017"));
        assert!(!is_podstawa_subject("jezyk_obcy.a2", "sp_2017"));
    }

    #[test]
    fn test_a_new_version_reaches_the_subjects_that_follow_it() {
        assert_eq!(class_subjects("jezyk_obcy.iii2"), LANGUAGES);
        assert_eq!(class_subjects("lacinski.od_podstaw"), ["lacinski"]);
        assert_eq!(class_subjects("polski"), ["polski"]);
        assert!(class_subjects("nieznany").is_empty());
    }

    /// Stage 4d: every old variant has a level of the new text.
    #[test]
    fn test_every_old_variant_has_a_new_level() {
        for v in SP_2017_LANGUAGE_VARIANTS {
            let level = new_text_level(v).unwrap_or_else(|| panic!("{v}"));
            assert!(SP_LANGUAGE_VARIANTS.contains(&level), "{v} -> {level}");
        }
        assert_eq!(new_text_level("ii2dj"), Some("a1p"));
        assert_eq!(new_text_level("a2"), None);
    }

    #[test]
    fn test_every_subject_with_variants_is_in_the_catalog() {
        assert!(LANGUAGES.iter().all(|l| crate::valid(crate::SUBJECTS, l)));
        assert!(crate::valid(crate::SUBJECTS, "lacinski"));
        let all = all();
        assert_eq!(all["lo"].len(), LANGUAGES.len() + 1);
        assert_eq!(all["bs2"].len(), LANGUAGES.len());
        assert_eq!(all["bs1"].len(), LANGUAGES.len());
        // A class school type, or the old primary text's document school type (stage 4c).
        assert!(
            all.keys().all(|t| crate::valid(crate::SCHOOL_TYPES, t)
                || crate::primary::DOCUMENT_ONLY.contains(t))
        );
        // Stage 4a: the new primary text's levels; the old text's come with it (stage 4c).
        assert_eq!(all["sp"]["angielski"], SP_LANGUAGE_VARIANTS);
        assert_eq!(all["sp_2017"]["wloski"], SP_2017_LANGUAGE_VARIANTS);
        assert!(!all.contains_key("sp_dor"));
    }
}
