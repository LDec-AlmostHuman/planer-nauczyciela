//! Calendar errors (codes are sent to the frontend).

use thiserror::Error;

/// Calendar input errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CalendarError {
    /// End before start, or a range longer than [`crate::engine::MAX_DAYS`].
    #[error("calendar_invalid_range")]
    InvalidRange,
    /// Unknown school year id.
    #[error("unknown_school_year")]
    UnknownSchoolYear,
    /// Pattern values out of bounds.
    #[error("calendar_invalid_pattern")]
    InvalidPattern,
}

impl CalendarError {
    /// Stable error code.
    pub fn code(&self) -> &'static str {
        match self {
            CalendarError::InvalidRange => "calendar_invalid_range",
            CalendarError::UnknownSchoolYear => "unknown_school_year",
            CalendarError::InvalidPattern => "calendar_invalid_pattern",
        }
    }
}
