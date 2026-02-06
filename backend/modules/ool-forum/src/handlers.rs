//! HTTP handler data-transfer objects (DTOs) for the forum API.
//!
//! These types decouple the external JSON representation from the internal
//! domain types defined in [`crate::types`].

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::{ForumThread, NewPost, NewThread, Post, PostId};

// ── Request DTOs ────────────────────────────────────────────────────────

/// Request body for creating a new thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateThreadRequest {
    /// The community or group ID that owns this forum.
    pub forum_entity_id: Uuid,
    /// Thread title.
    pub title: String,
    /// Body text for the opening post.
    pub body: String,
}

impl From<CreateThreadRequest> for NewThread {
    fn from(req: CreateThreadRequest) -> Self {
        Self {
            forum_entity_id: req.forum_entity_id,
            title: req.title,
            body: req.body,
        }
    }
}

/// Request body for creating a new post (reply).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePostRequest {
    /// Post body / content.
    pub body: String,
    /// Optional parent post ID for nested replies.
    pub parent_post_id: Option<Uuid>,
}

impl From<CreatePostRequest> for NewPost {
    fn from(req: CreatePostRequest) -> Self {
        Self {
            body: req.body,
            parent_post_id: req.parent_post_id.map(PostId),
        }
    }
}

/// Query parameters for paginated listing endpoints.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    /// Maximum number of items to return.
    #[serde(default = "default_limit")]
    pub limit: u32,
    /// Number of items to skip.
    #[serde(default)]
    pub offset: u32,
}

fn default_limit() -> u32 {
    20
}

// ── Response DTOs ───────────────────────────────────────────────────────

/// Response DTO for a forum thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadResponse {
    /// Thread ID.
    pub id: Uuid,
    /// The community or group ID.
    pub forum_entity_id: Uuid,
    /// Author user ID.
    pub author_id: Uuid,
    /// Thread title.
    pub title: String,
    /// Whether the thread is pinned.
    pub is_pinned: bool,
    /// Whether the thread is locked.
    pub is_locked: bool,
    /// Total post count.
    pub post_count: u32,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Last update timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<ForumThread> for ThreadResponse {
    fn from(t: ForumThread) -> Self {
        Self {
            id: t.id.into_inner(),
            forum_entity_id: t.forum_entity_id,
            author_id: t.author_id.into_inner(),
            title: t.title,
            is_pinned: t.is_pinned,
            is_locked: t.is_locked,
            post_count: t.post_count,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

/// Response DTO for a forum post.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostResponse {
    /// Post ID.
    pub id: Uuid,
    /// Thread ID.
    pub thread_id: Uuid,
    /// Author user ID.
    pub author_id: Uuid,
    /// Post body.
    pub body: String,
    /// Optional parent post ID (for nested replies).
    pub parent_post_id: Option<Uuid>,
    /// Whether the post has been edited.
    pub is_edited: bool,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Last update timestamp.
    pub updated_at: DateTime<Utc>,
}

impl From<Post> for PostResponse {
    fn from(p: Post) -> Self {
        Self {
            id: p.id.into_inner(),
            thread_id: p.thread_id.into_inner(),
            author_id: p.author_id.into_inner(),
            body: p.body,
            parent_post_id: p.parent_post_id.map(|pid| pid.into_inner()),
            is_edited: p.is_edited,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

/// Generic paginated list response wrapper.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResponse<T> {
    /// The items in this page.
    pub items: Vec<T>,
    /// Total number of items returned in this page.
    pub count: usize,
}

impl<T> ListResponse<T> {
    /// Create a new list response from a vector of items.
    pub fn new(items: Vec<T>) -> Self {
        let count = items.len();
        Self { items, count }
    }
}
