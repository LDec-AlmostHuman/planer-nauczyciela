//! Generation pipeline (gateway side only): prompts, provider call, parsing and repair.
//! The portal never links this crate, so prompts do not ship to on-prem installs.

pub mod homework;
pub mod lesson;
pub mod lesson_steps;
pub mod lessons;
pub mod lessons_chat;
pub mod lessons_parts;
pub mod lessons_run;
pub mod materials;
pub mod outline;
mod prompts;
mod prompts_chat;
mod prompts_podstawa;
mod prompts_readings;
pub mod pupil_report;
pub mod requirements_map;
pub mod requirements_run;
pub mod schemas;
pub mod studio;

pub use lesson::run_lesson;
pub use lessons_chat::run_lessons_chat;
pub use lessons_run::run_lessons;
pub use materials::run_materials;
pub use outline::{assign_ranges, rescale, run_outline};
pub use requirements_run::{run_requirements, run_requirements_chat};

use thiserror::Error;

/// Pipeline errors.
#[derive(Debug, Error)]
pub enum PipelineError {
    /// Provider failed.
    #[error(transparent)]
    Llm(#[from] llm::LlmError),
    /// Model output could not be used after retries.
    #[error("invalid model output: {0}")]
    Invalid(String),
    /// Phase 20 (the pilot teacher's quick changes did nothing): asked to change a proposal, the model gave
    /// it back unchanged on every attempt.
    #[error("the model returned the proposal unchanged")]
    Unchanged,
}

/// Attempts per task (first try + retries).
pub const ATTEMPTS: u32 = 3;
