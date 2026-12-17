//! API errors. The JSON `error` code is a stable key the frontend maps to translations.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// Error returned by handlers.
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status.
    pub status: StatusCode,
    /// Stable error code.
    pub code: &'static str,
}

impl ApiError {
    /// Construct an error.
    pub const fn new(status: StatusCode, code: &'static str) -> Self {
        Self { status, code }
    }
    /// 400 with a specific code.
    pub const fn bad(code: &'static str) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code)
    }
    /// 401.
    pub const UNAUTHORIZED: Self = Self::new(StatusCode::UNAUTHORIZED, "unauthorized");
    /// 403.
    pub const FORBIDDEN: Self = Self::new(StatusCode::FORBIDDEN, "forbidden");
    /// 404.
    pub const NOT_FOUND: Self = Self::new(StatusCode::NOT_FOUND, "not_found");
    /// 423 - licence locked.
    pub const LOCKED: Self = Self::new(StatusCode::LOCKED, "licence_locked");
    /// 500.
    pub const INTERNAL: Self = Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal");
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.code }))).into_response()
    }
}

impl From<db::DbError> for ApiError {
    fn from(e: db::DbError) -> Self {
        tracing::error!(error = %e, "database error");
        ApiError::INTERNAL
    }
}

impl From<calendar::CalendarError> for ApiError {
    fn from(e: calendar::CalendarError) -> Self {
        ApiError::bad(e.code())
    }
}

impl From<db::SqlxError> for ApiError {
    fn from(e: db::SqlxError) -> Self {
        db::DbError::from(e).into()
    }
}

/// Handler result.
pub type ApiResult<T> = Result<T, ApiError>;
