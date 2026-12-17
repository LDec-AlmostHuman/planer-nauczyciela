//! Core domain types shared by every backend crate. No IO here.

pub mod adapt;
pub mod class;
pub mod class_year;
pub mod generation;
pub mod grading;
pub mod homework;
pub mod lesson_suggest;
pub mod materials;
pub mod plan;
pub mod role;
pub mod roster;
pub mod rozklad_import;
pub mod rozklad_table;
pub mod rozklad_units;
pub mod studio;
pub mod typography;
pub mod user;

pub use class::{ClassData, ClassInput, ClassSummary};
pub use role::Role;
pub use user::{School, UI_LEVELS, User};
