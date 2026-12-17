//! Film metadata on a teacher's link (Phase 12, COMPLIANCE-REVIEW: CR-03). the pilot teacher: "Przy filmach
//! potrzebne są długość, zakres fragmentu i data sprawdzenia dostępności." The portal never fetches
//! or embeds the film; the teacher records what they checked.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Days after which the availability check is considered stale.
pub const CHECK_DAYS: i64 = 90;

/// What the teacher recorded about a film.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Video {
    /// Length of the whole film in seconds.
    pub duration_seconds: u32,
    /// Start of the fragment to show (seconds), when only a fragment is used.
    #[serde(default)]
    pub start: Option<u32>,
    /// End of the fragment (seconds).
    #[serde(default)]
    pub end: Option<u32>,
    /// When the teacher last checked that the film is available.
    #[serde(default)]
    pub checked_on: Option<NaiveDate>,
}

impl Video {
    /// Sensible values: up to 6 hours, fragment inside the film and not empty.
    pub fn valid(&self) -> bool {
        let fragment = match (self.start, self.end) {
            (Some(s), Some(e)) => s < e && e <= self.duration_seconds,
            (None, None) => true,
            _ => false,
        };
        self.duration_seconds > 0 && self.duration_seconds <= 6 * 3600 && fragment
    }

    /// The availability check is missing or older than [`CHECK_DAYS`].
    pub fn unchecked(&self, today: NaiveDate) -> bool {
        self.checked_on
            .is_none_or(|d| (today - d).num_days() > CHECK_DAYS)
    }
}
