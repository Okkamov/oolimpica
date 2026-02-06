//! Messaging module error types.

use ool_db::DbError;

/// Errors that can occur during messaging operations.
#[derive(Debug, thiserror::Error)]
pub enum MessagingError {
    /// The requested conversation was not found.
    #[error("conversation not found: {0}")]
    ConversationNotFound(String),

    /// The user is not a participant of the conversation.
    #[error("user is not a participant of conversation {0}")]
    NotParticipant(String),

    /// The message body exceeds the maximum allowed length.
    #[error("message too long: {length} bytes exceeds maximum of {max} bytes")]
    MessageTooLong {
        /// Actual length of the message body.
        length: usize,
        /// Maximum allowed length.
        max: usize,
    },

    /// An underlying database error.
    #[error(transparent)]
    Database(#[from] DbError),
}
