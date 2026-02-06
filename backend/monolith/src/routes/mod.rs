//! Route definitions for all API v1 endpoints.
//!
//! Each sub-module builds its own `Router` which is nested under
//! `/api/v1/{module}`. Handlers are currently stubs returning
//! `501 Not Implemented` — they will be wired to real services
//! once repository implementations and database connections are ready.

use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put, delete},
    Json, Router,
};
use serde_json::json;

/// Build the complete API v1 router with all module routes.
pub fn api_v1_router() -> Router {
    Router::new()
        .nest("/auth", auth_routes())
        .nest("/users", user_routes())
        .nest("/activities", activity_routes())
        .nest("/tracking", tracking_routes())
        .nest("/scoring", scoring_routes())
        .nest("/oracles", oracle_routes())
        .nest("/communities", community_routes())
        .nest("/groups", group_routes())
        .nest("/feed", feed_routes())
        .nest("/forums", forum_routes())
        .nest("/messaging", messaging_routes())
        .nest("/media", media_routes())
        .nest("/maps", maps_routes())
        .nest("/moderation", moderation_routes())
        .nest("/notifications", notification_routes())
        .nest("/support", support_routes())
        .nest("/audit", audit_routes())
}

// ── Stub handler ────────────────────────────────────────────────────────

/// Placeholder handler returning 501 Not Implemented.
/// Wired to real service implementations in future phases.
async fn not_implemented() -> impl IntoResponse {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({
            "error": "not_implemented",
            "message": "This endpoint is not yet connected to a service implementation. Database and infrastructure setup required."
        })),
    )
}

// ── Auth ────────────────────────────────────────────────────────────────

fn auth_routes() -> Router {
    Router::new()
        .route("/register", post(not_implemented))
        .route("/login", post(not_implemented))
        .route("/refresh", post(not_implemented))
        .route("/totp/setup", post(not_implemented))
        .route("/totp/verify", post(not_implemented))
}

// ── Users ───────────────────────────────────────────────────────────────

fn user_routes() -> Router {
    Router::new()
        .route("/me", get(not_implemented))
        .route("/me", put(not_implemented))
        .route("/{user_id}", get(not_implemented))
}

// ── Activities ──────────────────────────────────────────────────────────

fn activity_routes() -> Router {
    Router::new()
        .route("/", post(not_implemented))
        .route("/", get(not_implemented))
        .route("/{activity_id}", get(not_implemented))
        .route("/{activity_id}/publish", post(not_implemented))
        .route("/{activity_id}/deprecate", post(not_implemented))
        .route("/{activity_id}/instances", post(not_implemented))
        .route("/{activity_id}/instances/{instance_id}/transition", post(not_implemented))
}

// ── Tracking ────────────────────────────────────────────────────────────

fn tracking_routes() -> Router {
    Router::new()
        .route("/sessions", post(not_implemented))
        .route("/sessions/{session_id}", get(not_implemented))
        .route("/sessions/{session_id}/points", post(not_implemented))
        .route("/sessions/{session_id}/complete", post(not_implemented))
}

// ── Scoring ─────────────────────────────────────────────────────────────

fn scoring_routes() -> Router {
    Router::new()
        .route("/events", post(not_implemented))
        .route("/leaderboard/{instance_id}", get(not_implemented))
}

// ── Oracles ─────────────────────────────────────────────────────────────

fn oracle_routes() -> Router {
    Router::new()
        .route("/", post(not_implemented))
        .route("/{oracle_id}", get(not_implemented))
        .route("/{oracle_id}/messages", post(not_implemented))
        .route("/{oracle_id}/deactivate", post(not_implemented))
}

// ── Communities ─────────────────────────────────────────────────────────

fn community_routes() -> Router {
    Router::new()
        .route("/", post(not_implemented))
        .route("/{community_id}", get(not_implemented))
        .route("/{community_id}/members", post(not_implemented))
        .route("/{community_id}/members/{user_id}", delete(not_implemented))
}

