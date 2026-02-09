//! Authentication route handlers: register, login, and token refresh.
//!
//! None of these endpoints require an authenticated user (no `AuthUser` extractor).
//! They delegate to [`AuthService`] and map [`AuthError`] variants to appropriate
//! HTTP status codes.

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde_json::{Value, json};

use ool_auth::error::AuthError;
use ool_auth::handlers::{
    LoginRequest, LoginResponse, RefreshRequest, RegisterRequest, RegisterResponse,
};

use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

/// Map an [`AuthError`] to the appropriate HTTP status code and JSON body.
fn auth_error(e: AuthError) -> ApiError {
    let (status, msg) = match &e {
        AuthError::InvalidCredentials => (StatusCode::UNAUTHORIZED, e.to_string()),
        AuthError::EmailAlreadyExists => (StatusCode::CONFLICT, e.to_string()),
        AuthError::WeakPassword(_) => (StatusCode::BAD_REQUEST, e.to_string()),
        AuthError::TokenExpired | AuthError::TokenInvalid => {
            (StatusCode::UNAUTHORIZED, e.to_string())
        }
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/auth` router with register, login, and refresh routes.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh))
}

/// `POST /auth/register` — create a new user account.
///
/// Accepts an email and password, validates password strength, hashes the
/// password with Argon2id, and persists the new user. Returns the user ID
/// and email on success.
async fn register(
    State(state): State<SharedState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, ApiError> {
    let user = state
        .auth
        .register(&body.email, &body.password)
        .await
        .map_err(auth_error)?;

    Ok(Json(RegisterResponse {
        user_id: user.id.to_string(),
        email: user.email,
    }))
}

/// `POST /auth/login` — authenticate with email and password.
///
/// Returns a JWT access token, refresh token, and the access token
/// expiration timestamp (Unix epoch seconds).
async fn login(
    State(state): State<SharedState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let pair = state
        .auth
        .login(&body.email, &body.password)
        .await
        .map_err(auth_error)?;

    Ok(Json(LoginResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        expires_at: pair.access_expires_at,
    }))
}

/// `POST /auth/refresh` — exchange a refresh token for a new token pair.
///
/// The caller submits a valid, non-expired refresh token and receives a
/// fresh access + refresh token pair.
async fn refresh(
    State(state): State<SharedState>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let pair = state
        .auth
        .refresh_token(&body.refresh_token)
        .await
        .map_err(auth_error)?;

    Ok(Json(LoginResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        expires_at: pair.access_expires_at,
    }))
}
