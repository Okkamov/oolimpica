//! Application-level error type with HTTP status code mapping.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Unified application error type returned from HTTP handlers.
///
/// Each variant maps to a specific HTTP status code. The `Internal` variant
/// intentionally does NOT leak its message to the client (defense in depth).
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The requested resource was not found (404).
    #[error("not found: {0}")]
    NotFound(String),

    /// The request lacks valid authentication credentials (401).
    #[error("unauthorized")]
    Unauthorized,

    /// The request contains invalid or missing fields (422).
    #[error("validation: {0}")]
    Validation(String),

    /// A conflict with existing data (409).
    #[error("conflict: {0}")]
    Conflict(String),

    /// Access to the resource is forbidden (403).
    #[error("forbidden: {0}")]
    Forbidden(String),

    /// An unexpected internal error occurred (500).
    /// The inner message is logged but NOT returned to the client.
    #[error("internal: {0}")]
    Internal(String),
}

/// JSON error body returned to clients.
#[derive(Serialize)]
struct ErrorBody {
    error: String,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match &self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg.clone()),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "unauthorized".to_string(),
            ),
            AppError::Validation(msg) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_error",
                msg.clone(),
            ),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "conflict", msg.clone()),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, "forbidden", msg.clone()),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "an internal error occurred".to_string(),
            ),
        };

        if matches!(self, AppError::Internal(_)) {
            tracing::error!(error = %self, "internal server error");
        }

        let body = ErrorBody {
            error: error_type.to_string(),
            message,
        };

        (status, axum::Json(body)).into_response()
    }
}
