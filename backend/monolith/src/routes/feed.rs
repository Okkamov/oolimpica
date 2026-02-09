//! Activity feed route handlers: retrieve a user's personalized feed.
//!
//! All endpoints require authentication via the `AuthUser` extractor.
//! Delegates to [`FeedService`] and maps [`FeedError`] variants to
//! appropriate HTTP status codes.

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde_json::{Value, json};

use ool_feed::error::FeedError;
use ool_feed::handlers::{FeedItemResponse, FeedResponse, GetFeedRequest};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

/// Map a [`FeedError`] to the appropriate HTTP status code and JSON body.
fn feed_error(e: FeedError) -> ApiError {
    let (status, msg) = match &e {
        FeedError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        FeedError::InvalidCursor(_) => (StatusCode::BAD_REQUEST, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/feed` router.
pub fn router() -> Router<SharedState> {
    Router::new().route("/", get(get_user_feed))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `GET /feed` — retrieve the authenticated user's activity feed.
///
/// Supports cursor-based pagination via query parameters:
/// - `cursor` — RFC 3339 timestamp; only items older than this are returned.
/// - `limit` — maximum number of items per page (defaults to 20).
async fn get_user_feed(
    auth: AuthUser,
    State(state): State<SharedState>,
    Query(q): Query<GetFeedRequest>,
) -> Result<Json<FeedResponse>, ApiError> {
    let limit = q.limit.unwrap_or(20);

    let page = state
        .feed
        .get_user_feed(auth.user_id, q.cursor, limit)
        .await
        .map_err(feed_error)?;

    let items: Vec<FeedItemResponse> = page
        .items
        .into_iter()
        .map(|item| FeedItemResponse {
            id: item.id,
            event_type: item.event_type,
            actor_id: item.actor_id.0,
            target_id: item.target_id,
            metadata: item.metadata,
            created_at: item.created_at,
        })
        .collect();

    Ok(Json(FeedResponse {
        items,
        next_cursor: page.next_cursor,
    }))
}
