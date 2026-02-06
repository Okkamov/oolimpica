//! PostgreSQL-backed implementation of [`MessagingRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `messaging` schema.

use chrono::{DateTime, Utc};
use ool_db::pool::DbPool;
use ool_db::DbError;
use ool_domain::UserId;
use sqlx::Row;
use uuid::Uuid;

use crate::repository::MessagingRepository;
use crate::types::{Conversation, ConversationId, ConversationType, Message, MessageId};

/// PostgreSQL implementation of the [`MessagingRepository`] trait.
///
/// Operates against the `messaging.conversations`,
/// `messaging.conversation_members`, and `messaging.messages` tables
/// using `sqlx::PgPool`.
pub struct PgMessagingRepository {
    /// The connection pool used for all database operations.
    pool: DbPool,
}

impl PgMessagingRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

// ── Helpers ────────────────────────────────────────────────────────────────

/// Map a `is_group` boolean from the database to a [`ConversationType`].
///
/// `false` → [`DirectMessage`](ConversationType::DirectMessage),
/// `true` → [`GroupChat`](ConversationType::GroupChat).
///
/// The two-state mapping is sufficient until a dedicated `conversation_type`
/// column is added.
fn is_group_to_conversation_type(is_group: bool) -> ConversationType {
    if is_group {
        ConversationType::GroupChat
    } else {
        ConversationType::DirectMessage
    }
}

