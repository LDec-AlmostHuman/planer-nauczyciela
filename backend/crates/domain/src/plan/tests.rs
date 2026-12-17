use super::curriculum::{OfficialRequirement, diff};
use super::map::{MapLesson, build};
use super::reflow::{place, unit_ranges};
use super::*;
use calendar::{Period, PeriodKind, Slot};

fn d(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 9, day).unwrap()
}

fn schedule() -> Schedule {
    // Week 1: Mon 7 (two lessons), Wed 9; week 2: Mon 14, Wed 16.
    let slot = |seq, n, day| Slot {
        seq,
        n,
        date: d(day),
    };
    Schedule {
        periods: vec![
            Period {
                index: 1,
                kind: PeriodKind::Week,
                start: d(7),
                end: d(13),
                slots: vec![slot(1, 1, 7), slot(2, 2, 7), slot(3, 3, 9)],
            },
            Period {
                index: 2,
                kind: PeriodKind::Week,
                start: d(14),
                end: d(20),
                slots: vec![slot(4, 1, 14), slot(5, 2, 16)],
            },
        ],
        total_slots: 5,
        teaching_periods: 2,
        calendar_weeks: 2,
        skipped: vec![],
    }
}

#[test]
fn test_lost_slot_shifts_lessons_and_uses_reserve() {
    let s = schedule();
    let all = all_slots(&s);
    assert_eq!((all[1].date, all[1].n), (Some(d(7)), 2));
    let lost = vec![LostSlot {
        date: d(7),
        n: 2,
        reason: "wycieczka".into(),
    }];
    let avail = available_slots(&s, &lost);
    assert_eq!(avail.len(), 4);
    let placed = place(4, &avail).unwrap();
    assert_eq!(
        placed
            .iter()
            .map(|p| (p.date.unwrap(), p.period))
            .collect::<Vec<_>>(),
        vec![(d(7), 1), (d(9), 1), (d(14), 2), (d(16), 2)]
    );
    assert!(place(5, &avail).is_none(), "no reserve left");
}

#[test]
fn test_unit_ranges_follow_inserted_lesson() {
    let unit = |index, lessons| crate::generation::Unit {
        index,
        title: "U".into(),
        lessons,
        goals: vec![],
        milestone: None,
        from_seq: 0,
        to_seq: 0,
        from_period: 0,
        to_period: 0,
    };
    let mut units = vec![unit(1, 2), unit(2, 2)];
    unit_ranges(&mut units, &[1, 1, 1, 2, 2], &[1, 1, 1, 2, 2]);
    assert_eq!(
        (
            units[0].lessons,
            units[0].to_seq,
            units[1].from_seq,
            units[1].from_period
        ),
        (3, 3, 4, 2)
    );
}

#[test]
fn test_requirement_map_and_gaps() {
    let r = |code: Option<&str>, text: &str, stage: &str| LessonRequirement {
        code: code.map(str::to_string),
        text: text.into(),
        stage: stage.into(),
    };
    let a = [
        r(Some("I.1.2"), "własny opis", "introduce"),
        r(None, "Apostrofa", "introduce"),
    ];
    let b = [
        r(Some("I.1.2"), "x", "practice"),
        r(None, "apostrofa ", "check"),
    ];
    let c = [r(Some("I.1.2"), "x", "check")];
    let lessons = [
        MapLesson {
            seq: 1,
            done: true,
            requirements: &a,
        },
        MapLesson {
            seq: 2,
            done: false,
            requirements: &b,
        },
        MapLesson {
            seq: 3,
            done: false,
            requirements: &c,
        },
    ];
    let m = build(&lessons, &|code| {
        (code == "I.1.2").then(|| "Tekst urzędowy".to_string())
    });
    assert_eq!(m.items.len(), 2);
    let i = &m.items[0];
    assert_eq!(
        (
            i.text.as_str(),
            i.official,
            i.introduce.clone(),
            i.practice.clone(),
            i.check.clone()
        ),
        ("Tekst urzędowy", true, vec![1], vec![2], vec![3])
    );
    assert_eq!((i.done["introduce"], i.done["check"]), (true, false));
    assert_eq!(m.gaps.len(), 1);
    assert_eq!(
        (m.gaps[0].key.as_str(), m.gaps[0].missing.clone()),
        ("apostrofa", vec!["practice"])
    );
}

#[test]
fn test_curriculum_diff() {
    let o = |c: &str, t: &str| OfficialRequirement {
        code: c.into(),
        text: t.into(),
        optional: None,
    };
    let d = diff(
        &[o("1", "A"), o("2", "B  b"), o("3", "C")],
        &[o("1", "A"), o("2", "B b"), o("3", "C nowe"), o("4", "D")],
    );
    assert_eq!((d.added.len(), d.removed.len(), d.changed.len()), (1, 0, 1));
    assert_eq!(d.touched(), vec!["3"]);
    let d = diff(&[o("1", "A")], &[]);
    assert_eq!(d.removed[0].code, "1");
}
