//! School and user entities as returned by the API (no secrets).

use crate::Role;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

/// A school (tenant).
#[derive(Debug, Clone, Serialize)]
pub struct School {
    /// Tenant id.
    pub id: Uuid,
    /// Display name.
    pub name: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}

/// A user account without password data.
#[derive(Debug, Clone, Serialize)]
pub struct User {
    /// User id.
    pub id: Uuid,
    /// School the user belongs to; `None` for super admins.
    pub school_id: Option<Uuid>,
    /// Login e-mail (lowercase).
    pub email: String,
    /// Display name.
    pub full_name: String,
    /// Role.
    pub role: Role,
    /// When true, the user must change the password on next login.
    pub must_change_password: bool,
    /// Phase 21: how much of the studio the user sees - `simple` | `standard` | `advanced`.
    pub ui_level: String,
    /// Phase 21 (the pilot teacher: "wybierz wzór"): the wzór of each material last chosen - the default for
    /// the next lesson.
    pub material_styles: crate::studio::styles::Styles,
}

/// Phase 21: the interface levels, simplest first.
pub const UI_LEVELS: [&str; 3] = ["simple", "standard", "advanced"];