// ── Groups ──────────────────────────────────────────────────────────────

fn group_routes() -> Router {
    Router::new()
        .route("/", post(not_implemented))
        .route("/{group_id}", get(not_implemented))
        .route("/{group_id}/children", post(not_implemented))
        .route("/{group_id}/children/{child_id}", delete(not_implemented))
        .route("/{group_id}/ancestors", get(not_implemented))
        .route("/{group_id}/descendants", get(not_implemented))
}

// ── Feed ────────────────────────────────────────────────────────────────

fn feed_routes() -> Router {
    Router::new()
        .route("/", get(not_implemented))
}

// ── Forums ──────────────────────────────────────────────────────────────

fn forum_routes() -> Router {
    Router::new()
        .route("/threads", post(not_implemented))
        .route("/threads", get(not_implemented))
        .route("/threads/{thread_id}", get(not_implemented))
        .route("/threads/{thread_id}/posts", post(not_implemented))
        .route("/threads/{thread_id}/posts", get(not_implemented))
        .route("/threads/{thread_id}/lock", post(not_implemented))
        .route("/threads/{thread_id}/pin", post(not_implemented))
}

// ── Messaging ───────────────────────────────────────────────────────────

fn messaging_routes() -> Router {
    Router::new()
        .route("/conversations/dm", post(not_implemented))
        .route("/conversations/group", post(not_implemented))
        .route("/conversations", get(not_implemented))
        .route("/conversations/{conversation_id}/messages", post(not_implemented))
        .route("/conversations/{conversation_id}/messages", get(not_implemented))
}

// ── Media ───────────────────────────────────────────────────────────────

fn media_routes() -> Router {
    Router::new()
        .route("/upload", post(not_implemented))
        .route("/{media_id}", get(not_implemented))
        .route("/", get(not_implemented))
}

// ── Maps ────────────────────────────────────────────────────────────────

fn maps_routes() -> Router {
    Router::new()
        .route("/routes", post(not_implemented))
        .route("/routes/{route_id}", get(not_implemented))
        .route("/pois", post(not_implemented))
        .route("/pois/nearby", get(not_implemented))
        .route("/geofence/check", post(not_implemented))
}

// ── Moderation ──────────────────────────────────────────────────────────

fn moderation_routes() -> Router {
    Router::new()
        .route("/reports", post(not_implemented))
        .route("/reports", get(not_implemented))
        .route("/reports/{report_id}", get(not_implemented))
        .route("/reports/{report_id}/action", post(not_implemented))
        .route("/reports/{report_id}/escalate", post(not_implemented))
        .route("/reports/{report_id}/dismiss", post(not_implemented))
}

// ── Notifications ───────────────────────────────────────────────────────

fn notification_routes() -> Router {
    Router::new()
        .route("/", get(not_implemented))
        .route("/", post(not_implemented))
        .route("/{notification_id}/read", post(not_implemented))
        .route("/read-all", post(not_implemented))
        .route("/preferences", get(not_implemented))
        .route("/preferences", put(not_implemented))
}

// ── Support ─────────────────────────────────────────────────────────────

fn support_routes() -> Router {
    Router::new()
        .route("/tickets", post(not_implemented))
        .route("/tickets", get(not_implemented))
        .route("/tickets/{ticket_id}", get(not_implemented))
        .route("/tickets/{ticket_id}/assign", post(not_implemented))
        .route("/tickets/{ticket_id}/reply", post(not_implemented))
        .route("/tickets/{ticket_id}/resolve", post(not_implemented))
        .route("/tickets/{ticket_id}/close", post(not_implemented))
        .route("/tickets/{ticket_id}/reopen", post(not_implemented))
        .route("/tickets/{ticket_id}/messages", get(not_implemented))
}

// ── Audit ───────────────────────────────────────────────────────────────

fn audit_routes() -> Router {
    Router::new()
        .route("/logs", get(not_implemented))
}
