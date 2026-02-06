//! Forum-specific error types.

use crate::types::{PostId, ThreadId};

/// Errors that can occur in forum operations.
#[derive(Debug, thiserror::Error)]
pub enum ForumError {
    /// The requested thread does not exist.
    #[error("thread not found: {0}")]
    ThreadNotFound(ThreadId),

    /// The requested post does not exist.
    #[error("post not found: {0}")]
    PostNotFound(PostId),

    /// The caller is not authorized to perform this action.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// The thread is locked and does not accept new posts.
    #[error("thread is locked: {0}")]
    Locked(ThreadId),

    /// A database error occurred.
    #[error("database error: {0}")]
    Database(#[from] ool_db::DbError),
}
