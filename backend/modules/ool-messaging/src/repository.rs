//! Repository trait for messaging persistence.
//!
//! Defines the storage interface that the [`MessagingService`](crate::service::MessagingService)
//! depends on. Production code injects a database-backed implementation while
//! tests use an in-memory mock.

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_domain::UserId;

use crate::types::{Conversation, ConversationId, Message};

/// Repository for messaging data (conversations and messages).
pub trait MessagingRepository: Send + Sync {
    /// Persist a new conversation.
    fn create_conversation(
        &self,
        conv: &Conversation,
    ) -> impl std::future::Future<Output = Result<Conversation, DbError>> + Send;

    /// Find a conversation by its identifier.
    fn find_conversation_by_id(
        &self,
        id: ConversationId,
    ) -> impl std::future::Future<Output = Result<Option<Conversation>, DbError>> + Send;

    /// List conversations that a user participates in.
    fn list_user_conversations(
        &self,
        user_id: UserId,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<Conversation>, DbError>> + Send;

    /// Persist a new message.
    fn send_message(
        &self,
        msg: &Message,
    ) -> impl std::future::Future<Output = Result<Message, DbError>> + Send;

    /// List messages in a conversation, ordered by `created_at` descending.
    ///
    /// When `before` is supplied only messages created before that timestamp
    /// are returned (cursor-based pagination).
    fn list_messages(
        &self,
        conversation_id: ConversationId,
        limit: u32,
        before: Option<DateTime<Utc>>,
    ) -> impl std::future::Future<Output = Result<Vec<Message>, DbError>> + Send;
}
