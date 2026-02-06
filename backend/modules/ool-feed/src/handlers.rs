//! Data Transfer Objects for feed HTTP handlers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::FeedEventType;

/// Query parameters for the feed endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFeedRequest {
    /// Optional pagination cursor (RFC 3339 timestamp).
    pub cursor: Option<DateTime<Utc>>,
    /// Maximum number of items to return. Defaults to 20.
    pub limit: Option<u32>,
}

/// A single feed item as returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItemResponse {
    /// Unique identifier.
    pub id: Uuid,
    /// The kind of event.
    pub event_type: FeedEventType,
    /// The user who performed the action.
    pub actor_id: Uuid,
    /// The entity that was acted upon.
    pub target_id: Uuid,
    /// Event-specific metadata.
    pub metadata: serde_json::Value,
    /// When the event occurred.
    pub created_at: DateTime<Utc>,
}

/// Paginated feed response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedResponse {
    /// Feed items in this page, newest first.
    pub items: Vec<FeedItemResponse>,
    /// Cursor for fetching the next page. `null` when exhausted.
    pub next_cursor: Option<DateTime<Utc>>,
}
