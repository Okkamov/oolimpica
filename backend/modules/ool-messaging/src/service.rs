//! Messaging service — orchestrates conversation and message operations.
//!
//! [`MessagingService`] sits between the transport layer (handlers) and the
//! persistence layer ([`MessagingRepository`]) and enforces business rules
//! such as participant validation and message length limits.

use chrono::{DateTime, Utc};
use ool_domain::UserId;

use crate::error::MessagingError;
use crate::repository::MessagingRepository;
use crate::types::{
    Conversation, ConversationId, ConversationType, Message, MessageId, NewMessage,
    MAX_MESSAGE_LENGTH,
};

/// Service for managing conversations and messages.
///
/// Generic over the repository implementation so that production code can
/// inject a real database-backed repo while tests use an in-memory mock.
pub struct MessagingService<R: MessagingRepository> {
    /// Underlying messaging repository.
    repo: R,
}

impl<R: MessagingRepository> MessagingService<R> {
    /// Create a new `MessagingService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a one-to-one direct message conversation between two users.
    ///
    /// # Errors
    ///
    /// Returns [`MessagingError::Database`] if the conversation cannot be persisted.
    pub async fn create_dm(
        &self,
        user_a: UserId,
        user_b: UserId,
    ) -> Result<Conversation, MessagingError> {
        let now = Utc::now();
        let conv = Conversation {
            id: ConversationId::new(),
            conversation_type: ConversationType::DirectMessage,
            name: None,
            participants: vec![user_a, user_b],
            created_at: now,
            updated_at: now,
        };
        let created = self.repo.create_conversation(&conv).await?;
        Ok(created)
    }

    /// Create a group chat conversation.
    ///
    /// The `creator` is automatically included in the participants list.
    ///
    /// # Errors
    ///
    /// Returns [`MessagingError::Database`] if the conversation cannot be persisted.
    pub async fn create_group_chat(
        &self,
        creator: UserId,
        participants: Vec<UserId>,
        name: String,
    ) -> Result<Conversation, MessagingError> {
        let now = Utc::now();
        let mut all_participants = participants;
        if !all_participants.contains(&creator) {
            all_participants.insert(0, creator);
        }
        let conv = Conversation {
            id: ConversationId::new(),
            conversation_type: ConversationType::GroupChat,
            name: Some(name),
            participants: all_participants,
            created_at: now,
            updated_at: now,
        };
        let created = self.repo.create_conversation(&conv).await?;
        Ok(created)
    }

    /// Send a message to a conversation.
    ///
    /// Validates that the sender is a participant and that the message body
    /// does not exceed [`MAX_MESSAGE_LENGTH`].
    ///
    /// # Errors
    ///
    /// - [`MessagingError::ConversationNotFound`] if the conversation does not exist.
    /// - [`MessagingError::NotParticipant`] if the sender is not in the conversation.
    /// - [`MessagingError::MessageTooLong`] if the body exceeds the maximum length.
    /// - [`MessagingError::Database`] on persistence failure.
    pub async fn send_message(
        &self,
        conversation_id: ConversationId,
        sender_id: UserId,
        new_msg: NewMessage,
    ) -> Result<Message, MessagingError> {
        // Validate message length.
        if new_msg.body.len() > MAX_MESSAGE_LENGTH {
            return Err(MessagingError::MessageTooLong {
                length: new_msg.body.len(),
                max: MAX_MESSAGE_LENGTH,
            });
        }

        // Find the conversation and verify participant membership.
        let conv = self
            .repo
            .find_conversation_by_id(conversation_id)
            .await?
            .ok_or_else(|| {
                MessagingError::ConversationNotFound(conversation_id.to_string())
            })?;

        if !conv.participants.contains(&sender_id) {
            return Err(MessagingError::NotParticipant(
                conversation_id.to_string(),
            ));
        }

        let now = Utc::now();
        let message = Message {
            id: MessageId::new(),
            conversation_id,
            sender_id,
            body: new_msg.body,
            is_edited: false,
            created_at: now,
        };

        let saved = self.repo.send_message(&message).await?;
        Ok(saved)
    }

    /// Retrieve messages from a conversation.
    ///
    /// Validates that the requesting user is a participant.
    ///
    /// # Errors
    ///
    /// - [`MessagingError::ConversationNotFound`] if the conversation does not exist.
    /// - [`MessagingError::NotParticipant`] if the user is not in the conversation.
    /// - [`MessagingError::Database`] on query failure.
    pub async fn get_messages(
        &self,
        conversation_id: ConversationId,
        user_id: UserId,
        limit: u32,
        before: Option<DateTime<Utc>>,
    ) -> Result<Vec<Message>, MessagingError> {
        let conv = self
            .repo
            .find_conversation_by_id(conversation_id)
            .await?
            .ok_or_else(|| {
                MessagingError::ConversationNotFound(conversation_id.to_string())
            })?;

        if !conv.participants.contains(&user_id) {
            return Err(MessagingError::NotParticipant(
                conversation_id.to_string(),
            ));
        }

        let messages = self
            .repo
            .list_messages(conversation_id, limit, before)
            .await?;
        Ok(messages)
    }

    /// List conversations that a user participates in.
    ///
    /// # Errors
    ///
    /// Returns [`MessagingError::Database`] on query failure.
    pub async fn get_conversations(
        &self,
        user_id: UserId,
        limit: u32,
    ) -> Result<Vec<Conversation>, MessagingError> {
        let conversations = self.repo.list_user_conversations(user_id, limit).await?;
        Ok(conversations)
    }
}
