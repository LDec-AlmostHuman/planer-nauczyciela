//! Phase 22 (C3, the pilot teacher's rozkład: "Temat · 2 godz."): a topic of N hours is a block of N lessons,
//! one per hour and one slot each; hours 2..N carry `cont` ("continues the topic of the lesson
//! before"). Everything that keys on "lesson number = slot number" - laying lessons on dates,
//! reflow, postponing, the unit ranges, statuses per hour - stays as it was (C1 decision).

use std::ops::Range;

/// Most hours in one topic: 4 × 45 minutes is the studio's longest lesson (180).
pub const BLOCK_MAX: usize = 4;

/// Make the flags valid: the plan's first lesson and each unit's first lesson start a block, and
/// no block is longer than `BLOCK_MAX`. `units` holds each lesson's unit; an empty slice means
/// one unit.
pub fn fix(cont: &mut [bool], units: &[i32]) {
    let mut run = 0;
    for (i, c) in cont.iter_mut().enumerate() {
        let unit_start = i == 0 || units.get(i) != units.get(i - 1);
        if unit_start || run >= BLOCK_MAX {
            *c = false;
        }
        run = if *c { run + 1 } else { 1 };
    }
}

/// Flags that match the lessons: `fix`, and a lesson whose topic differs from the one before
/// starts a topic of its own (a unit regenerated around hours the teacher joined and kept).
pub fn consistent(cont: &mut [bool], units: &[i32], topics: &[&str]) {
    for (i, c) in cont.iter_mut().enumerate().skip(1) {
        if *c && topics.get(i) != topics.get(i - 1) {
            *c = false;
        }
    }
    fix(cont, units);
}

/// The blocks as index ranges, in order.
pub fn ranges(cont: &[bool]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    for (i, c) in cont.iter().enumerate() {
        match out.last_mut() {
            Some(r) if *c => r.end = i + 1,
            _ => out.push(i..i + 1),
        }
    }
    out
}

/// The block holding lesson `i`.
pub fn block_of(cont: &[bool], i: usize) -> Range<usize> {
    ranges(cont)
        .into_iter()
        .find(|r| r.contains(&i))
        .unwrap_or(i..i + 1)
}

/// Why a lesson cannot continue the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinError {
    /// The plan's first lesson, or the first of its unit.
    UnitStart,
    /// The joined topic would have more than `BLOCK_MAX` hours.
    TooLong,
}

/// Can lesson `i` (with its own continuation hours) join the topic of the lesson before?
pub fn can_join(cont: &[bool], units: &[i32], i: usize) -> Result<(), JoinError> {
    if i == 0 || i >= cont.len() || units.get(i) != units.get(i - 1) {
        return Err(JoinError::UnitStart);
    }
    let before = block_of(cont, i - 1);
    let own = block_of(cont, i);
    if before == own {
        // Already one topic.
        return Ok(());
    }
    if before.len() + own.len() > BLOCK_MAX {
        return Err(JoinError::TooLong);
    }
    Ok(())
}

/// Each block's first lesson (index) and its hours (topics are numbered by their first hours).
pub fn hours(cont: &[bool]) -> Vec<(usize, usize)> {
    ranges(cont).iter().map(|r| (r.start, r.len())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fix_starts_units_and_caps_blocks() {
        let mut c = vec![true, true, false, true, true, true, true, true];
        fix(&mut c, &[1, 1, 1, 1, 1, 1, 1, 2]);
        // The first lesson starts a block; indices 2..=6 would be 5 hours, so the fifth starts
        // anew; the unit change starts a block too.
        assert_eq!(c, [false, true, false, true, true, true, false, false]);
        let mut one = vec![true, true];
        fix(&mut one, &[]);
        assert_eq!(one, [false, true]);
    }

    #[test]
    fn test_a_continuation_with_another_topic_starts_anew() {
        let mut c = vec![false, true, true, true];
        consistent(&mut c, &[1, 1, 1, 1], &["A", "A", "B", "B"]);
        assert_eq!(c, [false, true, false, true]);
    }

    #[test]
    fn test_ranges_and_blocks() {
        let c = [false, true, false, false, true, true];
        assert_eq!(ranges(&c), vec![0..2, 2..3, 3..6]);
        assert_eq!(block_of(&c, 4), 3..6);
        assert_eq!(hours(&c), vec![(0, 2), (2, 1), (3, 3)]);
        assert!(ranges(&[]).is_empty());
    }

    #[test]
    fn test_join_rules() {
        let c = [false, true, false, false, true, true, false];
        let u = [1, 1, 1, 2, 2, 2, 2];
        assert_eq!(can_join(&c, &u, 0), Err(JoinError::UnitStart));
        assert_eq!(
            can_join(&c, &u, 3),
            Err(JoinError::UnitStart),
            "unit 2 starts"
        );
        assert_eq!(can_join(&c, &u, 2), Ok(()), "2 + 1 hours");
        assert_eq!(can_join(&c, &u, 6), Ok(()), "3 + 1 hours");
        assert_eq!(can_join(&c, &u, 1), Ok(()), "already one topic");
        let long = [false, true, true, false, true];
        assert_eq!(
            can_join(&long, &[], 3),
            Err(JoinError::TooLong),
            "3 + 2 hours"
        );
    }
}
