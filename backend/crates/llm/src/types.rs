//! Request/response types shared by all providers.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Model tier (R04 routing: strongest model for the outline, mid-tier for lessons, cheap for bulk).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Year outline, tests.
    Outline,
    /// Lesson plans.
    Lessons,
    /// Bulk materials, checks.
    Bulk,
}

impl Tier {
    /// Index into `ProviderConfig::models`.
    pub fn idx(self) -> usize {
        match self {
            Tier::Outline => 0,
            Tier::Lessons => 1,
            Tier::Bulk => 2,
        }
    }
}

/// What the caller expects back - used only by the mock provider to produce valid content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hint {
    /// Year outline with `total` lessons.
    Outline {
        /// Total lesson slots.
        total: u32,
    },
    /// `count` lessons for one unit.
    Lessons {
        /// Number of lessons.
        count: u32,
        /// Unit title (used in placeholder topics).
        unit_title: String,
        /// Podstawa codes to tag the lessons with, in turn (empty: free tags).
        codes: Vec<String>,
        /// Number of the first lesson within the unit (parts of a unit, 2026-11-10).
        first: u32,
    },
    /// One lesson for a new topic (Phase 16).
    Lesson {
        /// The teacher's new topic.
        topic: String,
        /// Podstawa codes (empty: a free tag).
        codes: Vec<String>,
    },
    /// Does a unit develop one podstawa requirement - step 1 of the requirements map (2026-11-10).
    RequirementsJudge {
        /// Number of the requirement in the class's list.
        requirement: u32,
    },
    /// Does a unit develop anything of one area of a long podstawa list - asked before its
    /// requirements (Phase 25 step 10, 2026-12-12).
    AreaJudge {
        /// Number of the area in the class's list.
        area: u32,
    },
    /// Podstawa requirements matched to one lesson of a unit (2026-11-10).
    RequirementsMap {
        /// Number of the lesson within the unit.
        lesson: u32,
        /// Requirement texts the answer may use.
        choices: Vec<String>,
    },
    /// Materials for one unit.
    Materials {
        /// Unit title.
        unit_title: String,
    },
    /// Studio lesson proposal(s).
    StudioDesign {
        /// Topic.
        topic: String,
        /// Lesson minutes.
        duration: u16,
        /// Number of alternatives.
        variants: u8,
        /// Phase 20: the quick change being made (`simpler`, `more_examples`, ...), if any - the
        /// mock applies it, so tests see a changed proposal.
        tweak: Option<String>,
    },
    /// One studio material.
    StudioMaterial {
        /// Topic.
        topic: String,
        /// Material kind.
        kind: String,
    },
    /// One item of a studio material.
    StudioItem {
        /// Material kind.
        kind: String,
        /// Phase 27: the item is made into two.
        split: bool,
    },
    /// Phase 27: one choice question of a quiz written again.
    StudioChoice,
    /// 2026-12-15: a question of group B that repeated group A's, written again.
    StudioTwin {
        /// A choice question (the answers in the shape of `StudioChoice`).
        choice: bool,
    },
    /// Review of a studio pack.
    StudioReview,
    /// Phase 21: questions before the first proposal.
    StudioQuestions {
        /// Topic.
        topic: String,
        /// Length of the teacher's notes - the mock asks nothing after a long description, so
        /// tests can take the path without questions.
        notes: usize,
    },
    /// Phase 23 Stage 3 (A3): one material of a lesson reworked for one pupil.
    StudioVersion {
        /// Material kind.
        kind: String,
        /// The class's material (its content).
        source: serde_json::Value,
        /// The pupil's zalecenia (codes).
        needs: Vec<String>,
    },
    /// Phase 23 Stage 3 (A4): the summary of how one pupil learns.
    PupilReport {
        /// Lessons recorded.
        lessons: usize,
        /// The part with the most time (its Polish name).
        top: Option<String>,
        /// The pupil's zalecenia (codes).
        needs: Vec<String>,
    },
    /// Phase 23 Stage 2 (H5): the draft of a handed-in work's descriptive grade.
    HomeworkGrade {
        /// Per task: number, points for it, whether the pupil answered, the automatic check.
        tasks: Vec<(u16, u16, bool, Option<bool>)>,
    },
}

/// One completion request. The response must be a single JSON object matching `schema`.
#[derive(Debug, Clone)]
pub struct Request {
    /// Tier selects the model.
    pub tier: Tier,
    /// System prompt.
    pub system: String,
    /// User message.
    pub user: String,
    /// JSON schema of the expected object.
    pub schema: serde_json::Value,
    /// Output token cap.
    pub max_tokens: u32,
    /// Hint for the mock provider.
    pub hint: Hint,
}

/// Completion result.
#[derive(Debug, Clone)]
pub struct Completion {
    /// Raw text (expected to be JSON).
    pub text: String,
    /// Input tokens billed.
    pub input_tokens: u64,
    /// Output tokens billed.
    pub output_tokens: u64,
    /// Model that answered.
    pub model: String,
}

/// Provider errors.
#[derive(Debug, Error)]
pub enum LlmError {
    /// Network/transport error.
    #[error("http: {0}")]
    Http(String),
    /// The request did not reach the server (connection refused or closed before it was sent) -
    /// nothing was generated, so it is safe to send again (2026-11-10, see `Provider::complete`).
    #[error("send: {0}")]
    Send(String),
    /// Non-2xx status.
    #[error("status {0}: {1}")]
    Status(u16, String),
    /// Unexpected response shape or refusal.
    #[error("bad response: {0}")]
    BadResponse(String),
    /// Invalid configuration.
    #[error("config: {0}")]
    Config(String),
    /// Phase 21: the provider's rate limit - try again after this many seconds.
    #[error("rate limited, retry after {0} s")]
    RateLimited(u64),
    /// Phase 21: no credit left, the spend cap or the plan's window is used up (`credit` |
    /// `spend_limit`) - the teacher has to top up, or wait for the limit to reset.
    #[error("quota: {0}")]
    Quota(String),
    /// Phase 21: the provider rejected the API key (401/403).
    #[error("api key rejected")]
    KeyRejected,
    /// Phase 22: `Provider::Capture` recorded the request for the teacher's chat - nothing was
    /// generated, and nothing is wrong.
    #[error("prompt captured for the chat")]
    Captured,
}

impl From<reqwest::Error> for LlmError {
    fn from(e: reqwest::Error) -> Self {
        if (e.is_connect() || e.is_request()) && !e.is_timeout() {
            LlmError::Send(e.to_string())
        } else {
            LlmError::Http(e.to_string())
        }
    }
}