/// Map a [`ConversationType`] to the `is_group` boolean stored in the database.
fn conversation_type_to_is_group(ct: &ConversationType) -> bool {
    match ct {
        ConversationType::DirectMessage => false,
        ConversationType::GroupChat | ConversationType::ActivityChat => true,
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `messaging.conversations` into a
/// [`Conversation`] **without** participants (those must be loaded separately).
fn row_to_conversation(row: &sqlx::postgres::PgRow) -> Result<Conversation, DbError> {
    let id: Uuid = row.try_get("id").map_err(sqlx::Error::from)?;
    let is_group: bool = row.try_get("is_group").map_err(sqlx::Error::from)?;
    let name: Option<String> = row.try_get("name").map_err(sqlx::Error::from)?;
    let created_at: DateTime<Utc> = row.try_get("created_at").map_err(sqlx::Error::from)?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at").map_err(sqlx::Error::from)?;

    Ok(Conversation {
        id: ConversationId(id),
        conversation_type: is_group_to_conversation_type(is_group),
        name,
        participants: Vec::new(), // populated by caller
        created_at,
        updated_at,
    })
}

/// Map a [`sqlx::postgres::PgRow`] from `messaging.messages` into a [`Message`].
fn row_to_message(row: &sqlx::postgres::PgRow) -> Result<Message, DbError> {
    Ok(Message {
        id: MessageId(row.try_get::<Uuid, _>("id").map_err(sqlx::Error::from)?),
        conversation_id: ConversationId(
            row.try_get::<Uuid, _>("conversation_id")
                .map_err(sqlx::Error::from)?,
        ),
        sender_id: UserId(
            row.try_get::<Uuid, _>("sender_id")
                .map_err(sqlx::Error::from)?,
        ),
        body: row.try_get("content").map_err(sqlx::Error::from)?,
        is_edited: false, // not tracked in the DB schema yet
        created_at: row.try_get("created_at").map_err(sqlx::Error::from)?,
    })
}

/// Load participant user IDs for a single conversation from
/// `messaging.conversation_members`.
async fn load_participants(pool: &DbPool, conversation_id: Uuid) -> Result<Vec<UserId>, DbError> {
    let rows = sqlx::query(
        "SELECT user_id FROM messaging.conversation_members WHERE conversation_id = $1",
    )
    .bind(conversation_id)
    .fetch_all(pool.inner())
    .await?;

    Ok(rows
        .iter()
        .map(|r| UserId(r.get::<Uuid, _>("user_id")))
        .collect())
}

// ── Trait Implementation ───────────────────────────────────────────────────

impl MessagingRepository for PgMessagingRepository {
    /// Create a new conversation inside a transaction.
    ///
    /// Inserts into `messaging.conversations`, then adds every participant to
    /// `messaging.conversation_members`. Returns the fully populated
    /// [`Conversation`] including its participant list.
    async fn create_conversation(
        &self,
        conv: &Conversation,
    ) -> Result<Conversation, DbError> {
        let mut tx = self.pool.inner().begin().await?;

        let is_group = conversation_type_to_is_group(&conv.conversation_type);

        let row = sqlx::query(
            r#"
            INSERT INTO messaging.conversations (id, name, is_group)
            VALUES ($1, $2, $3)
            RETURNING id, name, is_group, created_at, updated_at
            "#,
        )
        .bind(conv.id.0)
        .bind(&conv.name)
        .bind(is_group)
        .fetch_one(&mut *tx)
        .await?;

        // Insert each participant into the junction table.
        for user_id in &conv.participants {
            sqlx::query(
                "INSERT INTO messaging.conversation_members (conversation_id, user_id) \
                 VALUES ($1, $2)",
            )
            .bind(conv.id.0)
            .bind(user_id.0)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        let mut result = row_to_conversation(&row)?;
        result.participants = conv.participants.clone();
        Ok(result)
    }

    /// Find a conversation by its identifier.
    ///
    /// Returns `Ok(None)` when no matching row exists. Participants are
    /// eagerly loaded from `messaging.conversation_members`.
    async fn find_conversation_by_id(
        &self,
        id: ConversationId,
    ) -> Result<Option<Conversation>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT id, name, is_group, created_at, updated_at \
             FROM messaging.conversations WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => {
                let mut conv = row_to_conversation(&row)?;
                conv.participants = load_participants(&self.pool, id.0).await?;
                Ok(Some(conv))
            }
            None => Ok(None),
        }
    }

    /// List conversations that a user participates in.
    ///
    /// Selects conversations via `messaging.conversation_members`, orders by
    /// `updated_at DESC`, and eagerly loads participants for each result.
    async fn list_user_conversations(
        &self,
        user_id: UserId,
        limit: u32,
    ) -> Result<Vec<Conversation>, DbError> {
        let rows = sqlx::query(
            r#"
            SELECT c.id, c.name, c.is_group, c.created_at, c.updated_at
            FROM messaging.conversations c
            WHERE c.id IN (
                SELECT conversation_id
                FROM messaging.conversation_members
                WHERE user_id = $1
            )
            ORDER BY c.updated_at DESC
            LIMIT $2
            "#,
        )
        .bind(user_id.0)
        .bind(limit as i64)
        .fetch_all(self.pool.inner())
        .await?;

        let mut conversations = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut conv = row_to_conversation(row)?;
            conv.participants = load_participants(&self.pool, conv.id.0).await?;
            conversations.push(conv);
        }

        Ok(conversations)
    }

    /// Persist a new message into `messaging.messages`.
    ///
    /// Maps `body` → `content` for the database column name and returns
    /// the inserted [`Message`].
    async fn send_message(&self, msg: &Message) -> Result<Message, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO messaging.messages (id, conversation_id, sender_id, content)
            VALUES ($1, $2, $3, $4)
            RETURNING id, conversation_id, sender_id, content, created_at
            "#,
        )
        .bind(msg.id.0)
        .bind(msg.conversation_id.0)
        .bind(msg.sender_id.0)
        .bind(&msg.body)
        .fetch_one(self.pool.inner())
        .await?;

        row_to_message(&row)
    }

    /// List messages in a conversation with optional cursor-based pagination.
    ///
    /// When `before` is `Some`, only messages with `created_at < before` are
    /// returned. Results are ordered by `created_at DESC` and capped at `limit`.
    async fn list_messages(
        &self,
        conversation_id: ConversationId,
        limit: u32,
        before: Option<DateTime<Utc>>,
    ) -> Result<Vec<Message>, DbError> {
        let rows = if let Some(before_ts) = before {
            sqlx::query(
                r#"
                SELECT id, conversation_id, sender_id, content, created_at
                FROM messaging.messages
                WHERE conversation_id = $1 AND created_at < $2
                ORDER BY created_at DESC
                LIMIT $3
                "#,
            )
            .bind(conversation_id.0)
            .bind(before_ts)
            .bind(limit as i64)
            .fetch_all(self.pool.inner())
            .await?
        } else {
            sqlx::query(
                r#"
                SELECT id, conversation_id, sender_id, content, created_at
                FROM messaging.messages
                WHERE conversation_id = $1
                ORDER BY created_at DESC
                LIMIT $2
                "#,
            )
            .bind(conversation_id.0)
            .bind(limit as i64)
            .fetch_all(self.pool.inner())
            .await?
        };

        rows.iter().map(row_to_message).collect()
    }
}
