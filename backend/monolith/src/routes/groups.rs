//! Group hierarchy route handlers.
//!
//! Provides endpoints to create groups, retrieve group details, manage
//! parent-child relationships, and query ancestor/descendant chains. All
//! mutating endpoints require authentication via [`AuthUser`].

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use serde_json::{Value, json};
use uuid::Uuid;

use ool_domain::group::{GroupChildType, GroupId, NewGroup};
use ool_social::error::SocialError;
use ool_social::handlers::{
    AddChildRequest, AncestorsResponse, CreateGroupRequest, DescendantsResponse, GroupResponse,
};

use crate::extractors::AuthUser;
use crate::state::SharedState;

/// Convenience alias for handler error responses.
type ApiError = (StatusCode, Json<Value>);

/// Map a [`SocialError`] to the appropriate HTTP status code and JSON body.
fn social_error(e: SocialError) -> ApiError {
    let (status, msg) = match &e {
        SocialError::GroupNotFound | SocialError::CommunityNotFound => {
            (StatusCode::NOT_FOUND, e.to_string())
        }
        SocialError::CycleDetected => (StatusCode::CONFLICT, e.to_string()),
        SocialError::DepthExceeded { .. } => (StatusCode::BAD_REQUEST, e.to_string()),
        SocialError::AlreadyMember => (StatusCode::CONFLICT, e.to_string()),
        SocialError::Unauthorized(_) => (StatusCode::FORBIDDEN, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Convert a domain [`Group`] into a [`GroupResponse`] DTO.
fn group_to_response(g: ool_domain::group::Group) -> GroupResponse {
    GroupResponse {
        id: g.id.to_string(),
        name: g.name,
        description: g.description,
        owner_id: g.owner_id.to_string(),
        avatar_url: g.avatar_url,
        created_at: g.created_at.to_rfc3339(),
        updated_at: g.updated_at.to_rfc3339(),
    }
}

/// Parse a [`GroupChildType`] from a string.
fn parse_child_type(s: &str) -> Result<GroupChildType, ApiError> {
    match s.to_lowercase().as_str() {
        "individual" => Ok(GroupChildType::Individual),
        "community" => Ok(GroupChildType::Community),
        "group" => Ok(GroupChildType::Group),
        _ => Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"error": format!("invalid child_type: '{s}', expected 'individual', 'community', or 'group'")}),
            ),
        )),
    }
}

/// Build the `/groups` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/", post(create_group))
        .route("/{group_id}", get(get_group))
        .route("/{group_id}/children", post(add_child))
        .route("/{group_id}/children/{child_id}", delete(remove_child))
        .route("/{group_id}/ancestors", get(get_ancestors))
        .route("/{group_id}/descendants", get(get_descendants))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /groups` — create a new group.
///
/// Requires authentication. The authenticated user becomes the group owner.
async fn create_group(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateGroupRequest>,
) -> Result<(StatusCode, Json<GroupResponse>), ApiError> {
    let new = NewGroup {
        name: body.name,
        description: body.description,
    };

    let group = state
        .group
        .create(auth.user_id, &new)
        .await
        .map_err(social_error)?;

    Ok((StatusCode::CREATED, Json(group_to_response(group))))
}

/// `GET /groups/{group_id}` — retrieve a single group.
///
/// Returns 404 if the group does not exist.
async fn get_group(
    State(state): State<SharedState>,
    Path(group_id): Path<Uuid>,
) -> Result<Json<GroupResponse>, ApiError> {
    let group = state
        .group
        .get(GroupId(group_id))
        .await
        .map_err(social_error)?;

    Ok(Json(group_to_response(group)))
}

/// `POST /groups/{group_id}/children` — add a child entity to a group.
///
/// Requires authentication. The child can be an individual, community, or
/// another group. Returns 409 if adding the child would create a cycle.
async fn add_child(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(group_id): Path<Uuid>,
    Json(body): Json<AddChildRequest>,
) -> Result<StatusCode, ApiError> {
    let child_id: Uuid = body.child_id.parse().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid child_id format"})),
        )
    })?;
    let child_type = parse_child_type(&body.child_type)?;

    state
        .group
        .add_child(GroupId(group_id), child_id, child_type)
        .await
        .map_err(social_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /groups/{group_id}/children/{child_id}` — remove a child from a group.
///
/// Requires authentication. Removes the direct parent-child edge and
/// updates the closure table accordingly.
async fn remove_child(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path((group_id, child_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .group
        .remove_child(GroupId(group_id), child_id)
        .await
        .map_err(social_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `GET /groups/{group_id}/ancestors` — list all ancestor groups.
///
/// Returns ancestor group IDs ordered nearest-first.
async fn get_ancestors(
    State(state): State<SharedState>,
    Path(group_id): Path<Uuid>,
) -> Result<Json<AncestorsResponse>, ApiError> {
    let ancestors = state
        .group
        .get_ancestors(group_id)
        .await
        .map_err(social_error)?;

    Ok(Json(AncestorsResponse {
        ancestors: ancestors.into_iter().map(|id| id.to_string()).collect(),
    }))
}

/// `GET /groups/{group_id}/descendants` — list all descendant entities.
///
/// Returns descendant entity UUIDs.
async fn get_descendants(
    State(state): State<SharedState>,
    Path(group_id): Path<Uuid>,
) -> Result<Json<DescendantsResponse>, ApiError> {
    let descendants = state
        .group
        .get_descendants(GroupId(group_id))
        .await
        .map_err(social_error)?;

    Ok(Json(DescendantsResponse {
        descendants: descendants.into_iter().map(|id| id.to_string()).collect(),
    }))
}
