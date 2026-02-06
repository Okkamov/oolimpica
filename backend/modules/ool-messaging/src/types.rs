//! Messaging-specific domain types.
//!
//! Defines strongly-typed identifiers, conversation kinds, and message
//! structures used throughout the messaging module.

use chrono::{DateTime, Utc};
use ool_domain::UserId;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

// ── Maximum message body length ─────────────────────────────────────────

/// Maximum allowed length (in bytes) for a message body.
pub const MAX_MESSAGE_LENGTH: usize = 4096;

// ── ConversationId ──────────────────────────────────────────────────────

/// Strongly-typed conversation identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConversationId(pub Uuid);

impl ConversationId {
    /// Create a new time-ordered conversation ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) conversation ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for ConversationId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ConversationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ConversationId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── MessageId ───────────────────────────────────────────────────────────

/// Strongly-typed message identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageId(pub Uuid);

impl MessageId {
    /// Create a new time-ordered message ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) message ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for MessageId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for MessageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for MessageId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── ConversationType ────────────────────────────────────────────────────

/// The kind of conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationType {
    /// A private one-to-one direct message.
    DirectMessage,
    /// A multi-participant group chat.
    GroupChat,
    /// A chat bound to a specific activity.
    ActivityChat,
}

// ── Conversation ────────────────────────────────────────────────────────

/// A messaging conversation (DM, group chat, or activity chat).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    /// Unique conversation identifier.
    pub id: ConversationId,
    /// The type of conversation.
    pub conversation_type: ConversationType,
    /// Human-readable name. `None` for direct messages.
    pub name: Option<String>,
    /// Users participating in this conversation.
    pub participants: Vec<UserId>,
    /// When the conversation was created.
    pub created_at: DateTime<Utc>,
    /// When the conversation was last updated.
    pub updated_at: DateTime<Utc>,
}

// ── Message ─────────────────────────────────────────────────────────────

/// A single message within a conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Unique message identifier.
    pub id: MessageId,
    /// The conversation this message belongs to.
    pub conversation_id: ConversationId,
    /// The user who sent the message.
    pub sender_id: UserId,
    /// The message body text.
    pub body: String,
    /// Whether the message has been edited after sending.
    pub is_edited: bool,
    /// When the message was created.
    pub created_at: DateTime<Utc>,
}

// ── NewMessage ──────────────────────────────────────────────────────────

/// Data required to send a new message (before server-side enrichment).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewMessage {
    /// The message body text.
    pub body: String,
}
