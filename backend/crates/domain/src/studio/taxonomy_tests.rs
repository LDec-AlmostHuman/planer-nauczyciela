use super::*;
use crate::studio::DesignSettings;

fn input(settings: DesignSettings) -> DesignInput {
    serde_json::from_value::<DesignInput>(serde_json::json!({
        "topic": "Inwokacja", "duration": 45, "start_mode": "options",
        "knowledge_level": "new", "sources_mode": "suggest"
    }))
    .map(|mut i| {
        i.settings = settings;
        i
    })
    .expect("input")
}

fn norm(settings: DesignSettings) -> DesignInput {
    let mut i = input(settings);
    normalize(&mut i);
    i
}

fn form(f: &str) -> DesignSettings {
    DesignSettings {
        form: Some(f.into()),
        ..Default::default()
    }
}

#[test]
fn every_former_form_becomes_a_method() {
    let cases = [
        ("new_knowledge", "theory_example_practice"),
        ("problem", "problem"),
        ("project", "project"),
        ("flipped", "flipped"),
        ("debate", "debate"),
        ("experiment", "experiment"),
        ("text_analysis", "text_analysis"),
        ("game", "game"),
        ("mixed", "mixed"),
    ];
    for (old, new) in cases {
        let i = norm(form(old));
        assert_eq!(i.settings.method.as_deref(), Some(new), "{old}");
        assert_eq!(i.settings.form, None, "{old}");
    }
    // "dobierz automatycznie" and an unknown form leave the method to the assistant.
    for old in ["auto", "", "something"] {
        let i = norm(form(old));
        assert_eq!(i.settings.method, None, "{old}");
        assert_eq!(i.settings.form, None, "{old}");
    }
}

#[test]
fn the_teachers_method_wins_over_a_former_form() {
    let i = norm(DesignSettings {
        form: Some("debate".into()),
        method: Some("case_study".into()),
        ..Default::default()
    });
    assert_eq!(i.settings.method.as_deref(), Some("case_study"));
    let own = norm(DesignSettings {
        form: Some("game".into()),
        method: Some("metoda stacji zadaniowych".into()),
        ..Default::default()
    });
    assert_eq!(
        own.settings.method.as_deref(),
        Some("metoda stacji zadaniowych")
    );
    // "auto" is no choice - the form fills it.
    let auto = norm(DesignSettings {
        form: Some("flipped".into()),
        method: Some("auto".into()),
        ..Default::default()
    });
    assert_eq!(auto.settings.method.as_deref(), Some("flipped"));
}

#[test]
fn revision_is_the_stage_not_a_method() {
    let i = norm(DesignSettings {
        method: Some("revision".into()),
        ..Default::default()
    });
    assert_eq!(i.settings.method, None);
    assert_eq!(i.knowledge_level, "revise");
    // With a former form as well, the form becomes the method.
    let both = norm(DesignSettings {
        method: Some("revision".into()),
        form: Some("game".into()),
        ..Default::default()
    });
    assert_eq!(both.settings.method.as_deref(), Some("game"));
    assert_eq!(both.knowledge_level, "revise");
}

#[test]
fn method_like_exercises_move_to_the_method() {
    let cases = [
        ("oxford_debate", "debate"),
        ("simulation_game", "game"),
        ("workshop", "workshop"),
    ];
    for (old, new) in cases {
        let i = norm(DesignSettings {
            exercise_types: vec!["essay".into(), old.into()],
            ..Default::default()
        });
        assert_eq!(i.settings.method.as_deref(), Some(new), "{old}");
        assert_eq!(
            i.settings.exercise_types,
            vec!["essay".to_string()],
            "{old}"
        );
    }
    // The first one found fills an empty method; a chosen method stays.
    let two = norm(DesignSettings {
        exercise_types: vec!["simulation_game".into(), "oxford_debate".into()],
        ..Default::default()
    });
    assert_eq!(two.settings.method.as_deref(), Some("game"));
    assert!(two.settings.exercise_types.is_empty());
    let kept = norm(DesignSettings {
        method: Some("problem".into()),
        exercise_types: vec!["workshop".into(), "roleplay".into()],
        ..Default::default()
    });
    assert_eq!(kept.settings.method.as_deref(), Some("problem"));
    assert_eq!(kept.settings.exercise_types, vec!["roleplay".to_string()]);
}

#[test]
fn the_project_check_becomes_the_project_method() {
    let i = norm(DesignSettings {
        check_type: Some("project".into()),
        ..Default::default()
    });
    assert_eq!(i.settings.check_type, None);
    assert_eq!(i.settings.method.as_deref(), Some("project"));
    let kept = norm(DesignSettings {
        check_type: Some("project".into()),
        method: Some("case_study".into()),
        ..Default::default()
    });
    assert_eq!(kept.settings.method.as_deref(), Some("case_study"));
    assert_eq!(kept.settings.check_type, None);
}

#[test]
fn new_values_stay_and_normalizing_twice_changes_nothing() {
    let s = DesignSettings {
        method: Some("experiment".into()),
        check_type: Some("kartkowka".into()),
        exercise_types: vec!["exercises".into(), "presentation".into()],
        ..Default::default()
    };
    let once = norm(s.clone());
    assert_eq!(once.settings, s);
    let mut twice = once.clone();
    normalize(&mut twice);
    assert_eq!(twice, once);
}

#[test]
fn every_option_is_in_one_list_only() {
    let mut all: Vec<&str> = METHODS
        .iter()
        .chain(&EXERCISES)
        .chain(&CHECKS)
        .copied()
        .collect();
    let n = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), n);
}
