//! PostgreSQL-backed implementation of [`FeedRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `feed` schema.
//! Feed items are stored across two tables:
//!
//! - `feed.publications` — holds the event content (author, event type, target).
//! - `feed.feed_events` — links publications to recipient users.
//!
//! A single [`FeedItem`] maps to one publication + one feed-event row.

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_domain::user::UserId;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::repository::FeedRepository;
use crate::types::{FeedEventType, FeedItem, FeedPage, FeedQuery};

// ── Helpers ─────────────────────────────────────────────────────────────

/// Serialize a [`FeedEventType`] to its `snake_case` text representation.
///
/// Leverages the `#[serde(rename_all = "snake_case")]` attribute on the enum
/// so that the DB text column matches the canonical JSON representation.
fn event_type_to_text(et: &FeedEventType) -> String {
    serde_json::to_value(et)
        .expect("enum serialization cannot fail")
        .as_str()
        .expect("unit-variant enum serializes to a JSON string")
        .to_owned()
}

/// Deserialize a `snake_case` text value back into a [`FeedEventType`].
fn text_to_event_type(text: &str) -> Result<FeedEventType, DbError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|e| DbError::Query(format!("failed to deserialize FeedEventType: {e}")))
}

// ── PgFeedRepository ────────────────────────────────────────────────────

/// PostgreSQL-backed implementation of [`FeedRepository`].
///
/// Reads and writes feed data across the `feed.publications` and
/// `feed.feed_events` tables using `sqlx::PgPool`.
pub struct PgFeedRepository {
    /// The connection pool used for all database operations.
    pool: PgPool,
}

impl PgFeedRepository {
    /// Create a new `PgFeedRepository` from the given connection pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl FeedRepository for PgFeedRepository {
    /// Persist a single feed item.
    ///
    /// Inserts a row into `feed.publications` (representing the event content)
    /// and a corresponding row into `feed.feed_events` (linking the publication
    /// to the recipient user). Both inserts run inside a single transaction.
    async fn insert_item(&self, item: &FeedItem) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;

        // Insert the publication (event content).
        sqlx::query(
            "INSERT INTO feed.publications (id, author_id, content, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $4)",
        )
        .bind(item.target_id)
        .bind(item.actor_id.0)
        .bind(event_type_to_text(&item.event_type))
        .bind(item.created_at)
        .execute(&mut *tx)
        .await?;

        // Insert the feed event (recipient link).
        sqlx::query(
            "INSERT INTO feed.feed_events (id, recipient_id, publication_id, created_at) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(item.id)
        .bind(item.user_id.0)
        .bind(item.target_id)
        .bind(item.created_at)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Retrieve a paginated feed for the given query parameters.
    ///
    /// Joins `feed.feed_events` with `feed.publications` to reconstruct
    /// [`FeedItem`]s. Results are ordered newest-first and use cursor-based
    /// pagination: when a cursor is provided, only items with `created_at`
    /// strictly before the cursor are included.
    ///
    /// We fetch `limit + 1` rows to determine whether a next page exists.
    async fn get_feed(&self, query: &FeedQuery) -> Result<FeedPage, DbError> {
        let fetch_limit = (query.limit + 1) as i64;

        let rows = if let Some(cursor) = query.cursor {
            sqlx::query(
                "SELECT fe.id, fe.recipient_id, p.author_id, \
                        p.id AS target_id, p.content AS event_type, fe.created_at \
                 FROM feed.feed_events fe \
                 JOIN feed.publications p ON fe.publication_id = p.id \
                 WHERE fe.recipient_id = $1 AND fe.created_at < $2 \
                 ORDER BY fe.created_at DESC \
                 LIMIT $3",
            )
            .bind(query.user_id.0)
            .bind(cursor)
            .bind(fetch_limit)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query(
                "SELECT fe.id, fe.recipient_id, p.author_id, \
                        p.id AS target_id, p.content AS event_type, fe.created_at \
                 FROM feed.feed_events fe \
                 JOIN feed.publications p ON fe.publication_id = p.id \
                 WHERE fe.recipient_id = $1 \
                 ORDER BY fe.created_at DESC \
                 LIMIT $2",
            )
            .bind(query.user_id.0)
            .bind(fetch_limit)
            .fetch_all(&self.pool)
            .await?
        };

        let has_next = rows.len() as u32 > query.limit;
        let take = query.limit as usize;

        let items: Vec<FeedItem> = rows
            .iter()
            .take(take)
            .map(|row| {
                let event_type_text: String = row.get("event_type");
                Ok(FeedItem {
                    id: row.get::<Uuid, _>("id"),
                    user_id: UserId(row.get::<Uuid, _>("recipient_id")),
                    event_type: text_to_event_type(&event_type_text)?,
                    actor_id: UserId(row.get::<Uuid, _>("author_id")),
                    target_id: row.get::<Uuid, _>("target_id"),
                    metadata: serde_json::Value::Object(serde_json::Map::new()),
                    created_at: row.get::<DateTime<Utc>, _>("created_at"),
                })
            })
            .collect::<Result<Vec<_>, DbError>>()?;

        let next_cursor = if has_next {
            items.last().map(|item| item.created_at)
        } else {
            None
        };

        Ok(FeedPage { items, next_cursor })
    }
}
