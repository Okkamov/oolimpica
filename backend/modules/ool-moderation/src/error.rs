//! Moderation module error types.

use ool_db::DbError;

/// Errors that can occur during moderation operations.
#[derive(Debug, thiserror::Error)]
pub enum ModerationError {
    /// The requested content report was not found.
    #[error("report not found: {0}")]
    ReportNotFound(String),

    /// The report has already been resolved (or dismissed/escalated) and
    /// cannot accept further actions.
    #[error("report already resolved: {0}")]
    AlreadyResolved(String),

    /// The caller is not authorized to perform this moderation action.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// The requested action is invalid for the current report state or tier.
    #[error("invalid action: {0}")]
    InvalidAction(String),

    /// An underlying database error.
    #[error(transparent)]
    Database(#[from] DbError),
}
