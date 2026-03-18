//! Activity module error types.

use ool_db::DbError;
use ool_domain::error::DomainError;

/// Errors originating from the activity module.
#[derive(Debug, thiserror::Error)]
pub enum ActivityError {
    /// The requested activity definition was not found.
    #[error("activity definition not found: {0}")]
    DefinitionNotFound(String),

    /// The requested activity instance was not found.
    #[error("activity instance not found: {0}")]
    InstanceNotFound(String),

    /// The definition is not in a valid state for the requested operation.
    #[error("invalid definition state: expected {expected}, found {actual}")]
    InvalidDefinitionState {
        /// The state required by the operation.
        expected: String,
        /// The actual state of the definition.
        actual: String,
    },

    /// An invalid activity instance state transition was attempted.
    #[error("invalid state transition from {from} to {to}")]
    InvalidStateTransition {
        /// The current state.
        from: String,
        /// The target state.
        to: String,
    },

    /// The caller's view of instance state does not match persisted state.
    #[error("instance state mismatch: expected {expected}, found {actual}")]
    InstanceStateMismatch {
        /// State provided by the caller.
        expected: String,
        /// State loaded from persistence.
        actual: String,
    },

    /// The definition must be published before instances can be created.
    #[error("definition must be published to create instances")]
    DefinitionNotPublished,

    /// A domain-level error occurred.
    #[error("domain error: {0}")]
    Domain(#[from] DomainError),

    /// A database error occurred.
    #[error("database error: {0}")]
    Database(#[from] DbError),
}
