//! User profile route handlers.
//!
//! Provides authenticated and public user profile endpoints.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use ool_auth::error::AuthError;
use ool_domain::user::UserId;

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

fn auth_error(e: AuthError) -> ApiError {
    let status = match e {
        AuthError::UserNotFound => StatusCode::NOT_FOUND,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({"error": e.to_string()})))
}

#[derive(Debug, Deserialize)]
struct UpdateMeRequest {
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    bio: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
}

#[derive(Debug, Serialize)]
struct UserProfileResponse {
    id: String,
    email: String,
    #[serde(rename = "displayName")]
    display_name: String,
    bio: Option<String>,
    #[serde(rename = "avatarUrl")]
    avatar_url: Option<String>,
    created_at: String,
}

#[derive(Debug, Serialize)]
struct PublicUserProfileResponse {
    id: String,
    #[serde(rename = "displayName")]
    display_name: String,
    bio: Option<String>,
    #[serde(rename = "avatarUrl")]
    avatar_url: Option<String>,
}

fn user_profile_response(user: ool_domain::user::User) -> UserProfileResponse {
    UserProfileResponse {
        id: user.id.to_string(),
        email: user.email,
        display_name: user.display_name,
        bio: user.bio,
        avatar_url: user.avatar_url,
        created_at: user.created_at.to_rfc3339(),
    }
}

fn public_user_profile_response(user: ool_domain::user::User) -> PublicUserProfileResponse {
    PublicUserProfileResponse {
        id: user.id.to_string(),
        display_name: user.display_name,
        bio: user.bio,
        avatar_url: user.avatar_url,
    }
}

/// Build the `/users` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/me", get(get_me).put(update_me))
        .route("/{user_id}", get(get_user_by_id))
}

/// `GET /users/me` — return the current user's profile.
async fn get_me(
    auth: AuthUser,
    State(state): State<SharedState>,
) -> Result<Json<UserProfileResponse>, ApiError> {
    let user = state
        .auth
        .get_user(auth.user_id)
        .await
        .map_err(auth_error)?;
    Ok(Json(user_profile_response(user)))
}

/// `PUT /users/me` — update the current user's profile.
async fn update_me(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<UpdateMeRequest>,
) -> Result<Json<UserProfileResponse>, ApiError> {
    let user = state
        .auth
        .update_user_profile(auth.user_id, body.display_name, body.bio, body.avatar_url)
        .await
        .map_err(auth_error)?;
    Ok(Json(user_profile_response(user)))
}

/// `GET /users/{user_id}` — retrieve a public user profile.
async fn get_user_by_id(
    State(state): State<SharedState>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<PublicUserProfileResponse>, ApiError> {
    let user = state
        .auth
        .get_user(UserId(user_id))
        .await
        .map_err(auth_error)?;
    Ok(Json(public_user_profile_response(user)))
}
