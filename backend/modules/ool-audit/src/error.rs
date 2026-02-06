//! Audit module error types.

use ool_db::DbError;

/// Errors that can occur during audit operations.
#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    /// Failed to append an audit entry.
    #[error("failed to append audit entry: {0}")]
    AppendFailed(String),

    /// Failed to query audit entries.
    #[error("failed to query audit entries: {0}")]
    QueryFailed(String),

    /// An underlying database error.
    #[error(transparent)]
    Database(#[from] DbError),
}
