//! Error types for the tracking module.

use ool_db::DbError;

/// Errors that can occur during tracking operations.
#[derive(Debug, thiserror::Error)]
pub enum TrackingError {
    /// A tracking point has invalid field values (e.g. lat out of range).
    #[error("invalid tracking point: {0}")]
    InvalidPoint(String),

    /// The requested tracking session was not found.
    #[error("tracking session not found: {0}")]
    SessionNotFound(String),

    /// The session has already been completed and cannot accept more data.
    #[error("session already completed: {0}")]
    SessionAlreadyCompleted(String),

    /// A batch of tracking points failed validation.
    #[error("invalid batch: {0}")]
    InvalidBatch(String),

    /// An error propagated from the database layer.
    #[error("database error: {0}")]
    Database(#[from] DbError),

    /// An internal/unexpected error.
    #[error("internal error: {0}")]
    Internal(String),
}
