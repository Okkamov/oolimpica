//! Route definitions for all API v1 endpoints.
//!
//! Each sub-module provides axum handlers wired to real services via
//! `State<SharedState>`. Handlers extract the authenticated user from
//! the `Authorization: Bearer <token>` header where required.

use axum::Router;

use crate::state::SharedState;

mod activity;
mod audit;
mod auth;
mod community;
mod feed;
mod forum;
mod groups;
mod maps;
mod media;
mod messaging;
mod moderation;
mod notification;
mod oracle;
mod scoring;
mod support;
mod tracking;
mod users;

/// Build the complete API v1 router with all module routes.
pub fn api_v1_router() -> Router<SharedState> {
    Router::new()
        .nest("/auth", auth::router())
        .nest("/users", users::router())
        .nest("/activities", activity::router())
        .nest("/tracking", tracking::router())
        .nest("/scoring", scoring::router())
        .nest("/oracles", oracle::router())
        .nest("/communities", community::router())
        .nest("/groups", groups::router())
        .nest("/feed", feed::router())
        .nest("/forums", forum::router())
        .nest("/messaging", messaging::router())
        .nest("/media", media::router())
        .nest("/maps", maps::router())
        .nest("/moderation", moderation::router())
        .nest("/notifications", notification::router())
        .nest("/support", support::router())
        .nest("/audit", audit::router())
}
