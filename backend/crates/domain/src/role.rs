//! User roles. `SuperAdmin` is us (the vendor), the others belong to one school.

use serde::{Deserialize, Serialize};

/// Role of a user account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Vendor operator - not bound to a school and not subject to licence locks.
    SuperAdmin,
    /// School administrator - manages licences, teachers and the data exit export.
    SchoolAdmin,
    /// Teacher - creates programmes and packs.
    Teacher,
}

impl Role {
    /// Database / API representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::SuperAdmin => "super_admin",
            Role::SchoolAdmin => "school_admin",
            Role::Teacher => "teacher",
        }
    }

    /// Parse the database representation.
    pub fn parse(s: &str) -> Option<Role> {
        match s {
            "super_admin" => Some(Role::SuperAdmin),
            "school_admin" => Some(Role::SchoolAdmin),
            "teacher" => Some(Role::Teacher),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_roundtrips_through_string() {
        for r in [Role::SuperAdmin, Role::SchoolAdmin, Role::Teacher] {
            assert_eq!(Role::parse(r.as_str()), Some(r));
        }
    }

    #[test]
    fn test_role_parse_rejects_unknown() {
        assert_eq!(Role::parse("root"), None);
    }
}
