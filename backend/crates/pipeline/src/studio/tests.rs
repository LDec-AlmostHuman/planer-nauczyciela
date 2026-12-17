use super::*;
use domain::studio::*;
use llm::Provider;

pub(super) fn input(duration: u16, scope: Vec<String>) -> DesignInput {
    DesignInput {
        class_id: None,
        lesson_id: None,
        subject: Some("marketing_reklama".into()),
        school_type: Some("technikum".into()),
        grade: Some(3),
        profile: None,
        topic: "Zasięg reklamy".into(),
        duration,
        start_mode: "options".into(),
        knowledge_level: "new".into(),
        sources_mode: "suggest".into(),
        source_ids: vec![],
        settings: DesignSettings {
            pack_scope: scope,
            ..Default::default()
        },
        notes: String::new(),
        student_input: None,
        clarifications: Vec::new(),
    }
}

pub(super) fn ctx() -> StudioContext {
    StudioContext {
        subject: "marketing_reklama".into(),
        subject_name: None,
        school_type: "technikum".into(),
        grade: 3,
        qualification: Some("pgf08".into()),
        graduating: false,
        profile: ClassProfile::default(),
        podstawa: vec![],
        podstawa_sections: vec![],
        podstawa_readings: vec![],
        podstawa_focus: vec![],
        podstawa_lesson: vec![],
        lesson_reading: None,
        class_note: None,
    }
}

#[tokio::test]
async fn test_variants_fit_duration_and_scope() {
    let task = DesignTask {
        context: ctx(),
        input: input(45, vec!["worksheet".into(), "quiz".into()]),
        sources: vec![],
        variants: 3,
        tweak: None,
    };
    let r = run_design(&Provider::Mock, &task).await.unwrap();
    assert_eq!(r.proposals.len(), 3);
    for p in &r.proposals {
        assert_eq!(p.phases.iter().map(|x| x.minutes).sum::<u16>(), 45);
        assert_eq!(p.pack_scope, vec!["worksheet", "quiz"]);
    }
}

#[tokio::test]
async fn test_tweak_returns_one_proposal_and_all_materials_validate() {
    let first = run_design(
        &Provider::Mock,
        &DesignTask {
            context: ctx(),
            input: input(90, vec![]),
            sources: vec![],
            variants: 1,
            tweak: None,
        },
    )
    .await
    .unwrap();
    let proposal = first.proposals[0].clone();
    // Phase 21: the default pack from the registry (six kinds, the answer key built, not made).
    assert_eq!(proposal.pack_scope, MATERIAL_KINDS);
    let tweak = Tweak {
        kind: "simpler".into(),
        note: String::new(),
        proposal: proposal.clone(),
    };
    let r = run_design(
        &Provider::Mock,
        &DesignTask {
            context: ctx(),
            input: input(90, vec![]),
            sources: vec![],
            variants: 3,
            tweak: Some(tweak),
        },
    )
    .await
    .unwrap();
    assert_eq!(r.proposals.len(), 1);
    // Phase 21: every kind the assistant makes (the registry's generation order), the new ones
    // and the animation included.
    for kind in domain::studio::items::GENERATION_ORDER {
        let t = MaterialTask {
            context: ctx(),
            input: input(90, vec![]),
            proposal: proposal.clone(),
            sources: vec![],
            kind: kind.into(),
            related: vec![],
            revision: None,
        };
        let m = run_material(&Provider::Mock, &t).await.unwrap();
        assert!(validate_material(kind, &m.content).is_ok(), "{kind}");
        // The spreadsheet has no items of its own - nothing to change one by one.
        let Some((path, _)) = items::items(kind, &m.content).first().cloned() else {
            assert_eq!(kind, "spreadsheet");
            continue;
        };
        let it = ItemTask {
            context: ctx(),
            input: input(90, vec![]),
            proposal: proposal.clone(),
            sources: vec![],
            kind: kind.into(),
            material: m.content.clone(),
            path: path.clone(),
            instruction: "Zmień liczbę odbiorców z 1000 na 1500".into(),
            split: false,
        };
        let r = run_item(&Provider::Mock, &it).await.unwrap();
        assert!(
            validate_item(kind, &m.content, &path, &r.item).is_ok(),
            "{kind}"
        );
        let bad = ItemTask {
            path: "/nothing/9".into(),
            ..it
        };
        assert!(run_item(&Provider::Mock, &bad).await.is_err());
    }
    let review = ReviewTask {
        context: ctx(),
        input: input(90, vec![]),
        proposal,
        materials: vec![],
    };
    assert_eq!(
        run_review(&Provider::Mock, &review).await.unwrap().issues[0].severity,
        "suggestion"
    );
}

