//! Build the gateway context for a class from its stored data and computed schedule.

use super::pii::scrub;
use calendar::{PeriodKind, Schedule};
use domain::ClassData;
use domain::generation::ClassContext;
use domain::plan::PlanSlot;

/// Class context with one period index per lesson slot.
pub fn class_context(c: &ClassData, s: &Schedule) -> ClassContext {
    let slots: Vec<_> = s
        .periods
        .iter()
        .flat_map(|p| p.slots.iter().map(move |sl| (p.index, sl.date)))
        .collect();
    let kind = s.periods.first().map_or(PeriodKind::Week, |p| p.kind);
    ClassContext {
        subject: c.input.subject.clone(),
        subject_name: c.input.subject_name.as_deref().map(scrub),
        school_type: c.input.school_type.clone(),
        study_form: c.input.study_form.clone(),
        grade: c.input.grade,
        // Phase 24 B: the qualification and the profile may be the teacher's own words.
        qualification: c.input.qualification.as_deref().map(scrub),
        profile: c.input.profile.as_deref().map(scrub),
        school_year: c.input.school_year.clone(),
        graduating: c.input.graduating,
        first_date: slots.first().map_or(c.input.calendar.start, |x| x.1),
        last_date: slots.last().map_or(c.input.calendar.end, |x| x.1),
        slot_periods: slots.iter().map(|x| x.0).collect(),
        period_kind: if kind == PeriodKind::Zjazd {
            "zjazd".into()
        } else {
            "week".into()
        },
        // Phase 16 (the pilot teacher): class profile, scope and homework from the class profile card.
        profile_kind: c
            .studio_profile
            .as_ref()
            .and_then(|p| p.profile_kind.as_deref().map(scrub)),
        extended: c.studio_profile.as_ref().is_some_and(|p| p.extended),
        homework: c.studio_profile.as_ref().is_some_and(|p| p.homework),
        // Filled by the caller from the database (`api::podstawa::for_class`).
        podstawa: Vec::new(),
        podstawa_sections: Vec::new(),
        podstawa_readings: Vec::new(),
        podstawa_this_year: false,
    }
}

/// Context for planning (Phase 10): only the slots the plan uses - calendar slots minus lost
/// slots, minus the reserve kept free at the end. Returns the context and the available slots.
pub fn plan_context(
    c: &ClassData,
    s: &Schedule,
    p: &db::programmes::Programme,
) -> (ClassContext, Vec<PlanSlot>) {
    // Phase 21: only the slots of the plan's semester. Phase 22: a class without a timetable has
    // the plan's hours as undated slots, and the semester's dates.
    let slots = domain::plan::slots::of(
        &c.input.calendar,
        s,
        &p.semester,
        &p.lost_slots,
        p.hours.and_then(|h| u32::try_from(h).ok()),
    )
    .avail;
    let mut ctx = class_context(c, s);
    let (from, to) = domain::plan::semester::window(&c.input.calendar, &p.semester);
    (ctx.first_date, ctx.last_date) = (from, to);
    let len = slots
        .len()
        .saturating_sub(usize::try_from(p.reserve).unwrap_or(0))
        .max(1)
        .min(slots.len());
    ctx.slot_periods = slots.iter().take(len).map(|x| x.period).collect();
    if let (Some(first), Some(last)) = (
        slots.first().and_then(|x| x.date),
        slots.get(len.saturating_sub(1)).and_then(|x| x.date),
    ) {
        ctx.first_date = first;
        ctx.last_date = last;
    }
    (ctx, slots)
}
