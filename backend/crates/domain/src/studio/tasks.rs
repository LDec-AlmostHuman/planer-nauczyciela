//! Gateway task types of the studio (portal -> gateway) and the material shape check.

use super::design::{ClassProfile, DesignInput};
use super::materials::{Presentation, Quiz, Scenario, Vademecum, Worksheet};
use super::materials_more::{ExitTicket, Note, Spreadsheet, Test};
use super::materials_pack::{Adapted, Examples};
use super::proposal::Proposal;
use crate::generation::Usage;
use serde::{Deserialize, Serialize};

/// Class context sent to the gateway (codes, anonymous profile - no personal data).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioContext {
    /// Subject code.
    pub subject: String,
    /// Phase 21: the teacher's own name of the subject (PII-scrubbed); the prompts prefer it.
    #[serde(default)]
    pub subject_name: Option<String>,
    /// School type code.
    pub school_type: String,
    /// Grade.
    pub grade: u8,
    /// Qualification code.
    #[serde(default)]
    pub qualification: Option<String>,
    /// Graduating class.
    #[serde(default)]
    pub graduating: bool,
    /// Anonymous profile.
    #[serde(default)]
    pub profile: ClassProfile,
    /// The class's part of the podstawa (2026-11-10); empty when none is loaded.
    #[serde(default)]
    pub podstawa: Vec<crate::plan::curriculum::OfficialRequirement>,
    /// Phase 25: the document's official headings (see `ClassContext::podstawa_sections`).
    #[serde(default)]
    pub podstawa_sections: Vec<crate::plan::curriculum::Section>,
    /// Phase 25: codes the lesson works on - the requirements of its dział in the plan - which a
    /// narrowed list shows first; empty for a lesson outside a plan.
    #[serde(default)]
    pub podstawa_focus: Vec<String>,
    /// Phase 25: the codes the plan gives this very lesson - the prompt names them, so a small
    /// model does not walk the list from the top (Bielik 11B, 2026-12-11: eleven codes, I.1.1 to
    /// ZR I.1.4, for "Inwokacja", whose plan tags are I.1.4 and I.1.10).
    #[serde(default)]
    pub podstawa_lesson: Vec<String>,
    /// Phase 25 B3 (2026-12-12): the class's part of the podstawa's reading lists - the proposal
    /// suggests texts from them (`Proposal::readings`).
    #[serde(default)]
    pub podstawa_readings: Vec<crate::plan::readings::ReadingGroup>,
    /// Phase 25 B3: the reading the plan gives this lesson (a catalogue or a list code).
    #[serde(default)]
    pub lesson_reading: Option<String>,
    /// Phase 20: the teacher's own description of the class ("Profil lub zawód"), PII-scrubbed -
    /// it reached only the year plan, not the studio.
    #[serde(default)]
    pub class_note: Option<String>,
}

/// Source text given to the generator (PII-scrubbed, size-limited).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceText {
    /// Title.
    pub title: String,
    /// Text.
    pub text: String,
}

/// Proposal task: a first design, alternatives, or a tweak of an existing proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignTask {
    /// Class context.
    pub context: StudioContext,
    /// Teacher's request (PII-scrubbed notes).
    pub input: DesignInput,
    /// Sources.
    #[serde(default)]
    pub sources: Vec<SourceText>,
    /// Number of alternatives (1 = single proposal).
    pub variants: u8,
    /// Proposal to change, with the tweak kind and note.
    #[serde(default)]
    pub tweak: Option<Tweak>,
}

/// Quick tweak of a proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tweak {
    /// simpler | less | more_examples | more_guidance | change_exercise | custom
    pub kind: String,
    /// Teacher's own note.
    #[serde(default)]
    pub note: String,
    /// Proposal being tweaked.
    pub proposal: Proposal,
}

