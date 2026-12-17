//! Lesson studio (Phase 08): one lesson designed from a topic, class profile and sources, then a
//! coherent pack of materials. Prompts live in the gateway (`pipeline`), not here.
//! Phase 09 adds item addressing, impacts of edits and pre-share checks.

pub mod animation;
pub mod asks;
pub mod chat;
pub mod checks;
mod checks_calc;
mod checks_items;
mod checks_pack;
mod checks_quiz;
mod checks_sheet;
pub mod choice;
pub mod design;
pub mod groups;
pub mod impact;
pub mod items;
pub mod kinds;
pub mod materials;
pub mod materials_check;
pub mod materials_more;
pub mod materials_pack;
pub mod proposal;
pub mod pupil;
pub mod styles;
pub mod tasks;
pub mod tasks_item;
pub mod taxonomy;
pub mod video;

pub use design::*;
pub use impact::{Impact, ItemRef};
pub use kinds::{ALL_KINDS, KINDS, Kind, MATERIAL_KINDS, OPTIONAL_KINDS, kind_of};
pub use materials::*;
pub use materials_more::*;
pub use materials_pack::{Adapted, CaseQuestion, CaseStudy, CheckQuestion, Example, Examples};
pub use proposal::*;
pub use tasks::*;
pub use tasks_item::*;
