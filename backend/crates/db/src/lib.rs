//! Database access: pools, tenant transactions and one repository module per aggregate.
//!
//! Repository functions take `&mut PgConnection` so the caller decides the transaction scope
//! (tenant-scoped via [`tenant_tx`] or system-wide via [`system_tx`]).

pub mod adapt;
pub mod ai;
pub mod api_keys;
pub mod audit;
pub mod class_files;
pub mod class_year;
pub mod classes;
pub mod curriculum;
pub mod curriculum_updates;
pub mod grading;
pub mod grading_entries;
pub mod homework;
pub mod jobs;
pub mod lesson_plan;
pub mod lessons;
pub mod licences;
pub mod materials;
pub mod plan_chat;
pub mod pool;
pub mod programmes;
pub mod pupils;
pub mod roster;
pub mod schools;
pub mod sessions;
pub mod state;
pub mod studio;
pub mod users;

pub use pool::{Db, DbError, Tx, connect, migrate, system_tx, tenant_tx};
pub use sqlx::Error as SqlxError;
pub use sqlx::PgConnection;
