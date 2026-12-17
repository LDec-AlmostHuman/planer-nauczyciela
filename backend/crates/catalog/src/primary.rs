//! Phase 25 stage 4 (2026-12-11): szkoła podstawowa follows two texts at once until 2030.
//!
//! The new one (Dz.U. 2026 poz. 378 Zał. 2, as amended by 2026 poz. 958) is stored under the
//! school type `sp`; the old one (Dz.U. 2017 poz. 356 Zał. 2, as amended to 2025) under
//! `sp_2017`, a document school type no class picks. Which a class follows depends on its grade
//! and school year (2026/378 § 4 as amended by 2026/958):
//! - ust. 1: from 2026/2027 in classes I and IV, and in the years after in the classes after
//!   them; in szkoła podstawowa dla dorosłych from 2029/2030 in class VII, then in VIII;
//! - ust. 2: edukacja zdrowotna and zdrowie seksualne follow the new text in every class from
//!   2026/2027, kształcenie obronne in class VIII from 2027/2028. Ust. 2 names "szkoła
//!   podstawowa" only, so szkoła podstawowa dla dorosłych keeps ust. 1.
//!
//! The new text splits some subjects by class band ("Klasy IV–VI", "Klasy VII i VIII"; WF IV,
//! V–VI and VII–VIII; zdrowie seksualne each class): each band is a document of its own,
//! `<subject>.<band>` (`polski.iv-vi`), as each numbers its działy from 1 again. Stage 4c: the
//! old text splits its own (historia IV and V–VIII; WF as 2025/1052 wrote it anew).
//!
//! A class never changes text by moving up a year - the grade and the first year of the new text
//! rise together - so each text's subjects are its own: technika and wiedza o społeczeństwie in
//! the old text, zajęcia praktyczno-techniczne and edukacja obywatelska in the new (2026/378 names
//! no successor; neither does Planer).
//!
//! Stage 4d (2026-12-12): with one exception the act names itself. 2026/958 repeals the new
//! text's "EDUKACJA DLA BEZPIECZEŃSTWA" and "w latach szkolnych 2027/2028–2029/2030 w klasie VIII
//! szkoły podstawowej realizuje się podstawę programową … w zakresie przedmiotu kształcenie
//! obronne" - the class VIII subject the old text's EDB was. An EDB class follows kształcenie
//! obronne wherever the new text is in force for it (`SUCCESSORS`).
//!
//! The class copy for the next school year ("Przenieś na nowy rok szkolny", Phase 24) keeps the
//! grade for the year's new pupils, so it may cross from the old text to the new one (`crosses`):
//! class V of 2026/2027 follows the old text, class V of 2027/2028 the new.

use std::collections::BTreeMap;

/// The document school type of the new text (the class school type `sp` too).
pub const NEW_TEXT: &str = "sp";

/// The document school type of the old text.
pub const OLD_TEXT: &str = "sp_2017";

/// Document school types beyond the class school types (`crate::SCHOOL_TYPES`).
pub const DOCUMENT_ONLY: &[&str] = &[OLD_TEXT];

/// A school type documents are stored under: a class school type, except szkoła podstawowa dla
/// dorosłych (its classes follow the two primary texts), or a document school type of its own.
pub fn is_document_school_type(school_type: &str) -> bool {
    (crate::SCHOOL_TYPES.contains(&school_type) && school_type != "sp_dor")
        || DOCUMENT_ONLY.contains(&school_type)
}

/// Subjects that follow the new text earlier than the rest of their class (§ 4 ust. 2); stage
/// 4d: and EDB, whose class VIII follows kształcenie obronne from 2027/2028.
const EARLY: &[&str] = &[
    "edukacja_zdrowotna",
    "zdrowie_seksualne",
    "ksztalcenie_obronne",
    "edb",
];

/// Stage 4d: an old-text subject whose classes follow another subject's document in the new
/// text - EDB's kształcenie obronne (2026/958, the module's note).
const SUCCESSORS: &[(&str, &str)] = &[("edb", "ksztalcenie_obronne")];

