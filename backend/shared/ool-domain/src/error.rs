//! Domain-level error types shared across all modules.

use thiserror::Error;

/// Errors originating from domain logic (not infrastructure).
#[derive(Debug, Error)]
pub enum DomainError {
    /// An entity was not found.
    #[error("not found: {entity} with id {id}")]
    NotFound { entity: String, id: String },

    /// A uniqueness constraint was violated.
    #[error("conflict: {0}")]
    Conflict(String),

    /// An invalid state transition was attempted.
    #[error("invalid state transition from {from} to {to}")]
    InvalidStateTransition { from: String, to: String },

    /// Input validation failed.
    #[error("validation error: {0}")]
    Validation(String),

    /// Authorization was denied.
    #[error("access denied: {0}")]
    AccessDenied(String),

    /// A generic domain invariant was violated.
    #[error("invariant violation: {0}")]
    Invariant(String),
}
