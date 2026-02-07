//! Community CRUD and membership route handlers.
//!
//! Provides endpoints to create communities, retrieve community details,
//! add members, and remove members. All mutating endpoints require
//! authentication via [`AuthUser`].

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use serde_json::{json, Value};
use uuid::Uuid;

use ool_domain::community::{CommunityId, NewCommunity};
use ool_domain::user::UserId;
use ool_social::error::SocialError;
use ool_social::handlers::{AddMemberRequest, CommunityResponse, CreateCommunityRequest};

use crate::extractors::AuthUser;
use crate::state::SharedState;

/// Convenience alias for handler error responses.
type ApiError = (StatusCode, Json<Value>);

/// Map a [`SocialError`] to the appropriate HTTP status code and JSON body.
fn social_error(e: SocialError) -> ApiError {
    let (status, msg) = match &e {
        SocialError::CommunityNotFound | SocialError::GroupNotFound => {
            (StatusCode::NOT_FOUND, e.to_string())
        }
        SocialError::AlreadyMember => (StatusCode::CONFLICT, e.to_string()),
        SocialError::NotMember => (StatusCode::NOT_FOUND, e.to_string()),
        SocialError::Unauthorized(_) => (StatusCode::FORBIDDEN, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Convert a domain [`Community`] into a [`CommunityResponse`] DTO.
fn community_to_response(c: ool_domain::community::Community) -> CommunityResponse {
    CommunityResponse {
        id: c.id.to_string(),
        name: c.name,
        description: c.description,
        owner_id: c.owner_id.to_string(),
        avatar_url: c.avatar_url,
        member_count: c.member_count,
        created_at: c.created_at.to_rfc3339(),
        updated_at: c.updated_at.to_rfc3339(),
    }
}

/// Build the `/communities` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/", post(create_community))
        .route("/{community_id}", get(get_community))
        .route("/{community_id}/members", post(add_member))
        .route(
            "/{community_id}/members/{user_id}",
            delete(remove_member),
        )
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /communities` — create a new community.
///
/// Requires authentication. The authenticated user becomes the community owner.
async fn create_community(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateCommunityRequest>,
) -> Result<(StatusCode, Json<CommunityResponse>), ApiError> {
    let new = NewCommunity {
        name: body.name,
        description: body.description,
    };

    let community = state
        .community
        .create(auth.user_id, &new)
        .await
        .map_err(social_error)?;

    Ok((StatusCode::CREATED, Json(community_to_response(community))))
}

/// `GET /communities/{community_id}` — retrieve a single community.
///
/// Returns 404 if the community does not exist.
async fn get_community(
    State(state): State<SharedState>,
    Path(community_id): Path<Uuid>,
) -> Result<Json<CommunityResponse>, ApiError> {
    let community = state
        .community
        .get(CommunityId(community_id))
        .await
        .map_err(social_error)?;

    Ok(Json(community_to_response(community)))
}

/// `POST /communities/{community_id}/members` — add a member.
///
/// Requires authentication. Adds the specified user to the community.
/// Returns 409 if the user is already a member.
async fn add_member(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(community_id): Path<Uuid>,
    Json(body): Json<AddMemberRequest>,
) -> Result<StatusCode, ApiError> {
    let user_id: Uuid = body.user_id.parse().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid user_id format"})),
        )
    })?;

    state
        .community
        .add_member(CommunityId(community_id), UserId(user_id))
        .await
        .map_err(social_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /communities/{community_id}/members/{user_id}` — remove a member.
///
/// Requires authentication. Removes the specified user from the community.
/// Returns 404 if the user is not a member.
async fn remove_member(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path((community_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .community
        .remove_member(CommunityId(community_id), UserId(user_id))
        .await
        .map_err(social_error)?;

    Ok(StatusCode::NO_CONTENT)
}
