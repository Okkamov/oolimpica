//! Feed-specific domain types.
//!
//! These types model the activity feed: individual feed items, the event types
//! that generate them, and cursor-based pagination primitives.

use chrono::{DateTime, Utc};
use ool_domain::user::UserId;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single item in a user's activity feed.
///
/// Each `FeedItem` represents one event that is relevant to the owning user,
/// e.g. a friend created an activity or a community was joined.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItem {
    /// Unique identifier for this feed item.
    pub id: Uuid,
    /// The user this feed item is rendered for.
    pub user_id: UserId,
    /// The kind of event that produced this item.
    pub event_type: FeedEventType,
    /// The user who performed the action.
    pub actor_id: UserId,
    /// The entity that was acted upon (activity, community, user, etc.).
    pub target_id: Uuid,
    /// Arbitrary JSON payload with event-specific details.
    pub metadata: serde_json::Value,
    /// When the underlying event occurred.
    pub created_at: DateTime<Utc>,
}

/// The category of event that produced a [`FeedItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedEventType {
    /// A new activity was created.
    ActivityCreated,
    /// A user joined an activity.
    ActivityJoined,
    /// An activity was completed.
    ActivityCompleted,
    /// A user joined a community.
    CommunityJoined,
    /// A user gained a new follower.
    NewFollower,
    /// A user's score was updated.
    ScoreUpdated,
}

/// Parameters for querying a user's feed with cursor-based pagination.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedQuery {
    /// The user whose feed to retrieve.
    pub user_id: UserId,
    /// Opaque cursor: items strictly older than this timestamp are returned.
    pub cursor: Option<DateTime<Utc>>,
    /// Maximum number of items to return in a single page.
    pub limit: u32,
}

/// A single page of feed results with an optional cursor to the next page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedPage {
    /// The feed items in this page, ordered newest-first.
    pub items: Vec<FeedItem>,
    /// Cursor for fetching the next page. `None` when there are no more items.
    pub next_cursor: Option<DateTime<Utc>>,
}
