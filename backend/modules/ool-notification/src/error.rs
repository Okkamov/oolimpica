//! Notification-specific error types.

use ool_db::DbError;

/// Errors originating from the notification module.
#[derive(Debug, thiserror::Error)]
pub enum NotificationError {
    /// The requested notification was not found.
    #[error("notification not found: {0}")]
    NotFound(String),

    /// Failed to deliver a notification through its channel.
    #[error("delivery failed: {0}")]
    DeliveryFailed(String),

    /// The notification channel is invalid or unsupported.
    #[error("invalid channel: {0}")]
    InvalidChannel(String),

    /// A database error occurred.
    #[error("database error: {0}")]
    Database(#[from] DbError),
}
