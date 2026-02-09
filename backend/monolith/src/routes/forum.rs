//! Forum route handlers: thread CRUD, posting, locking, and pinning.
//!
//! Endpoints that mutate data require authentication via the `AuthUser`
//! extractor. Read-only listings are open. Delegates to [`ForumService`]
//! and maps [`ForumError`] variants to appropriate HTTP status codes.

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use ool_forum::error::ForumError;
use ool_forum::handlers::{
    CreatePostRequest, CreateThreadRequest, ListResponse, PostResponse, ThreadResponse,
};
use ool_forum::types::ThreadId;

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

/// Map a [`ForumError`] to the appropriate HTTP status code and JSON body.
fn forum_error(e: ForumError) -> ApiError {
    let (status, msg) = match &e {
        ForumError::ThreadNotFound(_) | ForumError::PostNotFound(_) => {
            (StatusCode::NOT_FOUND, e.to_string())
        }
        ForumError::Unauthorized(_) => (StatusCode::FORBIDDEN, e.to_string()),
        ForumError::Locked(_) => (StatusCode::CONFLICT, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

// ── Query structs ───────────────────────────────────────────────────────

fn default_limit() -> u32 {
    20
}

/// Query parameters for listing threads in a forum.
#[derive(Debug, Deserialize)]
struct ListThreadsQuery {
    /// The community or group ID whose threads to list.
    forum_entity_id: Uuid,
    /// Maximum number of threads to return (defaults to 20).
    #[serde(default = "default_limit")]
    limit: u32,
    /// Number of threads to skip (defaults to 0).
    #[serde(default)]
    offset: u32,
}

/// Query parameters for listing posts in a thread.
#[derive(Debug, Deserialize)]
struct ListPostsQuery {
    /// Maximum number of posts to return (defaults to 20).
    #[serde(default = "default_limit")]
    limit: u32,
    /// Number of posts to skip (defaults to 0).
    #[serde(default)]
    offset: u32,
}

/// Build the `/forums` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/threads", post(create_thread).get(list_threads))
        .route("/threads/{thread_id}", get(get_thread))
        .route(
            "/threads/{thread_id}/posts",
            post(reply_to_thread).get(list_posts),
        )
        .route("/threads/{thread_id}/lock", post(lock_thread))
        .route("/threads/{thread_id}/pin", post(pin_thread))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /forums/threads` — create a new forum thread.
///
/// Requires authentication. The author is taken from the JWT token.
/// Returns the created thread with a `201 Created` status.
async fn create_thread(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateThreadRequest>,
) -> Result<(StatusCode, Json<ThreadResponse>), ApiError> {
    let new_thread = body.into();

    let thread = state
        .forum
        .create_thread(auth.user_id, &new_thread)
        .await
        .map_err(forum_error)?;

    Ok((StatusCode::CREATED, Json(ThreadResponse::from(thread))))
}

/// `GET /forums/threads` — list threads for a given forum entity.
///
/// Accepts `forum_entity_id`, `limit`, and `offset` as query parameters.
async fn list_threads(
    State(state): State<SharedState>,
    Query(q): Query<ListThreadsQuery>,
) -> Result<Json<ListResponse<ThreadResponse>>, ApiError> {
    let threads = state
        .forum
        .list_threads(q.forum_entity_id, q.limit, q.offset)
        .await
        .map_err(forum_error)?;

    let items: Vec<ThreadResponse> = threads.into_iter().map(ThreadResponse::from).collect();
    Ok(Json(ListResponse::new(items)))
}

/// `GET /forums/threads/{thread_id}` — retrieve a single thread by ID.
///
/// Returns 404 if the thread does not exist.
async fn get_thread(
    State(state): State<SharedState>,
    Path(thread_id): Path<Uuid>,
) -> Result<Json<ThreadResponse>, ApiError> {
    let thread = state
        .forum
        .get_thread(ThreadId::from(thread_id))
        .await
        .map_err(forum_error)?;

    Ok(Json(ThreadResponse::from(thread)))
}

/// `POST /forums/threads/{thread_id}/posts` — reply to a thread.
///
/// Requires authentication. Returns `409 Conflict` if the thread is locked.
async fn reply_to_thread(
    auth: AuthUser,
    State(state): State<SharedState>,
    Path(thread_id): Path<Uuid>,
    Json(body): Json<CreatePostRequest>,
) -> Result<(StatusCode, Json<PostResponse>), ApiError> {
    let new_post = body.into();

    let post = state
        .forum
        .reply(ThreadId::from(thread_id), auth.user_id, &new_post)
        .await
        .map_err(forum_error)?;

    Ok((StatusCode::CREATED, Json(PostResponse::from(post))))
}

/// `GET /forums/threads/{thread_id}/posts` — list posts in a thread.
///
/// Accepts `limit` and `offset` as query parameters.
async fn list_posts(
    State(state): State<SharedState>,
    Path(thread_id): Path<Uuid>,
    Query(q): Query<ListPostsQuery>,
) -> Result<Json<ListResponse<PostResponse>>, ApiError> {
    let posts = state
        .forum
        .list_posts(ThreadId::from(thread_id), q.limit, q.offset)
        .await
        .map_err(forum_error)?;

    let items: Vec<PostResponse> = posts.into_iter().map(PostResponse::from).collect();
    Ok(Json(ListResponse::new(items)))
}

/// `POST /forums/threads/{thread_id}/lock` — lock a thread.
///
/// Requires authentication. Prevents new replies from being added.
async fn lock_thread(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(thread_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .forum
        .lock_thread(ThreadId::from(thread_id))
        .await
        .map_err(forum_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /forums/threads/{thread_id}/pin` — pin a thread.
///
/// Requires authentication. Pins the thread to the top of forum listings.
async fn pin_thread(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(thread_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .forum
        .pin_thread(ThreadId::from(thread_id))
        .await
        .map_err(forum_error)?;

    Ok(StatusCode::NO_CONTENT)
}
