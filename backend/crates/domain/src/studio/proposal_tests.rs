use super::*;

fn phase(m: u16) -> Phase {
    Phase {
        name: "x".into(),
        minutes: m,
        teacher: String::new(),
        students: String::new(),
        materials: vec![],
    }
}

fn proposal(mins: &[u16]) -> Proposal {
    Proposal {
        title: "t".into(),
        goal: "g".into(),
        success_criteria: vec![],
        requirements: vec![],
        form: "problem".into(),
        form_reason: String::new(),
        phases: mins.iter().map(|m| phase(*m)).collect(),
        adaptations: vec![],
        exercises: vec![],
        animation_script: None,
        pack_scope: vec![],
        provenance: vec![],
        culture_refs: vec![],
        readings: vec![],
        warnings: vec![],
    }
}

#[test]
fn test_fit_duration_scales_to_exact_total() {
    for (mins, d) in [
        (vec![10u16, 20, 20], 45u16),
        (vec![5, 5, 5], 90),
        (vec![30, 30], 45),
        (vec![1], 45),
    ] {
        let mut p = proposal(&mins);
        p.fit_duration(d);
        assert_eq!(
            p.phases.iter().map(|x| x.minutes).sum::<u16>(),
            d,
            "{mins:?}"
        );
        assert!(p.phases.iter().all(|x| x.minutes >= 1));
    }
}

#[test]
fn test_exact_total_is_unchanged() {
    let mut p = proposal(&[10, 25, 10]);
    p.fit_duration(45);
    assert_eq!(
        p.phases.iter().map(|x| x.minutes).collect::<Vec<_>>(),
        vec![10, 25, 10]
    );
}

#[test]
fn test_scope_normalised_in_pack_order() {
    let mut p = proposal(&[45]);
    p.pack_scope = vec!["quiz".into(), "bogus".into(), "scenario".into()];
    p.normalise_scope();
    assert_eq!(p.pack_scope, vec!["scenario", "quiz"]);
    p.pack_scope.clear();
    p.normalise_scope();
    // Phase 21: the pilot teacher's default pack - the note and the answer key instead of the vademecum.
    assert_eq!(p.pack_scope, super::super::kinds::MATERIAL_KINDS);
}

#[test]
fn test_the_time_for_the_pupils_own_work() {
    assert_eq!(proposal(&[5, 30, 10]).work_minutes(), 30);
    assert_eq!(proposal(&[5, 12, 15, 13]).work_minutes(), 27);
    assert_eq!(proposal(&[20, 25]).work_minutes(), 25);
    assert_eq!(proposal(&[]).work_minutes(), 0);
}
