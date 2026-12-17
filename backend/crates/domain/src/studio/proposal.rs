//! The AI's lesson proposal (step 3): phases, requirements, adaptations, provenance, pack scope.

use super::kinds::{ALL_KINDS, MATERIAL_KINDS};
use serde::{Deserialize, Serialize};

/// Curriculum requirement covered by the lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    /// Code from the podstawa programowa, when known.
    #[serde(default)]
    pub code: Option<String>,
    /// Requirement text.
    pub text: String,
}

/// One timed phase of the lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase {
    /// Name.
    pub name: String,
    /// Minutes.
    pub minutes: u16,
    /// What the teacher does.
    pub teacher: String,
    /// What students do.
    pub students: String,
    /// Materials used in this phase (kinds or descriptions).
    #[serde(default)]
    pub materials: Vec<String>,
}

/// Diagnosed need and the app's reaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adaptation {
    /// Need.
    pub need: String,
    /// Reaction.
    pub reaction: String,
}

/// Exercise idea in the proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseIdea {
    /// Kind (debate, role play, worksheet, ...).
    pub kind: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
}

/// Where an element comes from ("ai" for AI additions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// Element.
    pub item: String,
    /// Source title or "ai".
    pub source: String,
}

/// A text of the podstawa's reading lists a proposal works on (Phase 25 B3, 2026-12-12): its code
/// (a catalogue reading's or the list's), the act's text and whether the act makes it obligatory -
/// whole, so the studio and its documents show it without the class's lists. The model writes the
/// code alone; `pipeline::studio::design` fills in the rest from the class's lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "ReadingRepr")]
pub struct ProposalReading {
    /// Code, "dziady_iii", "L1.1".
    pub code: String,
    /// The item's text as the act prints it.
    pub text: String,
    /// The act makes its list obligatory.
    pub obligatory: bool,
}

/// A proposal's reading as the model writes it (a code) or as stored (whole).
#[derive(Deserialize)]
#[serde(untagged)]
enum ReadingRepr {
    Code(String),
    Whole {
        code: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        obligatory: bool,
    },
}

impl From<ReadingRepr> for ProposalReading {
    fn from(r: ReadingRepr) -> Self {
        match r {
            ReadingRepr::Code(code) => ProposalReading {
                code,
                text: String::new(),
                obligatory: false,
            },
            ReadingRepr::Whole {
                code,
                text,
                obligatory,
            } => ProposalReading {
                code,
                text,
                obligatory,
            },
        }
    }
}

/// The AI's lesson proposal (step 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    /// Lesson title.
    pub title: String,
    /// Learning intention.
    pub goal: String,
    /// Success criteria.
    pub success_criteria: Vec<String>,
    /// Curriculum requirements.
    #[serde(default)]
    pub requirements: Vec<Requirement>,
    /// Lesson form code.
    pub form: String,
    /// Why this form.
    #[serde(default)]
    pub form_reason: String,
    /// Timed phases (sum = duration, enforced in code).
    pub phases: Vec<Phase>,
    /// Adaptations from the diagnosis.
    #[serde(default)]
    pub adaptations: Vec<Adaptation>,
    /// Exercise ideas.
    #[serde(default)]
    pub exercises: Vec<ExerciseIdea>,
    /// References to culture and pop culture the lesson can use (Phase 16, the pilot teacher).
    #[serde(default)]
    pub culture_refs: Vec<String>,
    /// Phase 25 B3 (2026-12-12): the texts of the podstawa's reading lists the lesson works on,
    /// at most two - the model names their codes, the gateway adds the act's text and mark.
    #[serde(default)]
    pub readings: Vec<ProposalReading>,
    /// Optional animation script (text only - CR-03).
    #[serde(default)]
    pub animation_script: Option<String>,
    /// Materials to create.
    #[serde(default)]
    pub pack_scope: Vec<String>,
    /// Provenance of elements.
    #[serde(default)]
    pub provenance: Vec<Provenance>,
    /// Warnings, e.g. "the sources do not cover X".
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl Proposal {
    /// Minutes the pupils have for their own work: the phases between the first and the last one,
    /// or the longest phase of a lesson with one or two (2026-12-15: the worksheet's time).
    pub fn work_minutes(&self) -> u16 {
        match self.phases.as_slice() {
            [_, middle @ .., _] if !middle.is_empty() => middle.iter().map(|p| p.minutes).sum(),
            all => all.iter().map(|p| p.minutes).max().unwrap_or(0),
        }
    }

    /// Force phase minutes to sum to `duration` (scale, then fix rounding on the longest phase).
    pub fn fit_duration(&mut self, duration: u16) {
        let total: u32 = self.phases.iter().map(|p| u32::from(p.minutes)).sum();
        if self.phases.is_empty() || total == u32::from(duration) {
            return;
        }
        let total = total.max(1);
        for p in &mut self.phases {
            p.minutes =
                ((u32::from(p.minutes) * u32::from(duration) + total / 2) / total).max(1) as u16;
        }
        let sum: i32 = self.phases.iter().map(|p| i32::from(p.minutes)).sum();
        let diff = i32::from(duration) - sum;
        if let Some(longest) = self.phases.iter_mut().max_by_key(|p| p.minutes) {
            longest.minutes = (i32::from(longest.minutes) + diff).max(1) as u16;
        }
    }

    /// Keep only known material kinds (optional ones included when chosen), in display order; the
    /// default pack when the list is empty.
    pub fn normalise_scope(&mut self) {
        let wanted: Vec<&str> = ALL_KINDS
            .iter()
            .copied()
            .filter(|k| self.pack_scope.iter().any(|s| s == k))
            .collect();
        self.pack_scope = if wanted.is_empty() {
            MATERIAL_KINDS.iter().map(|s| s.to_string()).collect()
        } else {
            wanted.iter().map(|s| s.to_string()).collect()
        };
    }
}

#[cfg(test)]
#[path = "proposal_tests.rs"]
mod tests;
