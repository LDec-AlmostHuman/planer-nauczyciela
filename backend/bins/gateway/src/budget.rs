//! Per-licence daily token budget: a valid activation code cannot be used as an unlimited
//! free LLM. In memory (resets on restart); usage is also logged for billing/analysis.

use chrono::NaiveDate;
use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

/// Daily budget tracker.
#[derive(Debug)]
pub struct Budget {
    limit: u64,
    used: Mutex<HashMap<(Uuid, NaiveDate), u64>>,
}

impl Budget {
    /// New tracker with a daily limit (input + output tokens) per licence.
    pub fn new(limit: u64) -> Self {
        Self {
            limit,
            used: Mutex::new(HashMap::new()),
        }
    }

    /// True while the licence is under its budget for `day`.
    pub fn allows(&self, licence: Uuid, day: NaiveDate) -> bool {
        self.used.lock().map_or(true, |m| {
            m.get(&(licence, day)).copied().unwrap_or(0) < self.limit
        })
    }

    /// Add usage; old days are dropped.
    pub fn add(&self, licence: Uuid, day: NaiveDate, tokens: u64) {
        if let Ok(mut m) = self.used.lock() {
            m.retain(|(_, d), _| *d >= day);
            *m.entry((licence, day)).or_insert(0) += tokens;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_budget_blocks_after_limit_and_resets_next_day() {
        let b = Budget::new(100);
        let (l, d1) = (
            Uuid::new_v4(),
            NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
        );
        assert!(b.allows(l, d1));
        b.add(l, d1, 100);
        assert!(!b.allows(l, d1));
        assert!(b.allows(l, d1.succ_opt().unwrap()));
        assert!(b.allows(Uuid::new_v4(), d1));
    }
}
