//! Calendar engine - pure, no IO.
//!
//! The teacher enters dates and lesson counts; this crate turns them into numbered teaching
//! periods (weeks W1..WN, or zjazdy Z1..ZN) with dated lesson slots. The LLM never counts
//! days - it only fills content into these slots (later phases).

pub mod defaults;
pub mod engine;
pub mod error;
pub mod holidays;
pub mod model;
pub mod years;

pub use defaults::{Defaults, defaults_for};
pub use engine::compute;
pub use error::CalendarError;
pub use model::*;
