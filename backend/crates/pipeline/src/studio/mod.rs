//! Lesson studio tasks (gateway side): proposal (single, alternatives, tweak), materials, and
//! (Phase 09) single items and the pack review.

mod codes;
mod design;
mod fit;
mod item;
mod leaked;
mod material;
mod note;
mod note_parts;
mod pack;
mod prompts;
mod prompts_item;
mod prompts_material;
mod questions;
mod repair;
mod review;
pub mod schemas;
mod twins;
mod version;
mod worksheet;

pub use design::run_design;
pub use item::run_item;
pub use material::run_material;
pub use pack::{chat_text, pack_request};
pub use questions::{MAX_QUESTIONS, run_questions};
pub use review::run_review;
pub use version::{run_version, tasks_pack, version_pack};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_budget;
#[cfg(test)]
mod tests_chat;
#[cfg(test)]
mod tests_counts;
#[cfg(test)]
mod tests_pilot27;
#[cfg(test)]
mod tests_live;