// Phase 20 (the pilot teacher's test, 2026-11-18).

/// Phase 24 A: `method` from the one list (the former lesson forms are methods).
pub(super) fn task_with(method: Option<&str>, equipment: &[&str], homework: bool) -> DesignTask {
    let mut c = ctx();
    c.profile.equipment = equipment.iter().map(|e| e.to_string()).collect();
    c.profile.homework = homework;
    let mut i = input(45, vec![]);
    i.settings.method = method.map(str::to_string);
    DesignTask {
        context: c,
        input: i,
        sources: vec![],
        variants: 1,
        tweak: None,
    }
}

#[test]
fn test_prompts_use_polish_labels_not_codes() {
    let mut t = task_with(None, &["computers", "interactive_board"], false);
    t.input.settings.check_type = Some("kartkowka".into());
    t.input.settings.exercise_types = vec!["roleplay".into()];
    let p = super::design::user(&t);
    assert!(
        p.contains("Wyposażenie sali: komputery dla uczniów, tablica interaktywna"),
        "{p}"
    );
    assert!(p.contains("Sprawdzenie wiedzy: kartkówka"));
    assert!(p.contains("Preferowane ćwiczenia: scenka"));
    for code in ["computers", "interactive_board", "roleplay"] {
        assert!(!p.contains(code), "raw code {code} in the prompt");
    }
}

#[tokio::test]
async fn test_a_flipped_lesson_is_required_explained_and_kept() {
    let t = task_with(Some("flipped"), &[], false);
    let p = super::design::user(&t);
    assert!(
        p.contains("Metoda dydaktyczna wybrana przez nauczyciela (obowiązkowa): odwrócona klasa")
    );
    assert!(p.contains("PRZED lekcją"));
    // No homework set, but a flipped lesson keeps its part before the lesson.
    assert!(!p.contains("nie planuj ich"));
    assert!(p.contains("krótkie zapoznanie się z materiałem przed lekcją"));
    let r = run_design(&Provider::Mock, &t).await.unwrap();
    assert_eq!(
        r.proposals[0].form, "odwrócona klasa",
        "the teacher's form, not the model's"
    );
    // Any other lesson without homework says so as before.
    assert!(super::design::user(&task_with(Some("debate"), &[], false)).contains("nie planuj ich"));
}

#[tokio::test]
async fn test_a_quick_change_puts_the_request_last_and_an_unchanged_answer_fails() {
    let mut t = task_with(None, &[], true);
    let first = run_design(&Provider::Mock, &t)
        .await
        .unwrap()
        .proposals
        .remove(0);
    t.tweak = Some(Tweak {
        kind: "simpler".into(),
        note: "krócej".into(),
        proposal: first,
    });
    let p = super::design::user(&t);
    let ask = p
        .rfind("Najważniejsze - prośba nauczyciela")
        .expect("request at the end");
    assert!(p.find("Obecna propozycja lekcji (JSON)").unwrap() < ask);
    assert!(p[ask..].contains("Uprość lekcję") && p[ask..].contains("krócej"));
    assert!(
        !p.contains("W pack_scope wybierz"),
        "no first-proposal rules for a change"
    );
    // The mock applies the change: a different proposal comes back.
    let changed = run_design(&Provider::Mock, &t)
        .await
        .unwrap()
        .proposals
        .remove(0);
    assert!(changed.title.contains("po zmianie: simpler"));
    // The same change of the changed proposal gives it back as it is: unchanged, told apart.
    t.tweak.as_mut().unwrap().proposal = changed;
    let e = run_design(&Provider::Mock, &t).await.unwrap_err();
    assert!(matches!(e, crate::PipelineError::Unchanged), "{e:?}");
}

