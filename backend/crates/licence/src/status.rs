//! Licence status: stacking, warnings and locked mode.

use crate::LicencePayload;
use chrono::NaiveDate;
use serde::Serialize;

/// Days before the end of coverage when the daily warning starts.
pub const WARN_DAYS: i64 = 14;
/// Days before the end of coverage when the big (friendly) warning starts.
pub const FINAL_WARN_DAYS: i64 = 3;

/// Access state of a school.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessState {
    /// No licence installed at all.
    NotInstalled,
    /// Full access, no warning.
    Active,
    /// Full access, daily reminder (14 days or less left).
    Warning,
    /// Full access, big friendly warning (3 days or less left).
    FinalWarning,
    /// Locked mode: dashboard titles only (+ admin data exit).
    Locked,
}

/// Computed status for one school.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LicenceStatus {
    /// Access state.
    pub state: AccessState,
    /// Last day of the continuous covered period starting today.
    pub covered_until: Option<NaiveDate>,
    /// Days left until `covered_until` (0 = last day).
    pub days_left: Option<i64>,
    /// When locked: first day of a future licence already installed.
    pub next_starts: Option<NaiveDate>,
}

impl LicenceStatus {
    /// True when the school may use the full application.
    pub fn has_access(&self) -> bool {
        matches!(
            self.state,
            AccessState::Active | AccessState::Warning | AccessState::FinalWarning
        )
    }
}

/// Compute the status from all installed (already verified) licences.
pub fn compute_status(licences: &[LicencePayload], today: NaiveDate) -> LicenceStatus {
    let covering: Vec<_> = licences.iter().filter(|l| l.covers(today)).collect();
    let Some(mut end) = covering.iter().map(|l| l.valid_to).max() else {
        let next_starts = licences
            .iter()
            .map(|l| l.valid_from)
            .filter(|d| *d > today)
            .min();
        let state = if licences.is_empty() {
            AccessState::NotInstalled
        } else {
            AccessState::Locked
        };
        return LicenceStatus {
            state,
            covered_until: None,
            days_left: None,
            next_starts,
        };
    };
    // Extend through licences that start on or before the day after the current end.
    loop {
        let next = licences
            .iter()
            .filter(|l| l.valid_from <= end.succ_opt().unwrap_or(end) && l.valid_to > end)
            .map(|l| l.valid_to)
            .max();
        match next {
            Some(n) => end = n,
            None => break,
        }
    }
    let days_left = (end - today).num_days();
    let state = if days_left <= FINAL_WARN_DAYS {
        AccessState::FinalWarning
    } else if days_left <= WARN_DAYS {
        AccessState::Warning
    } else {
        AccessState::Active
    };
    LicenceStatus {
        state,
        covered_until: Some(end),
        days_left: Some(days_left),
        next_starts: None,
    }
}

/// Phase 24 E: the holder of a school's licences - the one covering `today`, else the newest (a
/// locked school keeps its kind); a school with none is a school.
pub fn holder_of(licences: &[LicencePayload], today: NaiveDate) -> crate::LicenceHolder {
    licences
        .iter()
        .find(|l| l.covers(today))
        .or_else(|| licences.iter().max_by_key(|l| l.valid_to))
        .map_or(crate::LicenceHolder::School, |l| l.holder)
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
