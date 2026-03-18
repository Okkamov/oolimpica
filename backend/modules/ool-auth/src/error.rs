//! Auth-specific error types.

use ool_db::DbError;

/// Errors originating from the authentication module.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    /// The provided credentials (email/password) are invalid.
    #[error("invalid credentials")]
    InvalidCredentials,

    /// The email is already registered.
    #[error("email already exists")]
    EmailAlreadyExists,

    /// The requested user profile does not exist.
    #[error("user not found")]
    UserNotFound,

    /// The user's email has not been verified yet.
    #[error("email not verified")]
    EmailNotVerified,

    /// The password does not meet strength requirements.
    #[error("weak password: {0}")]
    WeakPassword(String),

    /// TOTP verification failed.
    #[error("TOTP verification failed")]
    TotpFailed,

    /// Too many failed TOTP attempts.
    #[error("TOTP rate limited")]
    TotpRateLimited,

    /// The JWT token has expired.
    #[error("token expired")]
    TokenExpired,

    /// The JWT token is invalid or tampered with.
    #[error("token invalid")]
    TokenInvalid,

    /// A database error occurred.
    #[error("database error: {0}")]
    Database(#[from] DbError),
}