#[test]
fn test_the_prompt_states_age_stage_level_and_difficulty() {
    let mut t = task_with(None, &[], true);
    t.context.school_type = "lo".into();
    t.context.grade = 4;
    t.context.class_note = Some("klasa ogólna, przygotowanie do matury z języka polskiego".into());
    t.input.settings.difficulty = Some("harder".into());
    let p = super::design::user(&t);
    assert!(
        p.contains("Uczniowie: ok. 18-19 lat, przed nimi matura."),
        "{p}"
    );
    assert!(p.contains("szkoła ponadpodstawowa"));
    assert!(p.contains("Opis klasy od nauczyciela: klasa ogólna, przygotowanie do matury"));
    assert!(p.contains("Poziom trudności zadań: zaawansowany"), "{p}");
    assert!(
        p.contains("wyższy niż typowy"),
        "an old `harder` reads as advanced"
    );
    // Phase 21: the pilot teacher's levels and teaching methods.
    t.input.settings.difficulty = Some("basic".into());
    t.input.settings.method = Some("case_study".into());
    let p = super::design::user(&t);
    assert!(
        p.contains("Poziom trudności zadań: podstawowy - wprowadzenie"),
        "{p}"
    );
    assert!(
        p.contains("Metoda dydaktyczna wybrana przez nauczyciela (obowiązkowa): studium przypadku"),
        "{p}"
    );
    t.input.settings.method = Some("metoda stacji zadaniowych".into());
    let p = super::design::user(&t);
    assert!(
        p.contains("Metoda dydaktyczna nauczyciela (obowiązkowa): metoda stacji zadaniowych."),
        "{p}"
    );
    t.input.settings.method = None;
    // Primary school: no upper-secondary rule; "auto" difficulty says nothing.
    t.context.school_type = "sp".into();
    t.context.grade = 8;
    t.input.settings.difficulty = Some("auto".into());
    let p = super::design::user(&t);
    assert!(p.contains("Uczniowie: ok. 14-15 lat, przed nimi egzamin ósmoklasisty."));
    assert!(!p.contains("szkoła ponadpodstawowa") && !p.contains("Poziom trudności zadań"));
}

#[test]
fn test_the_prompt_names_the_subject_as_the_teacher_does() {
    let mut t = task_with(None, &[], true);
    let p = super::design::user(&t);
    assert!(p.contains("marketing i reklama"), "{p}");
    // Phase 21 (the pilot teacher: "Przedmiot – tu nauczyciel wpisuje").
    t.context.subject_name = Some("Kampanie reklamowe".into());
    let p = super::design::user(&t);
    assert!(p.contains("Kampanie reklamowe"), "{p}");
    assert!(!p.contains("marketing i reklama"), "{p}");
}

#[tokio::test]
async fn test_questions_at_most_three_and_none_after_a_full_description() {
    let mut t = QuestionsTask {
        context: ctx(),
        input: input(45, vec![]),
        sources: vec![],
    };
    let r = run_questions(&Provider::Mock, &t).await.unwrap();
    assert_eq!(r.questions.len(), 3, "{:?}", r.questions);
    assert!(r.questions[0].contains("Zasięg reklamy"));
    t.input.notes = "Uczniowie znają podstawy. ".repeat(15);
    let r = run_questions(&Provider::Mock, &t).await.unwrap();
    assert!(r.questions.is_empty());
}

#[test]
fn test_questions_are_tidied() {
    let raw = ["  A? ", "", "A?", "B?", "C?", "D?"]
        .map(String::from)
        .to_vec();
    assert_eq!(super::questions::tidy(raw), ["A?", "B?", "C?"]);
}

