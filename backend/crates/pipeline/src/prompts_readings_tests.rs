//! Phase 25 B3 (2026-12-12): the reading lists in the prompts, on the real data.

use super::*;
use domain::plan::curriculum::CurriculumFile;
use domain::plan::readings::for_class;

fn data(file: &str) -> CurriculumFile {
    let path = format!(
        "{}/../../../data/podstawa/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&path).expect("data file")).expect(file)
}

fn polski(extended: bool) -> Vec<ReadingGroup> {
    for_class(
        &data("polski-lo-technikum-2024.json").readings,
        extended,
        false,
    )
}

fn lines_with<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    text.lines().filter(|l| l.contains(needle)).collect()
}

#[test]
fn test_the_year_plan_sees_every_obligatory_text_and_the_others_nearest_the_dzial() {
    let basic = polski(false);
    let rule = plan_rule(
        &basic,
        "Romantyzm - bohater romantyczny, ballady i dramat romantyczny",
    );
    // Every obligatory item of zakres podstawowy, under a heading that says so.
    let obligatory: usize = basic
        .iter()
        .filter(|g| g.obligatory)
        .map(|g| g.items.len())
        .sum();
    assert_eq!(obligatory, 35);
    assert_eq!(lines_with(&rule, " - lektury obowiązkowe:").len(), 3);
    // A catalogue reading keeps the catalogue's code (and its cover); the others their own.
    assert!(rule.contains("\ndziady_iii = Adam Mickiewicz, Dziady cz. III;\n"));
    assert!(rule.contains("\nL1.1 = Jan Parandowski, Mitologia, część I: Grecja;\n"));
    assert!(!rule.contains("L1.5 ="));
    // A class in zakres podstawowy sees nothing of the zakres rozszerzony.
    assert!(!rule.contains("kordian") && !rule.contains("zakres rozszerzony"));
    // The others: at most a dozen, each sharing a word with the dział, under "wybrane N z M".
    let shown_others = rule.lines().filter(|l| l.contains(" = ")).count() - obligatory;
    assert!(
        shown_others > 0 && shown_others <= PLAN.others,
        "{shown_others}"
    );
    // "romantyzmu" meets the dział's "Romantyzm"; Krasiński's "Nie-Boska komedia" shares no word.
    assert!(
        rule.contains("L5.27 = wybrane utwory epickie okresu romantyzmu:"),
        "{rule}"
    );
    assert!(!rule.contains("Nie-Boska komedia"));
    assert!(rule.contains(" - wybrane "));
    // The act's rule for the supplementary readings goes with its list.
    assert!(rule.contains(
        "Lektury uzupełniające: W każdej klasie obowiązkowo jest poznawana co najmniej jedna pozycja książkowa"
    ));
    // Bielik on the Mac has 8k tokens for the whole lessons prompt.
    assert!(rule.chars().count() < 4_500, "{}", rule.chars().count());
}

#[test]
fn test_an_extended_class_sees_the_zakres_rozszerzony_additions() {
    let rule = plan_rule(&polski(true), "Romantyzm");
    assert!(rule.contains("\nkordian = Juliusz Słowacki, Kordian;\n"));
    assert!(rule.contains(
        "Lektura obowiązkowa - 1. Utwory literackie poznawane w całości (zakres rozszerzony) - lektury \
obowiązkowe: Utwory określone dla zakresu podstawowego, a ponadto:"
    ));
    assert!(rule.chars().count() < 6_000, "{}", rule.chars().count());
}

#[test]
fn test_the_proposal_names_the_plans_reading_and_the_nearest_texts() {
    let basic = polski(false);
    // The plan's reading is shown and named, whatever the words of the lesson.
    let rule = proposal_rule(&basic, "Zbrodnia i kara - wina i kara", Some("lalka"));
    assert!(rule.contains("\nlalka = Bolesław Prus, Lalka;\n"));
    assert!(rule.contains(
        "W rozkładzie ta lekcja dotyczy lektury lalka (Bolesław Prus, Lalka;) - podaj ją."
    ));
    assert!(rule.contains("Fiodor Dostojewski, Zbrodnia i kara;"));
    let items = rule.lines().filter(|l| l.contains(" = ")).count();
    assert!(
        items <= LESSON.obligatory.unwrap() + LESSON.others,
        "{items}"
    );
    // One lesson's prompt holds the requirements and the teacher's sources too.
    assert!(rule.chars().count() < 2_000, "{}", rule.chars().count());
    // A code of the list as well as a catalogue code names the plan's reading.
    assert!(proposal_rule(&basic, "", Some("L1.6")).contains("dotyczy lektury lalka"));
    assert!(!proposal_rule(&basic, "", None).contains("W rozkładzie"));
}

