//! Tests of `prompts_podstawa` (moved here 2026-12-11, Phase 25, when the narrowed view came).

use super::*;

#[test]
fn test_block_lists_codes_and_shortens_long_texts() {
    let list = vec![
        OfficialRequirement {
            code: "PGF.08.3.6".into(),
            text: "opracowuje plan kampanii reklamowej".into(),
            optional: None,
        },
        OfficialRequirement {
            code: "PGF.08.6.1".into(),
            text: "posługuje się zasobem ".repeat(20),
            optional: None,
        },
    ];
    let b = block(&list);
    assert!(b.contains("PGF.08.3.6: opracowuje plan kampanii reklamowej\n"));
    let long = b.lines().find(|l| l.starts_with("PGF.08.6.1")).unwrap();
    assert!(long.ends_with('\u{2026}') && long.chars().count() < 140);
    assert_eq!(block(&[]), "");
    assert!(codes_rule(&list).contains("wyłącznie z podanej listy"));
    assert!(codes_rule(&[]).contains("null"));
    assert_eq!(outline_rule(&[]), "");
}

// Phase 25 (2026-12-11): the narrowed view of a long list.

use domain::plan::curriculum::CurriculumFile;

fn data(file: &str) -> CurriculumFile {
    let path = format!(
        "{}/../../../data/podstawa/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&path).expect("data file")).expect(file)
}

/// Język polski LO, the class's part (`ZR` codes only when extended).
fn polski(extended: bool) -> (Vec<OfficialRequirement>, Vec<Section>) {
    let f = data("polski-lo-technikum-2024.json");
    let list = domain::plan::official::for_class(&f.requirements, None, extended, false);
    (list, f.sections)
}

fn codes(view: &View) -> Vec<String> {
    view.block()
        .lines()
        .filter(|l| !l.starts_with("- "))
        .filter_map(|l| l.split_once(": ").map(|(c, _)| c.to_string()))
        .filter(|c| !c.contains(". "))
        .collect()
}

/// PGF.08 - the list the Mac's 8k context was checked with - is shown whole, exactly as before.
#[test]
fn test_a_list_that_fits_is_shown_whole_as_before() {
    let f = data("technik-reklamy-333907.json");
    let list = domain::plan::official::for_class(&f.requirements, Some("pgf08"), false, false);
    assert_eq!(list.len(), 46);
    let view = View::new(&list, &[], Focus::default());
    assert_eq!(view.block(), block(&list));
    assert!(view.block().chars().count() <= BLOCK_CHARS);
    assert_eq!(view.codes_rule(), codes_rule(&list));
    assert_eq!(view.outline_rule(), outline_rule(&list));
    assert_eq!(View::new(&[], &[], Focus::default()).block(), "");
}

/// Polski with zakres rozszerzony (110): the official headings with their code ranges - every
/// code under exactly one - then the lesson's dział and the rest of its subsections, in code
/// order, within the budget.
#[test]
fn test_a_long_list_shows_the_headings_and_the_lessons_dzial() {
    let (list, sections) = polski(true);
    assert_eq!((list.len(), sections.len()), (110, 12));
    let dzial: Vec<String> = ["I.1.10", "I.1.4", "ZR I.1.8"]
        .iter()
        .map(|c| c.to_string())
        .collect();
    let focus = Focus {
        codes: &dzial,
        text: "Inwokacja - Litwa jako utracona ojczyzna",
        outline: false,
    };
    let view = View::new(&list, &sections, focus);
    let b = view.block();
    assert!(b.chars().count() <= BLOCK_CHARS, "{}", b.chars().count());
    assert!(b.contains("I.1. Czytanie utworów literackich: I.1.1-I.1.15, ZR I.1.1-ZR I.1.13\n"));
    assert!(
        b.contains("I. Kształcenie literackie i kulturowe\n"),
        "a section with subsections: no codes"
    );
    assert!(
        b.contains("III. Tworzenie wypowiedzi\n"),
        "ZR III.2 belongs to III.2 only"
    );
    assert!(b.contains("III.2. Mówienie i pisanie: III.2.1-III.2.10, ZR III.2\n"));
    assert!(b.contains("IV. Samokształcenie: IV.1-IV.11, ZR IV.1-ZR IV.2\n"));
    let shown = codes(&view);
    for c in &dzial {
        assert!(shown.contains(c), "{c} in {shown:?}");
    }
    assert!(
        shown.contains(&"I.1.15".to_string()),
        "the dział's subsection follows"
    );
    assert!(
        shown
            .iter()
            .all(|c| c.trim_start_matches("ZR ").starts_with("I.1.")),
        "{shown:?}"
    );
    let mut sorted = list
        .iter()
        .map(|r| r.code.clone())
        .filter(|c| shown.contains(c))
        .collect::<Vec<_>>();
    sorted.dedup();
    assert_eq!(shown, sorted, "code order");
    assert!(view.codes_rule().contains("(np. I.1.1)"));
}

/// A lesson outside a plan: the requirements sharing the topic's rarer words; with no such words
/// only the headings, and the rule asks for no code.
#[test]
fn test_without_a_dzial_the_topics_words_choose() {
    let (list, sections) = polski(false);
    let focus = Focus {
        codes: &[],
        text: "Rozprawka: tezy i argumenty, perswazja w wypowiedzi pisemnej",
        outline: false,
    };
    let view = View::new(&list, &sections, focus);
    let shown = codes(&view);
    assert!(shown.contains(&"III.1.1".to_string()), "{shown:?}");
    assert!(shown.contains(&"III.1.2".to_string()), "{shown:?}");
    assert!(view.block().chars().count() <= BLOCK_CHARS);
    let none = View::new(&list, &sections, Focus::default());
    assert!(codes(&none).is_empty());
    assert!(
        none.block()
            .contains("II.4. Ortografia i interpunkcja: II.4.1-II.4.3\n")
    );
    assert!(none.codes_rule().contains("null"));
    assert!(
        none.outline_rule()
            .contains("wszystkie działy podanej podstawy")
    );
}

/// "ojczyzna", "ojczyzny" and "ojczyźnie" meet in one stem; words under four letters are left out.
#[test]
fn test_stems_meet_across_polish_endings() {
    assert_eq!(
        stems("Ojczyzna, ojczyzny; ojczyźnie i a w"),
        vec!["ojczy".to_string()]
    );
}

// Phase 25 (2026-12-11): historia's 59 działy - their headings with codes alone (4,799
// characters) are more than the whole block.

fn historia(extended: bool) -> (Vec<OfficialRequirement>, Vec<Section>) {
    let f = data("historia-lo-technikum-2024.json");
    let list = domain::plan::official::for_class(&f.requirements, None, extended, false);
    (list, f.sections)
}

/// The year plan sees every dział's title and takes its part of them - the teacher splits the
/// działy between the years.
#[test]
fn test_a_long_podstawa_s_year_plan_sees_every_dzial_s_title() {
    let (list, sections) = historia(true);
    assert_eq!(sections.len(), 59);
    let focus = Focus {
        codes: &[],
        text: "Klasa pierwsza: od starożytności do średniowiecza",
        outline: true,
    };
    let view = View::new(&list, &sections, focus);
    let b = view.block();
    assert!(b.chars().count() <= BLOCK_CHARS, "{}", b.chars().count());
    assert!(
        b.contains("59 działów (kod wymagania: dział i numer, np. I.1)"),
        "{b}"
    );
    assert!(b.contains("I. Historia jako nauka; II. Pradzieje"), "{b}");
    assert!(b.contains("; LIX. Narodziny III Rzeczypospolitej"), "{b}");
    assert!(
        view.outline_rule()
            .contains("Podstawa ma 59 działów, a ich podział między klasy ustala nauczyciel"),
        "{}",
        view.outline_rule()
    );
    assert!(!view.outline_rule().contains("wszystkie działy"));
}

/// A lesson sees the działy nearest it with their codes, and those requirements first.
#[test]
fn test_a_long_podstawa_s_lesson_sees_the_dzialy_nearest_it() {
    let (list, sections) = historia(true);
    let dzial = ["XXV.1".to_string(), "XXV.3".to_string()];
    let focus = Focus {
        codes: &dzial,
        text: "Rewolucja francuska - przyczyny i skutki",
        outline: false,
    };
    let view = View::new(&list, &sections, focus);
    let b = view.block();
    assert!(b.chars().count() <= BLOCK_CHARS, "{}", b.chars().count());
    assert!(
        b.contains("59 działów; działy najbliższe temu zadaniu"),
        "{b}"
    );
    assert!(
        b.contains("XXV. Rewolucje XVIII w.: XXV.1-XXV.4, ZR XXV.1-ZR XXV.2\n"),
        "{b}"
    );
    assert!(!b.contains("I. Historia jako nauka"), "{b}");
    let heads = b
        .lines()
        .take_while(|l| !l.starts_with("- Wymagania"))
        .count()
        - 1;
    assert!(heads <= 6, "{heads} działy: {b}");
    let shown = codes(&view);
    for c in ["XXV.1", "XXV.2", "XXV.3", "XXV.4", "ZR XXV.1"] {
        assert!(shown.contains(&c.to_string()), "{c}: {shown:?}");
    }
    assert!(view.codes_rule().contains("(np. "));
    // Without the year plan's flag a long podstawa never lists all 59 titles.
    let plain = View::new(&list, &sections, Focus::default());
    assert!(plain.block().chars().count() <= BLOCK_CHARS);
    assert!(!plain.block().contains("LIX. Narodziny"));
}

/// Polski's twelve headings still come whole with their codes, for the plan too.
#[test]
fn test_a_short_headings_part_is_unchanged_for_the_year_plan() {
    let (list, sections) = polski(true);
    let words = "Romantyzm";
    let plan = Focus {
        codes: &[],
        text: words,
        outline: true,
    };
    let lesson = Focus {
        codes: &[],
        text: words,
        outline: false,
    };
    let a = View::new(&list, &sections, plan);
    assert_eq!(a.block(), View::new(&list, &sections, lesson).block());
    assert!(
        a.outline_rule()
            .contains("wszystkie działy podanej podstawy")
    );
}

/// Stage 2b (2026-12-11): every data file, in both scopes, fits the block - for the year plan and
/// for a lesson of its middle dział - and the lesson's own codes are among those shown. The class
/// part and its headings come exactly as the API builds them (`for_class` + `sections_for_class`).
#[test]
fn test_every_podstawa_file_fits_the_block_in_both_scopes() {
    let dir = format!("{}/../../../data/podstawa", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("data dir")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".json"))
        .collect();
    names.sort();
    for name in &names {
        let f = data(name);
        for extended in [false, true] {
            let list = domain::plan::official::for_class(
                &f.requirements,
                None,
                extended,
                f.extended_standalone,
            );
            let sections = domain::plan::official::sections_for_class(&f.sections, &list);
            let year = Focus {
                codes: &[],
                text: "Plan roczny klasy pierwszej",
                outline: true,
            };
            let view = View::new(&list, &sections, year);
            let n = view.block().chars().count();
            assert!(
                n <= BLOCK_CHARS,
                "{name} extended={extended}: year plan {n}"
            );
            let mid = &list[list.len() / 2];
            let own = [mid.code.clone()];
            let lesson = Focus {
                codes: &own,
                text: &mid.text,
                outline: false,
            };
            let view = View::new(&list, &sections, lesson);
            let b = view.block();
            let n = b.chars().count();
            assert!(n <= BLOCK_CHARS, "{name} extended={extended}: lesson {n}");
            assert!(
                codes(&view).contains(&mid.code),
                "{name}: {} not shown\n{b}",
                mid.code
            );
            if std::env::var("SHOW_BLOCKS").is_ok_and(|v| name.starts_with(&v)) {
                println!("== {name} extended={extended} ({n} chars)\n{b}\n");
            }
        }
    }
}