#[test]
fn test_the_answers_reach_the_proposal_prompt() {
    let mut t = task_with(None, &[], true);
    t.input.clarifications = vec![
        Clarification {
            question: "Co uczniowie już wiedzą?".into(),
            answer: "Znają pojęcie grupy docelowej.".into(),
        },
        Clarification {
            question: "Na co położyć nacisk?".into(),
            answer: " ".into(),
        },
    ];
    let p = super::design::user(&t);
    assert!(p.contains("Doprecyzowanie od nauczyciela"), "{p}");
    assert!(p.contains("Znają pojęcie grupy docelowej."), "{p}");
    // A question left without an answer is not sent.
    assert!(!p.contains("Na co położyć nacisk?"), "{p}");
    t.input.clarifications.clear();
    assert!(!super::design::user(&t).contains("Doprecyzowanie"));
}

#[tokio::test]
async fn test_popraw_sends_the_note_and_the_current_version() {
    let d = run_design(&Provider::Mock, &task_with(None, &[], false))
        .await
        .unwrap();
    let mut t = MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: d.proposals[0].clone(),
        sources: vec![],
        kind: "worksheet".into(),
        related: vec![],
        revision: None,
    };
    assert!(!super::material::user(&t).contains("poprawka"));
    t.revision = Some(Revision {
        note: "Dodaj zadanie o budżecie kampanii.".into(),
        previous: serde_json::json!({ "title": "Karta 1" }),
    });
    let p = super::material::user(&t);
    assert!(p.contains("Dodaj zadanie o budżecie kampanii."), "{p}");
    assert!(p.contains("\"title\":\"Karta 1\""), "{p}");
}

#[tokio::test]
async fn test_the_wzor_reaches_its_material_only() {
    // Phase 21 (the pilot teacher: "wybierz wzór", "Jak ma wyglądać karta pracy?").
    let d = run_design(&Provider::Mock, &task_with(None, &[], false))
        .await
        .unwrap();
    let mut t = MaterialTask {
        context: ctx(),
        input: input(45, vec![]),
        proposal: d.proposals[0].clone(),
        sources: vec![],
        kind: "worksheet".into(),
        related: vec![],
        revision: None,
    };
    t.input.settings.styles.insert(
        "worksheet".into(),
        domain::studio::styles::MaterialStyle {
            preset: "levels".into(),
            note: "Zadania o budżecie klasy.".into(),
        },
    );
    let p = super::material::user(&t);
    assert!(p.contains("części A (podstawowy)"), "{p}");
    assert!(p.contains("Zadania o budżecie klasy."), "{p}");
    t.kind = "quiz".into();
    assert!(!super::material::user(&t).contains("Wzór wybrany"));
}

/// Phase 24 A: every method of the one "Dostosuj" list has its name and meaning for the prompts
/// (the former lesson forms brought theirs along).
#[test]
fn test_every_method_of_the_one_list_is_explained() {
    for m in domain::studio::taxonomy::METHODS {
        let (name, meaning) = catalog::pl::teaching_method(m);
        assert!(name != m && !meaning.is_empty(), "{m}");
    }
    for e in domain::studio::taxonomy::EXERCISES {
        assert_ne!(catalog::pl::exercise(e), e, "{e}");
    }
    for c in domain::studio::taxonomy::CHECKS {
        // "sprawdzian" is its own label.
        assert!(c == "sprawdzian" || catalog::pl::check_type(c) != c, "{c}");
    }
}

/// Phase 24 B ("inna (wpisz)"): the teacher's own qualification and class profile reach the
/// prompt as written.
#[test]
fn test_own_qualification_and_profile_reach_the_prompt() {
    let mut t = task_with(None, &[], false);
    t.context.qualification = Some("Technik grafiki i poligrafii cyfrowej".into());
    t.context.profile.profile_kind = Some("mundurowy".into());
    let p = super::design::user(&t);
    assert!(
        p.contains("kwalifikacja Technik grafiki i poligrafii cyfrowej"),
        "{p}"
    );
    assert!(p.contains("Profil klasy: mundurowy"), "{p}");
}
