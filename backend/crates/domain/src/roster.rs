//! Class roster (Phase 12, COMPLIANCE-REVIEW: CR-01): names and needs of students, kept in the
//! school and never sent to AI. Only anonymous counts may be moved into the class profile.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Need codes (no diagnoses beyond what the teacher needs to plan).
pub const NEEDS: [&str; 8] = [
    "dyslexia",
    "adhd",
    "hearing",
    "vision",
    "gifted",
    "polish_l2",
    "health",
    "other",
];
/// Support levels.
pub const SUPPORT: [&str; 3] = ["none", "light", "strong"];

/// One student as the teacher enters it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudentInput {
    /// Name as the teacher writes it (max 60 characters).
    pub name: String,
    /// Need codes.
    #[serde(default)]
    pub needs: Vec<String>,
    /// none | light | strong
    #[serde(default = "none")]
    pub support: String,
    /// Has an IPET (individual programme).
    #[serde(default)]
    pub ipet: bool,
    /// Short note (max 300 characters).
    #[serde(default)]
    pub note: Option<String>,
}

fn none() -> String {
    "none".into()
}

impl StudentInput {
    /// Lengths and codes.
    pub fn valid(&self) -> bool {
        let name = self.name.trim();
        !name.is_empty()
            && name.chars().count() <= 60
            && self.needs.len() <= NEEDS.len()
            && self.needs.iter().all(|n| NEEDS.contains(&n.as_str()))
            && SUPPORT.contains(&self.support.as_str())
            && self
                .note
                .as_deref()
                .is_none_or(|n| n.chars().count() <= 300)
    }
}

/// Stored student.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Student {
    /// Id.
    pub id: Uuid,
    /// Entered data.
    #[serde(flatten)]
    pub input: StudentInput,
}

/// Count of one code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeCount {
    /// Code.
    pub code: String,
    /// Number of students.
    pub count: u32,
}

/// Anonymous counts the teacher may move into the class profile (no names, no notes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RosterCounts {
    /// Number of students.
    pub students_count: u32,
    /// Students per need.
    pub needs: Vec<CodeCount>,
    /// Students per support level (levels with students only, `none` left out).
    pub support: Vec<CodeCount>,
    /// Students with an IPET.
    pub ipet: u32,
}

/// Count needs, support levels and IPETs.
pub fn counts(students: &[Student]) -> RosterCounts {
    let count =
        |f: &dyn Fn(&StudentInput) -> bool| students.iter().filter(|s| f(&s.input)).count() as u32;
    let needs = NEEDS
        .iter()
        .map(|n| CodeCount {
            code: (*n).into(),
            count: count(&|s| s.needs.iter().any(|x| x == n)),
        })
        .filter(|c| c.count > 0)
        .collect();
    let support = SUPPORT[1..]
        .iter()
        .map(|l| CodeCount {
            code: (*l).into(),
            count: count(&|s| s.support == *l),
        })
        .filter(|c| c.count > 0)
        .collect();
    RosterCounts {
        students_count: students.len() as u32,
        needs,
        support,
        ipet: count(&|s| s.ipet),
    }
}
