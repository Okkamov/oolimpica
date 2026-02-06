//! Support module error types.

use ool_db::DbError;

/// Errors that can occur during support ticket operations.
#[derive(Debug, thiserror::Error)]
pub enum SupportError {
    /// The requested ticket was not found.
    #[error("ticket not found: {0}")]
    TicketNotFound(String),

    /// The ticket has already been closed and cannot accept further mutations.
    #[error("ticket already closed: {0}")]
    AlreadyClosed(String),

    /// The caller is not authorized to perform this support action.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// An underlying database error.
    #[error(transparent)]
    Database(#[from] DbError),
}
