//! TOTP (Time-based One-Time Password) management.

use crate::error::AuthError;
use totp_rs::{Algorithm, Secret, TOTP};

/// Generate a new TOTP secret and the corresponding otpauth URI.
///
/// Returns `(base32_secret, otpauth_uri)`.
pub fn generate_totp_secret(email: &str) -> Result<(String, String), AuthError> {
    let secret = Secret::generate_secret();
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret.to_bytes().map_err(|_| AuthError::TotpFailed)?,
        Some("Oolimpica".to_string()),
        email.to_string(),
    )
    .map_err(|_| AuthError::TotpFailed)?;

    let uri = totp.get_url();
    let secret_b32 = secret.to_encoded().to_string();

    Ok((secret_b32, uri))
}

/// Verify a TOTP code against a base32-encoded secret.
pub fn verify_totp_code(secret_b32: &str, code: &str) -> Result<bool, AuthError> {
    let secret = Secret::Encoded(secret_b32.to_string())
        .to_bytes()
        .map_err(|_| AuthError::TotpFailed)?;

    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret,
        Some("Oolimpica".to_string()),
        String::new(),
    )
    .map_err(|_| AuthError::TotpFailed)?;

    let is_valid = totp
        .check_current(code)
        .map_err(|_| AuthError::TotpFailed)?;

    Ok(is_valid)
}
