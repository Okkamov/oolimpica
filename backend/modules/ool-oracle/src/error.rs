//! Error types for the oracle module.

use ool_db::DbError;

/// Errors that can occur during oracle operations.
#[derive(Debug, thiserror::Error)]
pub enum OracleError {
    /// The requested oracle was not found.
    #[error("oracle not found: {0}")]
    NotFound(String),

    /// The oracle is not currently active.
    #[error("oracle is not active: {0}")]
    NotActive(String),

    /// The submitted message failed schema validation.
    #[error("schema validation failed: {0}")]
    SchemaValidationFailed(String),

    /// An oracle is already registered for this user/activity pair.
    #[error("oracle already registered: {0}")]
    AlreadyRegistered(String),

    /// The caller is not authorized to perform this operation.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// A database error occurred.
    #[error("database error: {0}")]
    Database(#[from] DbError),
}
