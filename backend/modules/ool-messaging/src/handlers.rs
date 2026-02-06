//! HTTP handler DTOs for the messaging module.
//!
//! These types are used for serialization/deserialization at the API boundary.
//! Actual Axum handlers will be added when the gateway integration is wired up.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Request DTOs ────────────────────────────────────────────────────────

/// Request body for creating a direct message conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDmRequest {
    /// The other user to start a DM with.
    pub other_user_id: Uuid,
}

/// Request body for creating a group chat conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateGroupChatRequest {
    /// Display name for the group chat.
    pub name: String,
    /// Initial participants (the creator is added automatically).
    pub participant_ids: Vec<Uuid>,
}

/// Request body for sending a message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessageRequest {
    /// The message body text.
    pub body: String,
}

/// Query parameters for listing messages with cursor-based pagination.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListMessagesQuery {
    /// Maximum number of messages to return.
    pub limit: Option<u32>,
    /// Only return messages created before this timestamp.
    pub before: Option<DateTime<Utc>>,
}

/// Query parameters for listing conversations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListConversationsQuery {
    /// Maximum number of conversations to return.
    pub limit: Option<u32>,
}

// ── Response DTOs ───────────────────────────────────────────────────────

/// Response representing a conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationResponse {
    /// The conversation identifier.
    pub id: Uuid,
    /// The type of conversation.
    pub conversation_type: String,
    /// Human-readable name (absent for DMs).
    pub name: Option<String>,
    /// User IDs of the participants.
    pub participant_ids: Vec<Uuid>,
    /// When the conversation was created.
    pub created_at: DateTime<Utc>,
    /// When the conversation was last updated.
    pub updated_at: DateTime<Utc>,
}

/// Response representing a single message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageResponse {
    /// The message identifier.
    pub id: Uuid,
    /// The conversation this message belongs to.
    pub conversation_id: Uuid,
    /// The sender's user identifier.
    pub sender_id: Uuid,
    /// The message body text.
    pub body: String,
    /// Whether the message has been edited.
    pub is_edited: bool,
    /// When the message was created.
    pub created_at: DateTime<Utc>,
}