/// The first school year (the year it starts in) in which a class follows the new text in a
/// subject; None for a school type that has one text.
pub fn new_text_from(school_type: &str, subject: &str, grade: u8) -> Option<i32> {
    let g = i32::from(grade);
    match (school_type, subject, grade) {
        ("sp", "edukacja_zdrowotna" | "zdrowie_seksualne", 4..=8) => Some(2026),
        ("sp", "ksztalcenie_obronne" | "edb", 8) => Some(2027),
        // Classes I-III: I from 2026/2027, II from 2027/2028, III from 2028/2029.
        ("sp", _, 1..=3) => Some(2025 + g),
        // Classes IV-VIII: IV from 2026/2027 … VIII from 2030/2031; the school for adults' VII
        // and VIII the same years.
        ("sp" | "sp_dor", _, _) => Some(2022 + g),
        _ => None,
    }
}

/// The year a school year ("2026/2027") starts in.
pub fn year_start(school_year: &str) -> Option<i32> {
    school_year.split('/').next()?.trim().parse().ok()
}

/// The document school type a class's subject follows: in szkoła podstawowa the new text or
/// the old one, elsewhere the class's own school type.
pub fn text_for<'a>(school_type: &'a str, subject: &str, grade: u8, school_year: &str) -> &'a str {
    match new_text_from(school_type, subject, grade) {
        Some(from) if year_start(school_year).is_some_and(|y| y >= from) => NEW_TEXT,
        Some(_) => OLD_TEXT,
        None => school_type,
    }
}

/// A band of classes: first and last grade, and its key.
pub type Band = (u8, u8, &'static str);

const IV_VI_VII_VIII: &[Band] = &[(4, 6, "iv-vi"), (7, 8, "vii-viii")];
const WF_BANDS: &[Band] = &[(4, 4, "iv"), (5, 6, "v-vi"), (7, 8, "vii-viii")];
/// Stage 4c: the old text's historia, "Klasa IV" and "Klasy V–VIII".
const HISTORIA_2017: &[Band] = &[(4, 4, "iv"), (5, 8, "v-viii")];
const EACH_CLASS: &[Band] = &[
    (4, 4, "iv"),
    (5, 5, "v"),
    (6, 6, "vi"),
    (7, 7, "vii"),
    (8, 8, "viii"),
];

/// The class bands a subject's documents are split into in a document school type.
pub fn bands(subject: &str, text: &str) -> &'static [Band] {
    match (text, subject) {
        (
            NEW_TEXT,
            "polski" | "historia" | "matematyka" | "informatyka" | "edukacja_zdrowotna"
            | "jezyk_mniejszosci" | "kaszubski",
        ) => IV_VI_VII_VIII,
        (NEW_TEXT, "wf") => WF_BANDS,
        (NEW_TEXT, "zdrowie_seksualne") => EACH_CLASS,
        (OLD_TEXT, "polski" | "matematyka" | "informatyka" | "jezyk_mniejszosci") => IV_VI_VII_VIII,
        (OLD_TEXT, "historia") => HISTORIA_2017,
        (OLD_TEXT, "wf") => WF_BANDS,
        _ => &[],
    }
}

/// Phase 25 stage 4b (2026-12-11): classes I-III of the new text follow edukacja
/// wczesnoszkolna (2026/378 Zał. 2, "I etap edukacyjny"), one integrated document - the subject
/// a class names there is a teacher's word for it, not a podstawa of its own. Stage 4c: so do
/// those of the old text (2017/356 Zał. 2, "I etap edukacyjny: klasy I–III").
pub const EARLY_EDUCATION: &str = "edukacja_wczesnoszkolna";

/// The classes of either text that follow edukacja wczesnoszkolna.
pub const EARLY_GRADES: (u8, u8) = (1, 3);

