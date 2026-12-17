//! Slot and period ranges of the outline units.

use super::{ClassContext, Unit};

/// Assign 1-based indices and consecutive slot/period ranges to units, in order.
pub fn assign_ranges(units: &mut [Unit], ctx: &ClassContext) {
    let mut seq = 1u32;
    for (i, u) in units.iter_mut().enumerate() {
        u.index = i as u32 + 1;
        u.from_seq = seq;
        u.to_seq = seq + u.lessons.max(1) - 1;
        u.from_period = ctx
            .slot_periods
            .get(u.from_seq as usize - 1)
            .copied()
            .unwrap_or(0);
        u.to_period = ctx
            .slot_periods
            .get(u.to_seq as usize - 1)
            .copied()
            .unwrap_or(0);
        seq = u.to_seq + 1;
    }
}