#[test]
fn test_a_list_without_obligatory_texts_shows_the_nearest_examples() {
    // Szkoła podstawowa 2026: "Przykładowe teksty do omówienia w klasach IV–VIII" only.
    let sp = data("polski-iv-vi-sp-2026.json").readings;
    let rule = plan_rule(&sp, "Przygody i podróże - powieść przygodowa, Mały Książę");
    assert!(!rule.contains("lektury obowiązkowe"));
    assert!(rule.contains("Antoine de Saint-Exupéry, Mały Książę;"));
    assert!(rule.lines().filter(|l| l.contains(" = ")).count() <= PLAN.others);
}

#[test]
fn test_a_lesson_may_keep_a_lists_code_or_its_catalogue_code() {
    let basic = polski(false);
    let all = codes(&basic);
    assert!(all.contains(&"L1.6") && all.contains(&"lalka") && all.contains(&"L9.36"));
    assert!(!all.contains(&"ZR L1.3") && !all.contains(&"kordian"));
}

#[test]
fn test_a_proposals_codes_become_the_acts_texts_with_their_mark() {
    use domain::studio::proposal::ProposalReading;
    // The model writes codes; a stored proposal keeps them whole - both read.
    let named: Vec<ProposalReading> = serde_json::from_str(
        r#"["L1.6", "nie_ma", {"code": "L5.22", "text": "x", "obligatory": true}, "lalka", "L1.1"]"#,
    )
    .expect("codes or whole");
    let got = resolve(&named, &polski(false));
    // The list's code of a catalogue reading becomes the catalogue's (its cover); an unknown code
    // goes; a reading named twice counts once; the act's text and mark replace what was sent.
    assert_eq!(
        got,
        vec![
            ProposalReading {
                code: "lalka".into(),
                text: "Bolesław Prus, Lalka;".into(),
                obligatory: true,
            },
            ProposalReading {
                code: "L5.22".into(),
                text: "Zygmunt Krasiński, Nie-Boska komedia;".into(),
                obligatory: false,
            },
        ]
    );
    // A class without lists keeps none.
    assert!(resolve(&named, &[]).is_empty());
}

/// Every reading list in `data/podstawa/` holds together, and an item links to a catalogue
/// reading (its cover, its label in the rozkład) exactly when it is that work alone: its text
/// opens with the catalogue's "author, title" and goes on with ";", "." or " (" - "Adam
/// Mickiewicz, Pan Tadeusz (wybrane fragmenty);" links, "Adam Mickiewicz, Reduta Ordona,
/// Świtezianka, Pan Tadeusz (księgi: …)" (three works) and "Dziady cz. IV" do not.
#[test]
fn test_every_reading_list_holds_together_and_links_its_catalogue_readings() {
    let dir = format!("{}/../../../data/podstawa", env!("CARGO_MANIFEST_DIR"));
    let (mut docs, mut items, mut linked) = (0, 0, 0);
    for e in std::fs::read_dir(&dir).expect("data/podstawa") {
        let path = e.expect("entry").path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let f = data(&name);
        if f.readings.is_empty() {
            continue;
        }
        docs += 1;
        domain::plan::readings::check(&f.readings).unwrap_or_else(|e| panic!("{name}: {e}"));
        for g in &f.readings {
            for i in &g.items {
                items += 1;
                let opens = catalog::readings::READINGS
                    .iter()
                    .find(|r| {
                        i.text
                            .strip_prefix(&format!("{}, {}", r.author, r.title))
                            .is_some_and(|rest| {
                                [";", ".", " ("].iter().any(|s| rest.starts_with(s))
                            })
                    })
                    .map(|r| r.code);
                assert_eq!(i.catalog.as_deref(), opens, "{name} {}: {}", i.code, i.text);
                linked += usize::from(opens.is_some());
            }
        }
    }
    // Phase 25 B3 (2026-12-12): polski and kaszubski of every stage, etyka, filozofia, łacina, and
    // the old text's edukacja wczesnoszkolna.
    assert_eq!((docs, items, linked), (17, 693, 8));
}
