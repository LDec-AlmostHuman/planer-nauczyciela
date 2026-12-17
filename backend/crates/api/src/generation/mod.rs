//! Generation on the portal side: PII guard, class context, gateway client and the job worker.
//! Prompts are not here - the gateway owns them.

pub mod chat;
pub mod client;
pub mod context;
mod failure;
pub mod pii;
pub mod stages;
pub mod studio;
pub mod studio_context;
pub mod studio_item;
pub mod studio_questions;
pub mod version;
pub mod worker;
