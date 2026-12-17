//! Gateway task types of Phase 09: regenerate a single item, review the whole pack.

use super::design::DesignInput;
use super::proposal::Proposal;
use super::tasks::{RelatedMaterial, SourceText, StudioContext, validate_material};
use crate::generation::Usage;
use serde::{Deserialize, Serialize};

/// Single-item task: regenerate one item of a material (Phase 09).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemTask {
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
    /// Whole material (context for the item).
    pub material: serde_json::Value,
    /// JSON pointer of the item.
    pub path: String,
    /// What to change (teacher's note or the consequence of another edit).
    #[serde(default)]
    pub instruction: String,
    /// Phase 27 (the pilot teacher's test 3, splitting a slide): make two items of this one.
    #[serde(default)]
    pub split: bool,
}

/// Gateway response for an item task (validated by replacing the item in the material).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemResult {
    /// New item.
    pub item: serde_json::Value,
    /// Phase 27: the second item of a split one, placed right after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<serde_json::Value>,
    /// Usage.
    pub usage: Usage,
}

/// AI review of the whole pack.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewTask {
    /// Class context.
    pub context: StudioContext,
    /// Teacher's request.
    pub input: DesignInput,
    /// Proposal.
    pub proposal: Proposal,
    /// Materials as (kind, content).
    pub materials: Vec<RelatedMaterial>,
}

/// One issue found by the review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewIssue {
    /// Material kind (when the issue is about one material).
    #[serde(default)]
    pub kind: Option<String>,
    /// Item pointer.
    #[serde(default)]
    pub path: Option<String>,
    /// error | warning | suggestion
    pub severity: String,
    /// What is wrong and how to improve it.
    pub message: String,
}

/// Gateway response for a review.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewResult {
    /// Issues.
    pub issues: Vec<ReviewIssue>,
    /// Usage.
    pub usage: Usage,
}

/// Validate a regenerated item: it must fit the kind's shape in place of the old one.
pub fn validate_item(
    kind: &str,
    material: &serde_json::Value,
    path: &str,
    item: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let mut out = material.clone();
    let slot = out
        .pointer_mut(path)
        .ok_or_else(|| format!("no item at {path}"))?;
    *slot = item.clone();
    validate_material(kind, &out)?;
    Ok(out)
}
