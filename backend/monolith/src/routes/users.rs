//! User profile route handlers.
//!
//! Currently provides the authenticated user's identity from JWT claims.
//! Profile-update and public-profile lookup are stubbed as 501 Not Implemented
//! until the profile service is available.

use axum::{extract::Path, http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

fn not_implemented(msg: &str) -> ApiError {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({"error": msg})),
    )
}

/// Build the `/users` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/me", get(get_me).put(update_me))
        .route("/{user_id}", get(get_user_by_id))
}

/// `GET /users/me` — return the current user's identity from JWT claims.
///
/// Extracts user ID and roles directly from the validated JWT token,
/// without a database round-trip.
async fn get_me(auth: AuthUser) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({
        "user_id": auth.user_id.0.to_string(),
        "roles": auth.claims.roles,
    })))
}

/// `PUT /users/me` — update the current user's profile.
///
/// **Not yet implemented.** Returns 501 until the profile-update service is built.
async fn update_me(auth: AuthUser) -> Result<Json<Value>, ApiError> {
    let _ = auth;
    Err(not_implemented("profile update not yet implemented"))
}

/// `GET /users/{user_id}` — retrieve a public user profile.
///
/// **Not yet implemented.** Returns 501 until the public-profile service is built.
async fn get_user_by_id(Path(_user_id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Err(not_implemented("public user profile not yet implemented"))
}
