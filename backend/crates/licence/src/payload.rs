//! Licence payload - what the vendor signs.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Current payload format version.
pub const PAYLOAD_VERSION: u8 = 1;

/// Kind of licence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenceKind {
    /// First day of school -> last day of school.
    SchoolYear,
    /// Summer extension (poprawki / new-year preparation) - full access.
    Summer,
}

/// Phase 24 E (Phase 20 revision 2, item 18; the user, 2026-12-11): who bought the licence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenceHolder {
    /// A school: its admin sees every class of the school.
    #[default]
    School,
    /// A teacher from their own budget: up to two users (e.g. a couple who both teach), each a
    /// teacher and an admin, each seeing only their own classes; the classes may be in several
    /// schools (the class's "Szkoła"). Same modules as a school.
    Teacher,
}

impl LicenceHolder {
    /// The usual number of users of a licence of this kind (0 = unlimited) - `portalctl issue`
    /// uses it when no number is given.
    pub fn default_max_teachers(self) -> u32 {
        match self {
            LicenceHolder::School => 0,
            LicenceHolder::Teacher => 2,
        }
    }
}

/// Signed licence content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicencePayload {
    /// Payload format version.
    pub v: u8,
    /// Unique licence id.
    pub licence_id: Uuid,
    /// Signing key id used to pick the public key.
    pub key_id: String,
    /// School (tenant) the licence is bound to.
    pub school_id: Uuid,
    /// School name, shown in the UI and on export watermarks.
    pub school_name: String,
    /// Licence kind.
    pub kind: LicenceKind,
    /// First valid day (inclusive).
    pub valid_from: NaiveDate,
    /// Last valid day (inclusive) - access locks the day after.
    pub valid_to: NaiveDate,
    /// Maximum number of teacher accounts (0 = unlimited); for a teacher licence, of all
    /// accounts (each one is a teacher).
    pub max_teachers: u32,
    /// Phase 24 E: who holds the licence. Codes issued before it have no such field and are
    /// school licences; the signature covers the code's own JSON, so they verify as before.
    #[serde(default)]
    pub holder: LicenceHolder,
    /// Issue time.
    pub issued_at: DateTime<Utc>,
}

impl LicencePayload {
    /// True when `day` falls inside the licence period.
    pub fn covers(&self, day: NaiveDate) -> bool {
        self.valid_from <= day && day <= self.valid_to
    }
}
