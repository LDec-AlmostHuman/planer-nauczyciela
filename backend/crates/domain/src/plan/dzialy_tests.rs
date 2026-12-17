//! Phase 25 B4 (2026-12-12): "Działy w tym roku".

use super::*;
use crate::plan::curriculum::CurriculumFile;
use crate::plan::official::{for_class, sections_for_class};

fn sec(code: &str) -> Section {
    Section {
        code: code.into(),
        title: format!("Dział {code}"),
    }
}

fn req(code: &str) -> OfficialRequirement {
    OfficialRequirement {
        code: code.into(),
        text: format!("wymaganie {code};"),
        optional: None,
    }
}

fn codes(list: &[OfficialRequirement]) -> Vec<&str> {
    list.iter().map(|r| r.code.as_str()).collect()
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

fn data(file: &str) -> CurriculumFile {
    let path = format!(
        "{}/../../../data/podstawa/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&path).expect("data file")).expect(file)
}

#[test]
fn test_the_dzialy_are_the_headings_with_none_above_them() {
    let sections = vec![
        sec("I"),
        sec("I.1"),
        sec("I.2"),
        sec("II"),
        sec("ZR III"),
        sec("ZR III.1"),
    ];
    let tops: Vec<&str> = top_level(&sections)
        .iter()
        .map(|t| t.code.as_str())
        .collect();
    assert_eq!(tops, ["I", "II", "ZR III"]);
}

#[test]
fn test_a_year_keeps_its_dzialy_with_their_headings_and_zakres_rozszerzony() {
    let sections = vec![sec("I"), sec("I.1"), sec("II"), sec("ZR III")];
    let list = vec![
        req("I.1.1"),
        req("ZR I.1.2"),
        req("II.1"),
        req("ZR III.1"),
        req("X"),
    ];
    let (got, heads) = this_year(list.clone(), sections.clone(), &s(&["I", "ZR III"]));
    // A ZR code under a basic heading belongs to its dział; one under no dział stays.
    assert_eq!(codes(&got), ["I.1.1", "ZR I.1.2", "ZR III.1", "X"]);
    let heads: Vec<&str> = heads.iter().map(|h| h.code.as_str()).collect();
    assert_eq!(heads, ["I", "I.1", "ZR III"]);
    // Nothing chosen, everything chosen, or only codes that are no dział: the whole part.
    for none in [s(&[]), s(&["I", "II", "ZR III"]), s(&["I.1", "XX"])] {
        assert_eq!(this_year(list.clone(), sections.clone(), &none).0, list);
    }
}

#[test]
fn test_a_choice_counts_only_for_the_document_it_was_made_for() {
    let c = ChosenDzialy {
        document: "lo/historia".into(),
        codes: s(&["I", "II"]),
    };
    assert_eq!(c.for_document("lo/historia"), ["I", "II"]);
    assert!(c.for_document("lo/geografia").is_empty());
}

#[test]
fn test_a_choice_is_short_codes_each_once() {
    assert!(valid(&s(&["I", "LIX", "ZR XVII"])));
    assert!(valid(&[]));
    assert!(!valid(&s(&["I", "I"])));
    assert!(!valid(&s(&[" "])));
    assert!(!valid(&s(&[&"X".repeat(31)])));
    assert!(!valid(
        &(0..=MAX_CODES).map(|i| i.to_string()).collect::<Vec<_>>()
    ));
}

#[test]
fn test_the_real_texts_split_by_dzial() {
    // Historia LO: 59 działy; the first year's eight keep their own requirements only.
    let h = data("historia-lo-technikum-2024.json");
    let list = for_class(&h.requirements, None, false, false);
    let sections = sections_for_class(&h.sections, &list);
    assert_eq!(top_level(&sections).len(), 59);
    let first = s(&["I", "II", "III", "IV", "V", "VI", "VII", "VIII"]);
    let (got, heads) = this_year(list.clone(), sections.clone(), &first);
    assert!(
        !got.is_empty() && got.len() < list.len() / 4,
        "{}",
        got.len()
    );
    assert!(got.iter().all(|r| {
        let d = r.code.trim_start_matches("ZR ").split('.').next().unwrap();
        first.iter().any(|f| f == d)
    }));
    assert_eq!(top_level(&heads).len(), 8);
    // Polski LO, an extended class: dział I keeps its ZR requirements (printed under I's headings).
    let p = data("polski-lo-technikum-2024.json");
    let list = for_class(&p.requirements, None, true, false);
    let sections = sections_for_class(&p.sections, &list);
    let (got, _) = this_year(list, sections, &s(&["I"]));
    assert!(got.iter().any(|r| r.code.starts_with("ZR I.")));
    assert!(
        got.iter()
            .all(|r| r.code.trim_start_matches("ZR ").starts_with("I."))
    );
    // Geografia LO, extended: the zakres rozszerzony's own działy are działy to choose.
    let g = data("geografia-lo-technikum-2024.json");
    let list = for_class(&g.requirements, None, true, false);
    let sections = sections_for_class(&g.sections, &list);
    let tops: Vec<String> = top_level(&sections)
        .iter()
        .map(|t| t.code.clone())
        .collect();
    assert!(tops.iter().any(|t| t.starts_with("ZR ")), "{tops:?}");
    let zr: Vec<String> = tops
        .iter()
        .filter(|t| t.starts_with("ZR "))
        .cloned()
        .collect();
    let (got, _) = this_year(list, sections, &zr);
    assert!(!got.is_empty() && got.iter().all(|r| r.code.starts_with("ZR ")));
}
