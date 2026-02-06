//! IR-specific error types.

use thiserror::Error;

/// Errors that can occur during IR compilation, validation, or evaluation.
#[derive(Debug, Error)]
pub enum IrError {
    /// The stack machine attempted to pop from an empty stack.
    #[error("stack underflow: attempted to pop from an empty stack")]
    StackUnderflow,

    /// The stack grew beyond implementation limits.
    #[error("stack overflow: stack exceeded maximum depth")]
    StackOverflow,

    /// Division by zero encountered during evaluation.
    #[error("division by zero")]
    DivisionByZero,

    /// An unrecognized or unsupported instruction was encountered.
    #[error("invalid instruction: {0}")]
    InvalidInstruction(String),

    /// The program exceeded the maximum allowed instruction count.
    #[error("too many instructions: {count} exceeds maximum of {max}")]
    TooManyInstructions { count: usize, max: usize },

    /// IR validation failed with one or more issues.
    #[error("validation failed: {}", .0.join("; "))]
    ValidationFailed(Vec<String>),

    /// Compilation from wizard answers or DSL failed.
    #[error("compilation failed: {0}")]
    CompilationFailed(String),
}
