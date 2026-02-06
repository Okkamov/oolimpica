//! IAM error types.

use ool_db::DbError;

/// Errors produced by the IAM module.
#[derive(Debug, thiserror::Error)]
pub enum IamError {
    /// The caller does not have permission to perform the action.
    #[error("access denied: {0}")]
    AccessDenied(String),

    /// The referenced policy was not found.
    #[error("policy not found")]
    PolicyNotFound,

    /// The policy definition is invalid.
    #[error("invalid policy: {0}")]
    InvalidPolicy(String),

    /// A database error occurred.
    #[error(transparent)]
    Database(#[from] DbError),
}
