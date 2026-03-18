//! JWT token encoding and decoding.

use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use ool_domain::user::{SystemRole, UserId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AuthError;

/// Configuration for JWT token generation.
#[derive(Debug, Clone)]
pub struct JwtConfig {
    /// Secret key for HMAC-SHA256 signing.
    pub secret: String,
    /// Access token time-to-live in seconds (default: 900 = 15min).
    pub access_ttl_secs: i64,
    /// Refresh token time-to-live in seconds (default: 604800 = 7 days).
    pub refresh_ttl_secs: i64,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: "default-dev-secret-change-in-production".to_string(),
            access_ttl_secs: 900,
            refresh_ttl_secs: 604_800,
        }
    }
}

/// JWT claims payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (user ID).
    pub sub: String,
    /// User's system roles.
    pub roles: Vec<SystemRole>,
    /// Expiration time (Unix timestamp).
    pub exp: i64,
    /// JWT ID (unique per token).
    pub jti: String,
    /// Issued at (Unix timestamp).
    pub iat: i64,
    /// Token type: "access" or "refresh".
    pub token_type: String,
}

/// A pair of access + refresh tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_at: i64,
    pub refresh_token_jti: Uuid,
}

/// Encode an access token for the given user.
pub fn encode_access_token(
    user_id: UserId,
    roles: &[SystemRole],
    config: &JwtConfig,
) -> Result<(String, i64), AuthError> {
    let now = Utc::now();
    let exp = now + Duration::seconds(config.access_ttl_secs);

    let claims = Claims {
        sub: user_id.to_string(),
        roles: roles.to_vec(),
        exp: exp.timestamp(),
        jti: Uuid::now_v7().to_string(),
        iat: now.timestamp(),
        token_type: "access".to_string(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .map_err(|_| AuthError::TokenInvalid)?;

    Ok((token, exp.timestamp()))
}

/// Encode a refresh token for the given user.
pub fn encode_refresh_token(
    user_id: UserId,
    config: &JwtConfig,
) -> Result<(String, Uuid, i64), AuthError> {
    let now = Utc::now();
    let exp = now + Duration::seconds(config.refresh_ttl_secs);
    let jti = Uuid::now_v7();

    let claims = Claims {
        sub: user_id.to_string(),
        roles: vec![],
        exp: exp.timestamp(),
        jti: jti.to_string(),
        iat: now.timestamp(),
        token_type: "refresh".to_string(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .map_err(|_| AuthError::TokenInvalid)?;

    Ok((token, jti, exp.timestamp()))
}

/// Decode and validate a JWT token, returning its claims.
pub fn decode_token(token: &str, config: &JwtConfig) -> Result<Claims, AuthError> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
        _ => AuthError::TokenInvalid,
    })?;

    Ok(token_data.claims)
}