/// Phase 25 B2 (2026-12-12): an optional requirement says so after its text (its code stays
/// the list's), and the outline rule leaves such requirements to the teacher - once, whole list
/// or narrowed; a list without them keeps the plain rule.
#[test]
fn test_optional_requirements_are_marked_and_left_to_the_teacher() {
    let fizyka = data("fizyka-lo-technikum-2024.json");
    let list = domain::plan::official::for_class(&fizyka.requirements, None, false, false);
    let i15 = list.iter().find(|r| r.code == "I.15").expect("I.15");
    assert_eq!(i15.optional.as_deref(), Some("fakultatywne"));
    let b = block(&list);
    let line = b.lines().find(|l| l.starts_with("I.15: ")).unwrap();
    assert!(line.ends_with("(wymaganie fakultatywne)"), "{line}");
    assert!(
        b.lines()
            .any(|l| l.starts_with("I.1: ") && !l.contains("wymaganie fakultatywne"))
    );
    let rule = outline_rule(&list);
    assert!(rule.contains("wszystkie wymagania"));
    assert_eq!(
        rule.matches("fakultatywne lub do wyboru wybiera nauczyciel")
            .count(),
        1
    );

    // Biologia SP (2026): long enough to be narrowed, with "Wymagania do wyboru" lists.
    let biologia = data("biologia-sp-2026.json");
    let view = View::new(&biologia.requirements, &biologia.sections, Focus::default());
    assert!(view.narrowed);
    assert_eq!(
        view.outline_rule()
            .matches("fakultatywne lub do wyboru wybiera nauczyciel")
            .count(),
        1,
        "{}",
        view.outline_rule()
    );

    let (polski, _) = polski(false);
    assert!(!outline_rule(&polski).contains("do wyboru"));
}

