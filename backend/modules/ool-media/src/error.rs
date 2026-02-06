//! Error types for the media module.

use ool_db::DbError;

/// Errors that can occur during media operations.
#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    /// The requested media asset was not found.
    #[error("media asset not found: {0}")]
    NotFound(String),

    /// The uploaded file has an unsupported MIME type.
    #[error("unsupported media format: {0}")]
    UnsupportedFormat(String),

    /// The uploaded file exceeds the maximum allowed size.
    #[error("file too large: {size_bytes} bytes (max {max_bytes})")]
    FileTooLarge {
        /// Actual size of the uploaded file.
        size_bytes: u64,
        /// Maximum allowed size.
        max_bytes: u64,
    },

    /// A processing pipeline step failed.
    #[error("media processing failed: {0}")]
    ProcessingFailed(String),

    /// An error propagated from the database layer.
    #[error("database error: {0}")]
    Database(#[from] DbError),
}
