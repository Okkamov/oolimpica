//! Core feed service implementing event recording and feed retrieval.

use chrono::Utc;
use ool_domain::user::UserId;
use uuid::Uuid;

use crate::error::FeedError;
use crate::repository::FeedRepository;
use crate::types::{FeedEventType, FeedItem, FeedPage};

/// Service responsible for recording feed events and serving paginated feeds.
///
/// Generic over the repository implementation so it can be tested with mocks.
pub struct FeedService<R: FeedRepository> {
    repo: R,
}

impl<R: FeedRepository> FeedService<R> {
    /// Create a new `FeedService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Record a new event in the feed.
    ///
    /// Creates a [`FeedItem`] with a fresh UUIDv7, the current timestamp, and
    /// persists it through the repository.
    pub async fn record_event(
        &self,
        user_id: UserId,
        event_type: FeedEventType,
        actor_id: UserId,
        target_id: Uuid,
        metadata: serde_json::Value,
    ) -> Result<FeedItem, FeedError> {
        let item = FeedItem {
            id: Uuid::now_v7(),
            user_id,
            event_type,
            actor_id,
            target_id,
            metadata,
            created_at: Utc::now(),
        };

        self.repo.insert_item(&item).await?;
        Ok(item)
    }

    /// Retrieve a paginated activity feed for the given user.
    ///
    /// Uses cursor-based pagination: pass `cursor` from the previous
    /// [`FeedPage::next_cursor`] to fetch the next page. Items are returned
    /// newest-first, limited to at most `limit` entries.
    pub async fn get_user_feed(
        &self,
        user_id: UserId,
        cursor: Option<chrono::DateTime<chrono::Utc>>,
        limit: u32,
    ) -> Result<FeedPage, FeedError> {
        if limit == 0 {
            return Ok(FeedPage {
                items: Vec::new(),
                next_cursor: None,
            });
        }

        let query = crate::types::FeedQuery {
            user_id,
            cursor,
            limit,
        };

        let page = self.repo.get_feed(&query).await?;
        Ok(page)
    }
}