/// The document school types of szkoła podstawowa (both have classes I-III).
const PRIMARY_TEXTS: &[&str] = &[NEW_TEXT, OLD_TEXT];

/// The areas of edukacja wczesnoszkolna taught as subjects of their own in classes I-III (a
/// language teacher's, a WF teacher's, the optional etyka classes): each also stored as a
/// document of its own, `<subject>.i-iii`, holding only its area.
const OWN_AREAS: &[&str] = &[
    crate::variants::LANGUAGE_PODSTAWA,
    "jezyk_mniejszosci",
    "kaszubski",
    "wf",
    "etyka",
];
const EARLY_BAND: &str = "i-iii";

/// True for a class of `text` that follows edukacja wczesnoszkolna.
pub fn is_early(text: &str, grade: u8) -> bool {
    PRIMARY_TEXTS.contains(&text) && (EARLY_GRADES.0..=EARLY_GRADES.1).contains(&grade)
}

/// The document of a class subject in classes I-III: its area's when the subject is taught on
/// its own there (every language shares `jezyk_obcy.i-iii`), otherwise the whole of edukacja
/// wczesnoszkolna.
fn early_key(subject: &str) -> String {
    let base = if crate::variants::LANGUAGES.contains(&subject) {
        crate::variants::LANGUAGE_PODSTAWA
    } else {
        subject
    };
    if OWN_AREAS.contains(&base) {
        format!("{base}.{EARLY_BAND}")
    } else {
        EARLY_EDUCATION.to_string()
    }
}

/// A key of an area's own document, which a document of `school_type` may be stored under.
pub fn is_early_key(key: &str, school_type: &str) -> bool {
    PRIMARY_TEXTS.contains(&school_type)
        && OWN_AREAS.iter().any(|b| key == format!("{b}.{EARLY_BAND}"))
}

/// The variants a class may choose: none in classes I-III (edukacja wczesnoszkolna has no
/// levels), otherwise those of the text it follows.
pub fn variants_for(
    subject: &str,
    school_type: &str,
    grade: u8,
    school_year: &str,
) -> &'static [&'static str] {
    let text = text_for(school_type, subject, grade, school_year);
    if is_early(text, grade) {
        &[]
    } else {
        crate::variants::variants(subject, text)
    }
}

/// The class subjects whose classes may follow a document key - for its update notices: every
/// subject for edukacja wczesnoszkolna (a class of any subject in classes I-III follows it) and
/// for the whole of `special`'s text,
/// otherwise `variants::class_subjects`.
pub fn following_subjects(key: &str) -> Vec<&'static str> {
    if key == EARLY_EDUCATION || key == crate::special::WHOLE {
        return crate::SUBJECTS.to_vec();
    }
    let mut subjects = crate::variants::class_subjects(key);
    // Stage 4d: EDB's classes follow kształcenie obronne where the new text is in force for them.
    subjects.extend(
        SUCCESSORS
            .iter()
            .filter(|(_, new)| *new == key)
            .map(|(old, _)| *old),
    );
    subjects
}

/// Stage 4d (2026-12-12): whether a class's copy for another school year follows the other
/// primary text - the copy keeps the grade (Phase 24's "Przenieś na nowy rok szkolny"), and the
/// new text reaches a grade a year later than the one before it. Its plan's requirement codes
/// then name other requirements, and its version and variant are the old text's.
pub fn crosses(school_type: &str, subject: &str, grade: u8, from: &str, to: &str) -> bool {
    text_for(school_type, subject, grade, from) != text_for(school_type, subject, grade, to)
}

/// The band of a grade, for a subject split by band.
pub fn band(subject: &str, text: &str, grade: u8) -> Option<&'static str> {
    bands(subject, text)
        .iter()
        .find(|(a, b, _)| (*a..=*b).contains(&grade))
        .map(|(_, _, k)| *k)
}

