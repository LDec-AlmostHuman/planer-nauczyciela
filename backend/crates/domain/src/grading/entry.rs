//! Assessments and entries: validation and the computed result of one entry.

use super::Scale;
use serde::{Deserialize, Serialize};

/// Categories of assessment.
pub const CATEGORIES: [&str; 7] = [
    "sprawdzian",
    "kartkowka",
    "odpowiedz",
    "praca_domowa",
    "projekt",
    "aktywnosc",
    "inne",
];

/// What the teacher defines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssessmentInput {
    /// Title.
    pub title: String,
    /// Date.
    pub date: chrono::NaiveDate,
    /// Category code.
    pub category: String,
    /// knowledge | participation
    pub area: String,
    /// points | criterion | grade
    pub kind: String,
    /// Maximum points (`points`).
    #[serde(default)]
    pub max_points: Option<f64>,
    /// Described levels, lowest first (`criterion`).
    #[serde(default)]
    pub levels: Vec<String>,
    /// Weight 1-5.
    #[serde(default = "one")]
    pub weight: i32,
}

fn one() -> i32 {
    1
}

impl AssessmentInput {
    /// Required fields per kind.
    pub fn valid(&self) -> bool {
        let base = !self.title.trim().is_empty()
            && self.title.chars().count() <= 120
            && CATEGORIES.contains(&self.category.as_str())
            && matches!(self.area.as_str(), "knowledge" | "participation")
            && (1..=5).contains(&self.weight);
        base && match self.kind.as_str() {
            "points" => self
                .max_points
                .is_some_and(|m| m.is_finite() && m > 0.0 && m <= 1000.0),
            "criterion" => {
                (2..=10).contains(&self.levels.len())
                    && self
                        .levels
                        .iter()
                        .all(|l| !l.trim().is_empty() && l.chars().count() <= 200)
            }
            "grade" => true,
            _ => false,
        }
    }
}

/// One student's entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntryInput {
    /// Student.
    pub student_id: uuid::Uuid,
    /// value | not_graded | absent | not_applicable
    pub state: String,
    /// Points (`points`).
    #[serde(default)]
    pub points: Option<f64>,
    /// Level 1..n (`criterion`).
    #[serde(default)]
    pub level: Option<i32>,
    /// Grade label (`grade`).
    #[serde(default)]
    pub grade: Option<String>,
    /// Comment (max 200 characters).
    #[serde(default)]
    pub comment: Option<String>,
}

impl EntryInput {
    /// A value only with state `value`, and it must fit the assessment; missing data carries none.
    pub fn valid(&self, a: &AssessmentInput, scale: Option<&Scale>) -> bool {
        let comment = self
            .comment
            .as_deref()
            .is_none_or(|c| c.chars().count() <= 200);
        let value = match (self.state.as_str(), a.kind.as_str()) {
            ("value", "points") => {
                self.points
                    .is_some_and(|p| p.is_finite() && p >= 0.0 && Some(p) <= a.max_points)
                    && self.level.is_none()
                    && self.grade.is_none()
            }
            ("value", "criterion") => {
                self.level
                    .is_some_and(|l| l >= 1 && l as usize <= a.levels.len())
                    && self.points.is_none()
                    && self.grade.is_none()
            }
            ("value", "grade") => {
                self.grade
                    .as_deref()
                    .is_some_and(|g| scale.is_some_and(|s| s.by_label(g).is_some()))
                    && self.points.is_none()
                    && self.level.is_none()
            }
            ("not_graded" | "absent" | "not_applicable", _) => {
                self.points.is_none() && self.level.is_none() && self.grade.is_none()
            }
            _ => false,
        };
        comment && value
    }
}

/// Computed result of an entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Computed {
    /// Percentage (`points`), rounded by the scale's rule.
    pub percent: Option<f64>,
    /// Grade label (from the scale) or level description.
    pub result: Option<String>,
    /// Numeric grade value for averages (knowledge grades only).
    pub value: Option<f64>,
}

/// Result of one entry; missing data gives nothing.
pub fn compute(a: &AssessmentInput, e: &EntryInput, scale: Option<&Scale>) -> Computed {
    let none = Computed {
        percent: None,
        result: None,
        value: None,
    };
    if e.state != "value" {
        return none;
    }
    match a.kind.as_str() {
        "points" => {
            let (Some(p), Some(max)) = (e.points, a.max_points) else {
                return none;
            };
            let pct = p / max * 100.0;
            let pct = scale.map_or(pct, |s| s.round(pct));
            let t = scale.and_then(|s| s.grade_for(pct));
            Computed {
                percent: Some(pct),
                result: t.map(|t| t.label.clone()),
                value: t.map(|t| t.value),
            }
        }
        "criterion" => Computed {
            percent: None,
            result: e.level.and_then(|l| a.levels.get(l as usize - 1)).cloned(),
            value: None,
        },
        _ => {
            let t = e
                .grade
                .as_deref()
                .and_then(|g| scale.and_then(|s| s.by_label(g)));
            Computed {
                percent: None,
                result: t.map(|t| t.label.clone()),
                value: t.map(|t| t.value),
            }
        }
    }
}