/// Phase 25 B4 (2026-12-12): with "Działy w tym roku" chosen, the list is this year's działy -
/// the plan covers all of them, it does not pick "its part" again.
#[test]
fn test_the_dzialy_chosen_for_the_year_are_all_covered() {
    let (list, sections) = historia(true);
    let first: Vec<String> = sections.iter().take(30).map(|s| s.code.clone()).collect();
    let (list, sections) = domain::plan::dzialy::this_year(list, sections, &first);
    assert_eq!(sections.len(), 30);
    let focus = Focus {
        codes: &[],
        text: "Klasa pierwsza",
        outline: true,
    };
    let chosen = View::new(&list, &sections, focus).this_year(true);
    let rule = chosen.outline_rule();
    assert!(!rule.contains("podział między klasy"), "{rule}");
    assert!(
        rule.contains("Te 30 działów podstawy nauczyciel wybrał na ten rok szkolny")
            || rule.contains("wszystkie działy podanej podstawy"),
        "{rule}"
    );
    // Without the choice the same list is still split by the model.
    let focus = Focus {
        codes: &[],
        text: "Klasa pierwsza",
        outline: true,
    };
    let plain = View::new(&list, &sections, focus).outline_rule();
    assert_eq!(
        plain.contains("podział między klasy"),
        rule.contains("wybrał na ten rok szkolny")
    );
}
