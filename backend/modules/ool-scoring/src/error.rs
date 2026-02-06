//! Scoring module error types.

use ool_db::DbError;

/// Errors that can occur during scoring operations.
#[derive(Debug, thiserror::Error)]
pub enum ScoringError {
    /// No scoring parameters were configured.
    #[error("scoring configuration has no parameters")]
    NoParameters,

    /// A scoring parameter could not be evaluated against the event data.
    #[error("failed to evaluate parameter '{name}': {reason}")]
    ParameterEvaluation {
        /// Name of the parameter that failed.
        name: String,
        /// Why the evaluation failed.
        reason: String,
    },

    /// Score computation failed.
    #[error("score computation failed: {0}")]
    ComputationFailed(String),

    /// An underlying database error.
    #[error(transparent)]
    Database(#[from] DbError),
}
