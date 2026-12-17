//! Reflow: lessons in order are laid on the available slots; unit ranges (lesson numbers and
//! periods) are recomputed from the lessons after an insert or removal.

use super::PlanSlot;
use crate::generation::Unit;

/// Slot of every lesson (in order), or `None` when there are more lessons than slots.
pub fn place(lessons: usize, slots: &[PlanSlot]) -> Option<Vec<PlanSlot>> {
    (lessons <= slots.len()).then(|| slots[..lessons].to_vec())
}

/// Recompute unit lesson counts and ranges from the lessons' units (in lesson order) and the
/// periods of their slots.
pub fn unit_ranges(units: &mut [Unit], lesson_units: &[u32], periods: &[u32]) {
    for u in units.iter_mut() {
        let seqs: Vec<usize> = lesson_units
            .iter()
            .enumerate()
            .filter(|(_, x)| **x == u.index)
            .map(|(i, _)| i)
            .collect();
        let (Some(first), Some(last)) = (seqs.first(), seqs.last()) else {
            continue;
        };
        u.lessons = seqs.len() as u32;
        u.from_seq = *first as u32 + 1;
        u.to_seq = *last as u32 + 1;
        u.from_period = periods.get(*first).copied().unwrap_or(0);
        u.to_period = periods.get(*last).copied().unwrap_or(0);
    }
}
