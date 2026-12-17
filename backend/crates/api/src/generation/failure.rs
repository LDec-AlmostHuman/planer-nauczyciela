//! Why a generation job failed (plan and studio jobs), as stable codes.

use super::client::GatewayError;

/// Why a job failed (stored as a stable code).
pub enum Failure {
    /// Gateway call failed.
    Gateway(GatewayError),
    /// Programme, class or outline missing.
    Missing,
    /// Database error.
    Db,
    /// Studio item or material locked by the teacher (Phase 09).
    Locked,
    /// Phase 22: the task waits for the teacher's own chat (`chat.rs`).
    Paste(Box<super::chat::Parked>),
    /// Phase 22: the pasted answer did not pass the task's checks - the reason.
    PasteInvalid(String),
}

impl Failure {
    /// Stable error code.
    pub fn code(&self) -> &'static str {
        match self {
            Failure::Gateway(g) => g.code(),
            Failure::Missing => "outline_missing",
            Failure::Db => "internal",
            Failure::Locked => "item_locked",
            Failure::Paste(_) => "chat_paste",
            Failure::PasteInvalid(_) => "paste_invalid",
        }
    }
}

impl From<db::SqlxError> for Failure {
    fn from(_: db::SqlxError) -> Self {
        Failure::Db
    }
}

impl From<db::DbError> for Failure {
    fn from(_: db::DbError) -> Self {
        Failure::Db
    }
}