/// Phase 21: the questions the assistant asks before the first proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionsTask {
    /// Class context.
    pub context: StudioContext,
    /// Teacher's request (PII-scrubbed notes).
    pub input: DesignInput,
    /// Sources.
    #[serde(default)]
    pub sources: Vec<SourceText>,
}

/// Gateway response for a questions task: up to three short questions; none when the request
/// already says enough.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionsResult {
    /// The questions.
    pub questions: Vec<String>,
    /// Usage.
    pub usage: Usage,
}

/// Gateway response for a design task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignResult {
    /// One or more proposals.
    pub proposals: Vec<Proposal>,
    /// Usage.
    pub usage: Usage,
}

/// Material task: one material built from the approved proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialTask {
    /// Class context.
    pub context: StudioContext,
    /// Teacher's request.
    pub input: DesignInput,
    /// Approved proposal.
    pub proposal: Proposal,
    /// Sources.
    #[serde(default)]
    pub sources: Vec<SourceText>,
    /// Material kind.
    pub kind: String,
    /// Materials already generated (same data, and targets for `refs`).
    #[serde(default)]
    pub related: Vec<RelatedMaterial>,
    /// Phase 21: "Popraw" - the teacher's note and the version being corrected.
    #[serde(default)]
    pub revision: Option<Revision>,
}

/// Phase 21 (the user: approve / modify / regenerate): the next version of a material made
/// from the current one and the teacher's note.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Revision {
    /// What to change (PII-scrubbed).
    pub note: String,
    /// The current content.
    pub previous: serde_json::Value,
}

/// Gateway response for a material task (content validated against the kind's shape).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialResult {
    /// Content.
    pub content: serde_json::Value,
    /// Usage.
    pub usage: Usage,
}

/// Validate material content against its kind's shape.
pub fn validate_material(kind: &str, content: &serde_json::Value) -> Result<(), String> {
    let v = content.clone();
    let r = match kind {
        "scenario" => serde_json::from_value::<Scenario>(v).map(|_| ()),
        "presentation" => serde_json::from_value::<Presentation>(v).map(|_| ()),
        "worksheet" => serde_json::from_value::<Worksheet>(v).map(|_| ()),
        "vademecum" => serde_json::from_value::<Vademecum>(v).map(|_| ()),
        "quiz" => serde_json::from_value::<Quiz>(v).map(|_| ()),
        // Phase 21: the pupils' note, the test, the exit ticket and the spreadsheet.
        "note" => serde_json::from_value::<Note>(v).map(|_| ()),
        "test" => {
            return serde_json::from_value::<Test>(v)
                .map_err(|e| e.to_string())
                .and_then(|t| super::materials_check::test(&t));
        }
        "exit_ticket" => {
            return serde_json::from_value::<ExitTicket>(v)
                .map_err(|e| e.to_string())
                .and_then(|t| super::materials_check::exit_ticket(&t));
        }
        // Phase 22: the examples with a case study and the adapted version.
        "examples" => {
            return serde_json::from_value::<Examples>(v)
                .map_err(|e| e.to_string())
                .and_then(|e| super::materials_pack::check_examples(&e));
        }
        "adapted" => {
            return serde_json::from_value::<Adapted>(v)
                .map_err(|e| e.to_string())
                .and_then(|a| super::materials_pack::check_adapted(&a));
        }
        "spreadsheet" => {
            return serde_json::from_value::<Spreadsheet>(v)
                .map_err(|e| e.to_string())
                .and_then(|s| super::materials_check::spreadsheet(&s));
        }
        "animation" => {
            return serde_json::from_value::<super::animation::Animation>(v)
                .map_err(|e| e.to_string())
                .and_then(|a| super::animation::check(&a));
        }
        _ => return Err(format!("unknown material kind {kind}")),
    };
    r.map_err(|e| e.to_string())
}

/// A material already in the pack (context for consistency and refs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedMaterial {
    /// Kind.
    pub kind: String,
    /// Content.
    pub content: serde_json::Value,
}
