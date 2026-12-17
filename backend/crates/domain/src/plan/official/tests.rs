use super::*;

fn r(code: &str, text: &str) -> OfficialRequirement {
    OfficialRequirement {
        code: code.into(),
        text: text.into(),
        optional: None,
    }
}

#[test]
fn test_qualification_prefix() {
    assert_eq!(qualification_prefix("pgf08").as_deref(), Some("PGF.08."));
    assert_eq!(qualification_prefix("han01").as_deref(), Some("HAN.01."));
    assert_eq!(qualification_prefix("x"), None);
    assert_eq!(qualification_prefix("08"), None);
    // Phase 24 B: a teacher's own qualification name has no prefix (the whole document).
    assert_eq!(qualification_prefix("Technik grafiki 04"), None);
    assert_eq!(qualification_prefix("PGF.04"), None);
}

#[test]
fn test_class_part_in_natural_order() {
    let all = vec![
        r("PGF.08.2.10", "j"),
        r("PGF.07.1.1", "a"),
        r("PGF.08.2.9", "i"),
        r("PGF.08.1.1", "h"),
    ];
    let codes = |l: Vec<OfficialRequirement>| l.into_iter().map(|x| x.code).collect::<Vec<_>>();
    assert_eq!(
        codes(for_class(&all, Some("pgf08"), false, false)),
        ["PGF.08.1.1", "PGF.08.2.9", "PGF.08.2.10"]
    );
    // No qualification, or one the document does not have: the whole document.
    assert_eq!(for_class(&all, None, false, false).len(), 4);
    assert_eq!(for_class(&all, Some("han01"), false, false).len(), 4);
    let roman = vec![r("I.10", "b"), r("I.2", "a"), r("II.1", "c")];
    assert_eq!(
        codes(for_class(&roman, None, false, false)),
        ["I.2", "I.10", "II.1"]
    );
}

#[test]
fn test_zakres_rozszerzony_only_for_an_extended_class() {
    // Phase 25: the general-education podstawa keeps both ranges in one document.
    let all = vec![
        r("ZR I.1.2", "d"),
        r("X.1", "x"),
        r("I.1.10", "b"),
        r("ZR I.1.1", "c"),
        r("IX.2", "i"),
        r("I.1.2", "a"),
    ];
    let codes = |l: Vec<OfficialRequirement>| l.into_iter().map(|x| x.code).collect::<Vec<_>>();
    assert_eq!(
        codes(for_class(&all, None, false, false)),
        ["I.1.2", "I.1.10", "IX.2", "X.1"]
    );
    assert_eq!(
        codes(for_class(&all, None, true, false)),
        ["I.1.2", "I.1.10", "IX.2", "X.1", "ZR I.1.1", "ZR I.1.2"]
    );
    assert_eq!(roman("XIV"), Some(14));
    assert_eq!(roman("ZR"), None);
    // The AI may write the extended code in other ways.
    let official = vec![r("ZR I.1.2", "rozpoznaje w utworach cechy prądów")];
    for given in ["ZR.I.1.2", "zr i.1.2", "ZRI.1.2."] {
        let (mut code, mut text) = (Some(given.to_string()), String::new());
        align(&mut code, &mut text, &official);
        assert_eq!(code.as_deref(), Some("ZR I.1.2"), "{given}");
    }
}

#[test]
fn test_align_uses_official_text_and_drops_unknown_codes() {
    let official = vec![
        r("PGF.08.3.6", "opracowuje plan kampanii reklamowej"),
        r("PGF.08.6.1", &"długi tekst ".repeat(40)),
    ];
    let (mut code, mut text) = (Some("pgf.08.3.6.".to_string()), "plan kampanii".to_string());
    align(&mut code, &mut text, &official);
    assert_eq!(
        (code.as_deref(), text.as_str()),
        (Some("PGF.08.3.6"), "opracowuje plan kampanii reklamowej")
    );

    let (mut code, mut text) = (Some("PGF.08.6.1".to_string()), String::new());
    align(&mut code, &mut text, &official);
    assert!(text.chars().count() <= 300 && text.ends_with('\u{2026}'));

    let (mut code, mut text) = (Some("A.27.3".to_string()), "stary kod".to_string());
    align(&mut code, &mut text, &official);
    assert_eq!((code, text.as_str()), (None, "stary kod"));

    // Phase 25 B2: an optional requirement's note copied with its code is not part of it.
    let (mut code, mut text) = (
        Some("PGF.08.3.6 (wymaganie fakultatywne)".to_string()),
        String::new(),
    );
    align(&mut code, &mut text, &official);
    assert_eq!(code.as_deref(), Some("PGF.08.3.6"));

    // Without a loaded podstawa nothing changes.
    let (mut code, mut text) = (Some("I.1".to_string()), "x".to_string());
    align(&mut code, &mut text, &[]);
    assert_eq!(code.as_deref(), Some("I.1"));
}

