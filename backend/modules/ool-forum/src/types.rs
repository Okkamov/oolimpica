//! Forum-specific domain types: threads, posts, and their identifiers.

use chrono::{DateTime, Utc};
use ool_domain::UserId;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

// ── Thread Identifier ───────────────────────────────────────────────────

/// Strongly-typed forum thread identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThreadId(pub Uuid);

impl ThreadId {
    /// Create a new time-ordered thread ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) thread ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for ThreadId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ThreadId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ThreadId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── Post Identifier ─────────────────────────────────────────────────────

/// Strongly-typed forum post identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PostId(pub Uuid);

impl PostId {
    /// Create a new time-ordered post ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) post ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for PostId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for PostId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for PostId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── Thread ──────────────────────────────────────────────────────────────

/// A forum discussion thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForumThread {
    /// Unique thread identifier.
    pub id: ThreadId,
    /// The community or group this thread belongs to.
    pub forum_entity_id: Uuid,
    /// User who created the thread.
    pub author_id: UserId,
    /// Thread title / subject line.
    pub title: String,
    /// Whether this thread is pinned to the top of listings.
    pub is_pinned: bool,
    /// Whether this thread is locked (no new replies allowed).
    pub is_locked: bool,
    /// Total number of posts in this thread.
    pub post_count: u32,
    /// When the thread was created.
    pub created_at: DateTime<Utc>,
    /// When the thread was last updated (e.g. new post added).
    pub updated_at: DateTime<Utc>,
}

/// Data required to create a new forum thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewThread {
    /// The community or group to create the thread in.
    pub forum_entity_id: Uuid,
    /// Thread title / subject line.
    pub title: String,
    /// Body text for the first post in the thread.
    pub body: String,
}

// ── Post ────────────────────────────────────────────────────────────────

/// A single post (message) within a forum thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    /// Unique post identifier.
    pub id: PostId,
    /// The thread this post belongs to.
    pub thread_id: ThreadId,
    /// User who authored the post.
    pub author_id: UserId,
    /// Post body / content.
    pub body: String,
    /// Optional parent post for nested (threaded) replies.
    pub parent_post_id: Option<PostId>,
    /// Whether the post has been edited after creation.
    pub is_edited: bool,
    /// When the post was created.
    pub created_at: DateTime<Utc>,
    /// When the post was last updated.
    pub updated_at: DateTime<Utc>,
}

/// Data required to create a new post (reply) in a thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPost {
    /// Post body / content.
    pub body: String,
    /// Optional parent post ID for nested replies.
    pub parent_post_id: Option<PostId>,
}
