//! Phase 25 (2026-12-11): the general-education lists stay within the prompt size the kit's 8k
//! Mac context was checked with. Measured with Bielik's tokenizer (llama.cpp /tokenize) on the
//! lesson "Inwokacja" of a polski LO class with zakres rozszerzony: the studio prompt was 6,000
//! tokens with the whole list of 110 and is 2,700 narrowed; technik reklamy's (PGF.08, 46
//! requirements, shown whole) is about 2,740. Characters stand in for tokens here - the two
//! lists' Polish runs at 2.2-2.3 characters a token.
use domain::plan::curriculum::{CurriculumFile, OfficialRequirement};
use domain::studio::DesignTask;

fn data(file: &str) -> CurriculumFile {
    let path = format!(
        "{}/../../../data/podstawa/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&path).expect("data file")).expect(file)
}

/// The lesson prompt of a class with this list (and headings and dział).
fn prompt(
    subject: &str,
    list: Vec<OfficialRequirement>,
    f: &CurriculumFile,
    focus: &[&str],
) -> String {
    let mut t: DesignTask = super::tests::task_with(None, &[], false);
    t.context.subject = subject.into();
    t.context.podstawa = list;
    t.context.podstawa_sections = f.sections.clone();
    t.context.podstawa_focus = focus.iter().map(|c| c.to_string()).collect();
    t.input.topic = "Inwokacja - Litwa jako utracona ojczyzna".into();
    super::design::user(&t)
}

#[test]
fn test_a_polski_lesson_prompt_is_no_longer_than_technik_reklamy_s() {
    let tr = data("technik-reklamy-333907.json");
    let pgf08 = domain::plan::official::for_class(&tr.requirements, Some("pgf08"), false, false);
    let baseline = prompt("marketing_reklama", pgf08, &tr, &[]).chars().count();
    let pl = data("polski-lo-technikum-2024.json");
    let dzial = [
        "I.1.4", "I.1.10", "I.1.1", "ZR I.1.3", "I.1.14", "I.1.3", "I.1.9", "I.1.6",
    ];
    for (extended, focus) in [(true, &dzial[..]), (false, &dzial[..]), (true, &[][..])] {
        let list = domain::plan::official::for_class(&pl.requirements, None, extended, false);
        let n = prompt("polski", list, &pl, focus).chars().count();
        assert!(
            n <= baseline,
            "extended {extended}, focus {}: {n} > {baseline}",
            focus.len()
        );
    }
}

/// Phase 25 (Bielik 11B, 2026-12-11): the prompt asks for 1-3 requirements and names the plan's
/// own codes for the lesson, only those of the class's list.
#[test]
fn test_the_prompt_names_the_lessons_plan_codes_and_asks_for_one_to_three() {
    let pl = data("polski-lo-technikum-2024.json");
    let mut t: DesignTask = super::tests::task_with(None, &[], false);
    t.context.podstawa = domain::plan::official::for_class(&pl.requirements, None, true, false);
    t.context.podstawa_sections = pl.sections.clone();
    t.context.podstawa_lesson = vec!["I.1.4".into(), "I.1.10".into(), "X.9.9".into()];
    let p = super::design::user(&t);
    assert!(p.contains("W polu requirements podaj 1-3 wymagania"));
    assert!(
        p.contains("W rozkładzie ta lekcja realizuje: I.1.4, I.1.10 - podaj"),
        "{p}"
    );
    t.context.podstawa_lesson.clear();
    assert!(!super::design::user(&t).contains("W rozkładzie ta lekcja"));
}

/// Phase 25 (2026-12-11): historia's 406 requirements under 59 działy - a lesson prompt, with and
/// without its dział, stays within technik reklamy's too.
#[test]
fn test_a_historia_lesson_prompt_is_no_longer_than_technik_reklamy_s() {
    let tr = data("technik-reklamy-333907.json");
    let pgf08 = domain::plan::official::for_class(&tr.requirements, Some("pgf08"), false, false);
    let baseline = prompt("marketing_reklama", pgf08, &tr, &[]).chars().count();
    let hi = data("historia-lo-technikum-2024.json");
    let dzial = ["XXV.1", "XXV.2", "XXV.3", "XXV.4", "ZR XXV.1", "ZR XXV.2"];
    for (extended, focus) in [(true, &dzial[..]), (false, &dzial[..4]), (true, &[][..])] {
        let list = domain::plan::official::for_class(&hi.requirements, None, extended, false);
        let n = prompt("historia", list, &hi, focus).chars().count();
        assert!(
            n <= baseline,
            "extended {extended}, focus {}: {n} > {baseline}",
            focus.len()
        );
    }
}

/// And the year plan, which lists all 59 działy by title, stays within technik reklamy's plan.
#[test]
fn test_a_historia_year_plan_prompt_is_no_longer_than_technik_reklamy_s() {
    let tr = data("technik-reklamy-333907.json");
    let mut c = crate::outline::tests::ctx(60);
    c.podstawa = domain::plan::official::for_class(&tr.requirements, Some("pgf08"), false, false);
    let baseline = crate::prompts::outline_user(&c, "Plan na rok")
        .chars()
        .count();
    let hi = data("historia-lo-technikum-2024.json");
    c.subject = "historia".into();
    c.qualification = None;
    c.grade = 1;
    c.podstawa_sections = hi.sections.clone();
    for extended in [true, false] {
        c.extended = extended;
        c.podstawa = domain::plan::official::for_class(&hi.requirements, None, extended, false);
        let p = crate::prompts::outline_user(&c, "Plan na rok");
        assert!(p.contains("LIX. Narodziny III Rzeczypospolitej"));
        assert!(p.contains("podział między klasy ustala nauczyciel"));
        let n = p.chars().count();
        assert!(n <= baseline, "extended {extended}: {n} > {baseline}");
    }
}
