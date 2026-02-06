//! Error types for the feed module.

use ool_db::DbError;

/// Errors that can occur during feed operations.
#[derive(Debug, thiserror::Error)]
pub enum FeedError {
    /// The requested feed item was not found.
    #[error("feed item not found: {0}")]
    NotFound(String),

    /// The pagination cursor is malformed or out of range.
    #[error("invalid cursor: {0}")]
    InvalidCursor(String),

    /// An error propagated from the database layer.
    #[error("database error: {0}")]
    Database(#[from] DbError),
}
