//! Grading (Phase 12, COMPLIANCE-REVIEW: CR-02) - no AI anywhere. the pilot teacher's rules: separate record
//! types (points, criterion levels, grades); missing data is a state, never 0 or 1; knowledge
//! separate from participation; no single national table - the school's own scale with continuous
//! thresholds and an explicit rounding rule, so a result like 44.7% never falls into a gap.

pub mod entry;
pub mod summary;

use serde::{Deserialize, Serialize};

/// One threshold: from `from` percent (inclusive) up to the next threshold (exclusive).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Threshold {
    /// Lower bound in percent.
    pub from: f64,
    /// Grade label, e.g. "dostateczny" or "3".
    pub label: String,
    /// Numeric value used for averages, e.g. 3.
    pub value: f64,
}

/// A school's scale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scale {
    /// Name, e.g. "WZO 2026/2027".
    pub name: String,
    /// none | one_decimal | integer - applied to the percentage before the lookup.
    pub rounding: String,
    /// Thresholds, ascending; the first starts at 0, the last runs up to 100 inclusive.
    pub thresholds: Vec<Threshold>,
}

impl Scale {
    /// 2-12 thresholds, first at 0, strictly increasing below 100, labels 1-20 characters,
    /// values 0-10, known rounding.
    pub fn valid(&self) -> bool {
        let t = &self.thresholds;
        !self.name.trim().is_empty()
            && self.name.chars().count() <= 60
            && matches!(self.rounding.as_str(), "none" | "one_decimal" | "integer")
            && (2..=12).contains(&t.len())
            && t.first().is_some_and(|f| f.from == 0.0)
            && t.windows(2).all(|w| w[0].from < w[1].from)
            && t.iter()
                .all(|x| x.from.is_finite() && (0.0..100.0).contains(&x.from))
            && t.iter()
                .all(|x| !x.label.trim().is_empty() && x.label.chars().count() <= 20)
            && t.iter()
                .all(|x| x.value.is_finite() && (0.0..=10.0).contains(&x.value))
    }

    /// Percentage after the rounding rule.
    pub fn round(&self, pct: f64) -> f64 {
        match self.rounding.as_str() {
            "integer" => pct.round(),
            "one_decimal" => (pct * 10.0).round() / 10.0,
            _ => pct,
        }
    }

    /// Threshold for a percentage (rounded first; clamped to 0-100).
    pub fn grade_for(&self, pct: f64) -> Option<&Threshold> {
        let p = self.round(pct.clamp(0.0, 100.0));
        self.thresholds.iter().rev().find(|t| t.from <= p)
    }

    /// Threshold by label (grades entered directly).
    pub fn by_label(&self, label: &str) -> Option<&Threshold> {
        self.thresholds.iter().find(|t| t.label == label)
    }
}

/// Starting points for the admin - examples only, never applied until the school saves a scale.
pub fn templates() -> Vec<Scale> {
    let t = |from: f64, label: &str, value: f64| Threshold {
        from,
        label: label.into(),
        value,
    };
    vec![
        Scale {
            name: "Przykład: progi procentowe 30/50/70/85/95".into(),
            rounding: "integer".into(),
            thresholds: vec![
                t(0.0, "niedostateczny", 1.0),
                t(30.0, "dopuszczający", 2.0),
                t(50.0, "dostateczny", 3.0),
                t(70.0, "dobry", 4.0),
                t(85.0, "bardzo dobry", 5.0),
                t(95.0, "celujący", 6.0),
            ],
        },
        Scale {
            name: "Przykład: progi procentowe 40/55/70/85/98".into(),
            rounding: "one_decimal".into(),
            thresholds: vec![
                t(0.0, "1", 1.0),
                t(40.0, "2", 2.0),
                t(55.0, "3", 3.0),
                t(70.0, "4", 4.0),
                t(85.0, "5", 5.0),
                t(98.0, "6", 6.0),
            ],
        },
    ]
}

#[cfg(test)]
mod tests;