/// The document a class follows: its document school type and the key it is stored under - a
/// band's (`polski.vii-viii`), a variant's (`jezyk_obcy.a2`), else the subject's.
pub fn document(
    subject: &str,
    school_type: &str,
    grade: u8,
    school_year: &str,
    variant: Option<&str>,
) -> (String, String) {
    let text = text_for(school_type, subject, grade, school_year);
    let subject = match SUCCESSORS.iter().find(|(old, _)| *old == subject) {
        Some((_, new)) if text == NEW_TEXT => new,
        _ => subject,
    };
    let key = if school_type == crate::special::SCHOOL_TYPE {
        // B7: the school for pupils with an intellectual disability - its area or the whole.
        crate::special::key(subject).to_string()
    } else if is_early(text, grade) {
        early_key(subject)
    } else {
        match band(subject, text, grade) {
            Some(b) => format!("{subject}.{b}"),
            None => crate::variants::podstawa_subject(subject, text, variant),
        }
    };
    (text.to_string(), key)
}

/// The class school types whose classes may follow a document school type.
pub fn class_school_types(text: &str) -> Vec<&str> {
    match text {
        NEW_TEXT | OLD_TEXT => vec!["sp", "sp_dor"],
        t => vec![t],
    }
}

/// For the class form: per class school type with two texts, the first school year of the new
/// text for each grade 1-8 - under "*" for most subjects, under its own key for a subject of
/// § 4 ust. 2. The form picks its document school type (and so its variants) from this, so the
/// rule has one source.
pub fn table() -> BTreeMap<&'static str, BTreeMap<&'static str, Vec<Option<i32>>>> {
    ["sp", "sp_dor"]
        .into_iter()
        .map(|t| {
            let row = |s: &str| (1..=8).map(|g| new_text_from(t, s, g)).collect::<Vec<_>>();
            let mut by: BTreeMap<_, _> = EARLY.iter().map(|s| (*s, row(s))).collect();
            by.retain(|_, r| *r != row("*"));
            by.insert("*", row("*"));
            (t, by)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_new_text_moves_up_a_class_each_year() {
        let t = |grade, year: &str| text_for("sp", "polski", grade, year);
        assert_eq!(t(1, "2026/2027"), NEW_TEXT);
        assert_eq!(t(4, "2026/2027"), NEW_TEXT);
        assert_eq!(t(2, "2026/2027"), OLD_TEXT);
        assert_eq!(t(5, "2026/2027"), OLD_TEXT);
        assert_eq!(t(8, "2026/2027"), OLD_TEXT);
        assert_eq!(t(5, "2027/2028"), NEW_TEXT);
        assert_eq!(t(3, "2028/2029"), NEW_TEXT);
        assert_eq!(t(7, "2028/2029"), OLD_TEXT);
        assert_eq!(t(8, "2030/2031"), NEW_TEXT);
        assert_eq!(t(4, "2025/2026"), OLD_TEXT);
        // Other school types have one text.
        assert_eq!(text_for("lo", "polski", 1, "2026/2027"), "lo");
    }

    #[test]
    fn test_some_subjects_follow_the_new_text_earlier() {
        let t = |s, grade, year: &str| text_for("sp", s, grade, year);
        assert_eq!(t("edukacja_zdrowotna", 8, "2026/2027"), NEW_TEXT);
        assert_eq!(t("zdrowie_seksualne", 6, "2026/2027"), NEW_TEXT);
        assert_eq!(t("ksztalcenie_obronne", 8, "2026/2027"), OLD_TEXT);
        assert_eq!(t("ksztalcenie_obronne", 8, "2027/2028"), NEW_TEXT);
        // Stage 4d: EDB's class VIII with it.
        assert_eq!(t("edb", 8, "2026/2027"), OLD_TEXT);
        assert_eq!(t("edb", 8, "2027/2028"), NEW_TEXT);
        assert_eq!(text_for("sp_dor", "edb", 8, "2027/2028"), OLD_TEXT);
        // The school for adults from 2029/2030 in class VII, without the exceptions.
        assert_eq!(text_for("sp_dor", "polski", 7, "2028/2029"), OLD_TEXT);
        assert_eq!(text_for("sp_dor", "polski", 7, "2029/2030"), NEW_TEXT);
        assert_eq!(text_for("sp_dor", "polski", 8, "2029/2030"), OLD_TEXT);
        assert_eq!(
            text_for("sp_dor", "edukacja_zdrowotna", 8, "2026/2027"),
            OLD_TEXT
        );
    }

    #[test]
    fn test_a_class_finds_its_bands_document() {
        let d = |s, g, y| document(s, "sp", g, y, None);
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(d("polski", 4, "2026/2027"), pair("sp", "polski.iv-vi"));
        assert_eq!(d("polski", 7, "2029/2030"), pair("sp", "polski.vii-viii"));
        assert_eq!(d("wf", 6, "2028/2029"), pair("sp", "wf.v-vi"));
        assert_eq!(
            d("zdrowie_seksualne", 7, "2026/2027"),
            pair("sp", "zdrowie_seksualne.vii")
        );
        assert_eq!(d("muzyka", 4, "2026/2027"), pair("sp", "muzyka"));
        assert_eq!(d("polski", 5, "2026/2027"), pair("sp_2017", "polski.iv-vi"));
        // Stage 4b: classes I-III follow edukacja wczesnoszkolna, or their area's own document.
        assert_eq!(d("polski", 1, "2026/2027"), pair("sp", EARLY_EDUCATION));
        assert_eq!(
            d("edukacja_wczesnoszkolna", 2, "2027/2028"),
            pair("sp", EARLY_EDUCATION)
        );
        assert_eq!(d("matematyka", 3, "2028/2029"), pair("sp", EARLY_EDUCATION));
        assert_eq!(
            d("angielski", 1, "2026/2027"),
            pair("sp", "jezyk_obcy.i-iii")
        );
        assert_eq!(d("wf", 1, "2026/2027"), pair("sp", "wf.i-iii"));
        assert_eq!(d("etyka", 2, "2027/2028"), pair("sp", "etyka.i-iii"));
        assert_eq!(
            d("kaszubski", 1, "2026/2027"),
            pair("sp", "kaszubski.i-iii")
        );
        assert_eq!(
            d("edukacja_wczesnoszkolna", 2, "2026/2027"),
            pair("sp_2017", EARLY_EDUCATION)
        );
        // Stage 4c: the old text's bands, areas and language variants.
        assert_eq!(
            d("polski", 8, "2026/2027"),
            pair("sp_2017", "polski.vii-viii")
        );
        assert_eq!(
            d("historia", 5, "2026/2027"),
            pair("sp_2017", "historia.v-viii")
        );
        assert_eq!(
            d("historia", 4, "2025/2026"),
            pair("sp_2017", "historia.iv")
        );
        assert_eq!(d("wf", 6, "2026/2027"), pair("sp_2017", "wf.v-vi"));
        assert_eq!(d("technika", 5, "2026/2027"), pair("sp_2017", "technika"));
        assert_eq!(
            d("polski", 3, "2026/2027"),
            pair("sp_2017", EARLY_EDUCATION)
        );
        assert_eq!(d("wf", 2, "2026/2027"), pair("sp_2017", "wf.i-iii"));
        assert_eq!(
            d("niemiecki", 3, "2027/2028"),
            pair("sp_2017", "jezyk_obcy.i-iii")
        );
        assert_eq!(
            document("angielski", "sp", 7, "2026/2027", Some("ii2dj")),
            pair("sp_2017", "jezyk_obcy.ii2dj")
        );
        assert_eq!(
            document("angielski", "sp", 6, "2026/2027", Some("a2")),
            pair("sp_2017", "jezyk_obcy.ii1")
        );
        assert_eq!(
            document("angielski", "sp", 4, "2026/2027", Some("b1")),
            pair("sp", "jezyk_obcy.b1")
        );
        assert_eq!(
            document("angielski", "sp", 4, "2026/2027", None),
            pair("sp", "jezyk_obcy.a2")
        );
    }

    #[test]
    fn test_classes_one_to_three_choose_no_variant() {
        assert!(variants_for("angielski", "sp", 1, "2026/2027").is_empty());
        assert!(variants_for("angielski", "sp", 3, "2028/2029").is_empty());
        assert_eq!(
            variants_for("angielski", "sp", 4, "2026/2027"),
            &["a2", "b1", "a1", "a1p"]
        );
        assert!(is_early_key("wf.i-iii", NEW_TEXT));
        assert!(is_early_key("jezyk_obcy.i-iii", NEW_TEXT));
        assert!(!is_early_key("wf.i-iii", "lo"));
        assert!(!is_early_key("polski.i-iii", NEW_TEXT));
        // Stage 4c: the old text's classes I-III too.
        assert!(variants_for("angielski", "sp", 2, "2026/2027").is_empty());
        assert_eq!(
            variants_for("angielski", "sp", 5, "2026/2027"),
            &["ii1", "ii2", "ii1dj", "ii2dj"]
        );
        assert!(is_early_key("etyka.i-iii", OLD_TEXT));
        assert!(crate::variants::is_podstawa_subject(
            EARLY_EDUCATION,
            NEW_TEXT
        ));
        assert!(crate::variants::is_podstawa_subject(
            "etyka.i-iii",
            NEW_TEXT
        ));
        assert_eq!(
            following_subjects(EARLY_EDUCATION).len(),
            crate::SUBJECTS.len()
        );
        assert_eq!(following_subjects("wf.i-iii"), vec!["wf"]);
    }

    /// Stage 4d (2026-12-12): an EDB class follows kształcenie obronne where the new text is in
    /// force for it, and a class's copy for the next year may cross to the new text.
    #[test]
    fn test_edb_follows_ksztalcenie_obronne_and_a_copy_may_cross() {
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        let d = |t, g, y| document("edb", t, g, y, None);
        assert_eq!(d("sp", 8, "2026/2027"), pair(OLD_TEXT, "edb"));
        assert_eq!(
            d("sp", 8, "2027/2028"),
            pair(NEW_TEXT, "ksztalcenie_obronne")
        );
        assert_eq!(d("sp_dor", 8, "2029/2030"), pair(OLD_TEXT, "edb"));
        assert_eq!(
            d("sp_dor", 8, "2030/2031"),
            pair(NEW_TEXT, "ksztalcenie_obronne")
        );
        assert_eq!(
            following_subjects("ksztalcenie_obronne"),
            vec!["ksztalcenie_obronne", "edb"]
        );
        assert_eq!(following_subjects("edb"), vec!["edb"]);

        let c = |t, s, g| crosses(t, s, g, "2026/2027", "2027/2028");
        assert!(c("sp", "polski", 5));
        assert!(c("sp", "polski", 2));
        assert!(c("sp", "edb", 8));
        assert!(!c("sp", "polski", 4), "the new text both years");
        assert!(!c("sp", "polski", 8), "the old text both years");
        assert!(!c("sp", "edukacja_zdrowotna", 7));
        assert!(!c("sp_dor", "polski", 7));
        assert!(!c("lo", "polski", 1));
        assert!(crosses("sp_dor", "polski", 7, "2028/2029", "2029/2030"));
    }

    #[test]
    fn test_the_form_gets_the_rule_as_a_table() {
        let t = table();
        assert_eq!(
            t["sp"]["*"],
            [2026, 2027, 2028, 2026, 2027, 2028, 2029, 2030].map(Some)
        );
        assert_eq!(t["sp"]["ksztalcenie_obronne"][7], Some(2027));
        assert_eq!(t["sp"]["edb"][7], Some(2027));
        assert!(!t["sp_dor"].contains_key("edb"));
        assert_eq!(t["sp_dor"]["*"][6], Some(2029));
        assert!(!t["sp_dor"].contains_key("edukacja_zdrowotna"));
    }
}
