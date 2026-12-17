//! Validation of studio requests (sizes and codes; the content stays the teacher's).

use crate::error::{ApiError, ApiResult};
use catalog::{SCHOOL_TYPES, SUBJECTS, valid};
use domain::studio::{ClassProfile, DesignInput, Proposal};

/// Equipment codes of the class profile.
pub const EQUIPMENT: [&str; 5] = [
    "projector",
    "computers",
    "internet",
    "interactive_board",
    "phones_allowed",
];
/// Quick tweak kinds.
pub const TWEAKS: [&str; 6] = [
    "simpler",
    "less",
    "more_examples",
    "more_guidance",
    "change_exercise",
    "custom",
];
const START_MODES: [&str; 3] = ["own_idea", "options", "with_students"];
const LEVELS: [&str; 5] = ["new", "basics", "apply", "revise", "check"];
const SOURCE_MODES: [&str; 2] = ["only_mine", "suggest"];
/// Phase 24 A: the one taxonomy (`project` is a method now).
const CHECKS: [&str; 4] = domain::studio::taxonomy::CHECKS;

fn len_ok(s: &str, max: usize) -> bool {
    s.chars().count() <= max
}

/// Anonymous class profile: counts in range, known equipment, short needs note.
pub fn profile(p: &ClassProfile) -> ApiResult<()> {
    let ok = p.students_count.is_none_or(|n| (1..=60).contains(&n))
        && p.lesson_minutes.is_none_or(|m| (10..=180).contains(&m))
        && p.equipment.len() <= EQUIPMENT.len()
        && p.equipment.iter().all(|e| EQUIPMENT.contains(&e.as_str()))
        && p.needs_note.as_deref().is_none_or(|n| len_ok(n, 500))
        // Phase 16: class profile code from the list (or none). Phase 24 B: or the teacher's own
        // profile ("inna (wpisz)").
        && p
            .profile_kind
            .as_deref()
            .is_none_or(|k| catalog::code_or_own(&domain::studio::PROFILE_KINDS, k, 80));
    if ok {
        Ok(())
    } else {
        Err(ApiError::bad("invalid_profile"))
    }
}

/// Teacher's request. A quick lesson (no class) needs subject, school type and grade.
/// Kinds a pack may contain: every known kind, the multimedia ones only with the flag on
/// (CR-03; Phase 21: from the registry of kinds).
fn kind_allowed(k: &str, multimedia: bool) -> bool {
    domain::studio::kinds::allowed(k, multimedia)
}

pub fn input(i: &DesignInput, multimedia: bool) -> ApiResult<()> {
    let s = &i.settings;
    let quick_ok = i.class_id.is_some()
        || (i.subject.as_deref().is_some_and(|c| valid(SUBJECTS, c))
            && i.school_type
                .as_deref()
                .is_some_and(|c| valid(SCHOOL_TYPES, c))
            && i.grade.is_some_and(|g| (1..=8).contains(&g)));
    let ok = quick_ok
        && !i.topic.trim().is_empty()
        && len_ok(&i.topic, 200)
        && (10..=180).contains(&i.duration)
        && START_MODES.contains(&i.start_mode.as_str())
        && LEVELS.contains(&i.knowledge_level.as_str())
        && SOURCE_MODES.contains(&i.sources_mode.as_str())
        && i.source_ids.len() <= 10
        && len_ok(&i.notes, 4000)
        && s.form.as_deref().is_none_or(|f| len_ok(f, 40))
        && s.difficulty.as_deref().is_none_or(|d| len_ok(d, 20))
        && s.method.as_deref().is_none_or(|m| len_ok(m, 120))
        && s.check_type.as_deref().is_none_or(|c| CHECKS.contains(&c))
        && s.exercise_types.len() <= 10
        && s.exercise_types.iter().all(|e| len_ok(e, 40))
        && s.pack_scope.iter().all(|k| kind_allowed(k, multimedia))
        // Phase 21: the wzór of each material (a known preset, a bounded note).
        && s.styles.len() <= domain::studio::KINDS.len()
        && s.styles
            .iter()
            .all(|(k, st)| domain::studio::styles::valid(k, st));
    if !ok {
        return Err(ApiError::bad("invalid_design"));
    }
    i.profile.as_ref().map_or(Ok(()), profile)
}

/// Teacher-edited proposal: present parts and bounded size.
pub fn proposal(p: &Proposal, multimedia: bool) -> ApiResult<()> {
    let size = serde_json::to_string(p).map_or(usize::MAX, |s| s.len());
    let ok = !p.title.trim().is_empty()
        && !p.phases.is_empty()
        && p.phases.len() <= 15
        && p.phases.iter().all(|ph| (1..=180).contains(&ph.minutes))
        && p.pack_scope.iter().all(|k| kind_allowed(k, multimedia))
        && size <= 60_000;
    if ok {
        Ok(())
    } else {
        Err(ApiError::bad("invalid_proposal"))
    }
}