fn s(code: &str) -> Section {
    Section {
        code: code.into(),
        title: code.into(),
    }
}

/// Phase 25: the one heading of a code - the zakres rozszerzony's own działy first (geografia),
/// a heading's unnumbered requirement under that heading (polski `ZR III.2`, historia `XLIV`).
#[test]
fn test_heading_of_prefers_the_zakres_rozszerzony_s_own_dzialy() {
    let polski = [s("III"), s("III.2")];
    assert_eq!(heading_of("ZR III.2", &polski), "III.2");
    assert_eq!(heading_of("III.2.5", &polski), "III.2");
    assert_eq!(heading_of("ZR III.2.1", &polski), "III.2");
    let historia = [s("XLIV"), s("XX")];
    assert_eq!(heading_of("XLIV", &historia), "XLIV");
    assert_eq!(heading_of("ZR XX", &historia), "XX");
    assert_eq!(heading_of("ZR XLIV.1", &historia), "XLIV");
    let geografia = [s("I"), s("ZR I")];
    assert_eq!(heading_of("I.3", &geografia), "I");
    assert_eq!(heading_of("ZR I.3", &geografia), "ZR I");
}

/// Phase 25: a class sees the headings over its own list only, in the document's order.
#[test]
fn test_sections_for_class_keep_the_headings_over_the_list() {
    let sections = [s("I"), s("I.1"), s("I.2"), s("ZR I"), s("ZR I.1"), s("II")];
    let basic = [r("I.1.1", "a"), r("II.3", "b")];
    let codes = |v: Vec<Section>| v.into_iter().map(|x| x.code).collect::<Vec<_>>();
    assert_eq!(
        codes(sections_for_class(&sections, &basic)),
        ["I", "I.1", "II"]
    );
    let extended = [r("ZR I.1.1", "a")];
    assert_eq!(
        codes(sections_for_class(&sections, &extended)),
        ["ZR I", "ZR I.1"]
    );
    assert!(sections_for_class(&sections, &[]).is_empty());
}

/// Phase 25: a standalone zakres rozszerzony (biologia) replaces the basic list for an extended
/// class; an additive one (polski) joins it.
#[test]
fn test_a_standalone_zakres_rozszerzony_replaces_the_basic_list() {
    let all = vec![r("ZR II.1", "c"), r("I.1.1", "a"), r("ZR I.1.1", "b")];
    let codes = |v: Vec<OfficialRequirement>| v.into_iter().map(|x| x.code).collect::<Vec<_>>();
    assert_eq!(
        codes(for_class(&all, None, true, true)),
        ["ZR I.1.1", "ZR II.1"]
    );
    assert_eq!(codes(for_class(&all, None, false, true)), ["I.1.1"]);
    assert_eq!(
        codes(for_class(&all, None, true, false)),
        ["I.1.1", "ZR I.1.1", "ZR II.1"]
    );
}

#[test]
fn test_a_joint_section_sorts_right_after_its_last_dzial() {
    // Informatyka (Dz.U. 2024 poz. 1019): "I + II. Zakres rozszerzony" is printed between
    // działy II and III, numbered from 1.
    let mut codes = vec![
        "ZR III.1",
        "ZR I+II.2",
        "ZR II.4",
        "ZR I+II.1",
        "ZR I.10",
        "ZR II.10",
    ];
    codes.sort_by(|a, b| super::code_order(a, b));
    assert_eq!(
        codes,
        [
            "ZR I.10",
            "ZR II.4",
            "ZR II.10",
            "ZR I+II.1",
            "ZR I+II.2",
            "ZR III.1"
        ]
    );
    assert_eq!(
        super::code_order("I+X.1", "I+V.1"),
        std::cmp::Ordering::Greater
    );
}
