//! Phase 25 (2026-12-11): every core-curriculum file in `data/podstawa/` - one per subject as the
//! stages add them - holds together: it parses, its codes are unique, each requirement of a
//! document with headings sits under one, and a class's list comes in code order (historia's
//! Roman działy run to LIX).
//!
//! Stage 2b (2026-12-11): "under one" by the domain's own `heading_of` - a separately printed
//! zakres rozszerzony (geografia, biologia) has its own działy, `ZR XVII`.
use domain::plan::curriculum::CurriculumFile;
use domain::plan::official::{code_order, for_class, heading_of, sections_for_class};
use std::cmp::Ordering;
use std::collections::HashSet;

fn files() -> Vec<(String, CurriculumFile)> {
    let dir = format!("{}/../../../data/podstawa", env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    for e in std::fs::read_dir(&dir).expect("data/podstawa") {
        let path = e.expect("entry").path();
        if path.extension().is_some_and(|x| x == "json") {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let text = std::fs::read_to_string(&path).expect("read");
            let f: CurriculumFile =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
            out.push((name, f));
        }
    }
    assert!(
        out.len() >= 3,
        "{out:?}",
        out = out.iter().map(|(n, _)| n).collect::<Vec<_>>()
    );
    out
}

#[test]
fn test_every_podstawa_file_holds_together() {
    for (name, f) in files() {
        assert!(!f.requirements.is_empty(), "{name}");
        let mut seen = HashSet::new();
        for r in &f.requirements {
            assert!(seen.insert(r.code.as_str()), "{name}: {} twice", r.code);
            assert!(!r.text.trim().is_empty(), "{name}: {} empty", r.code);
            assert!(!r.text.contains("  "), "{name}: {} double space", r.code);
        }
        if f.sections.is_empty() {
            continue;
        }
        let heads: HashSet<&str> = f.sections.iter().map(|s| s.code.as_str()).collect();
        for r in &f.requirements {
            assert!(
                heads.contains(heading_of(&r.code, &f.sections)),
                "{name}: {} under no heading",
                r.code
            );
        }
        // Stage 3a (2026-12-11): and no heading without a requirement - a point printed as a
        // sentence of its own (muzyka I.1) was kept as a title alone, untaggable on a lesson.
        let used: Vec<String> = sections_for_class(&f.sections, &f.requirements)
            .into_iter()
            .map(|s| s.code)
            .collect();
        for s in &f.sections {
            assert!(
                used.contains(&s.code),
                "{name}: heading {} with no requirement",
                s.code
            );
        }
    }
}

#[test]
fn test_a_class_list_comes_in_code_order() {
    for (name, f) in files() {
        for extended in [false, true] {
            let list = for_class(&f.requirements, None, extended, f.extended_standalone);
            for w in list.windows(2) {
                assert_eq!(
                    code_order(&w[0].code, &w[1].code),
                    Ordering::Less,
                    "{name}: {} before {}",
                    w[0].code,
                    w[1].code
                );
            }
        }
    }
    assert_eq!(code_order("XLIX.1", "L.1"), Ordering::Less);
    assert_eq!(code_order("L.8", "LI.1"), Ordering::Less);
    assert_eq!(code_order("LVIII.3", "LIX.1"), Ordering::Less);
    assert_eq!(code_order("XLIV", "XLIV.1"), Ordering::Less);
    // Stage 3: a lettered part - the optional requirements' "F", a block's "D" - after every
    // number, as the frontend's codeOrder sorts it.
    assert_eq!(code_order("I.5", "I.F.1"), Ordering::Less);
    assert_eq!(code_order("I.F.2", "II.1"), Ordering::Less);
    assert_eq!(code_order("VII.5", "D"), Ordering::Less);
    assert_eq!(code_order("D", "D.1"), Ordering::Less);
}

/// Stage 2c (2026-12-11): only typesetting folds - exponents, indices and spaces - never words.
#[test]
fn test_same_reading_folds_typesetting_only() {
    use domain::plan::curriculum::same_reading;
    assert!(same_reading("CaCO3, H2O", "CaCO₃, H₂O"));
    assert!(same_reading("a3 + b3, NAD+", "a³ + b³, NAD⁺"));
    assert!(same_reading("stosuje Ka, Kb", "stosuje K_a, K_b"));
    assert!(same_reading("jądra uranu 235 U", "jądra uranu ²³⁵U"));
    assert!(same_reading(
        "prezentuje informacje o właściwościach",
        "prezentuje informacje: o właściwościach"
    ));
    assert!(!same_reading("CaCO3", "CaSO4"));
    assert!(!same_reading(
        "opracowuje plan kampanii reklamowej",
        "opracowuje plan kampanii"
    ));
}

/// Phase 25 B2 (2026-12-12): an optional requirement carries one of the act's words, and sits
/// where the act makes it optional - under an optional heading (`X.F`, titled "Wymagania
/// fakultatywne …" or "Wymagania do wyboru" to match its word), or in fizyka's liceum text
/// (footnoted "Wymaganie fakultatywne"); every requirement under such a heading is marked.
#[test]
fn test_optional_requirements_are_where_the_act_puts_them() {
    use domain::plan::curriculum::OPTIONAL_WORDS;
    let mut marked = 0;
    for (name, f) in files() {
        for r in &f.requirements {
            let head = heading_of(&r.code, &f.sections);
            let title = f
                .sections
                .iter()
                .find(|s| s.code == head)
                .map(|s| s.title.as_str())
                .unwrap_or("");
            let under_f = head.ends_with(".F");
            match r.optional.as_deref() {
                Some(word) => {
                    marked += 1;
                    assert!(OPTIONAL_WORDS.contains(&word), "{name}: {} {word}", r.code);
                    if under_f {
                        let expected = if title.starts_with("Wymagania do wyboru") {
                            "do wyboru"
                        } else {
                            "fakultatywne"
                        };
                        assert_eq!(word, expected, "{name}: {} under {title}", r.code);
                    } else {
                        assert_eq!(name, "fizyka-lo-technikum-2024.json", "{}", r.code);
                    }
                }
                None => assert!(!under_f, "{name}: {} under {head} not marked", r.code),
            }
        }
    }
    // 2026-12-12: fizyka 24 (13 ZP, 11 ZR) and 265 under the 2025-2026 texts' optional headings.
    assert_eq!(marked, 289);
}
