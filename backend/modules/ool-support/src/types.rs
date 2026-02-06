//! Support-specific domain types.
//!
//! Defines tickets, messages, statuses, priorities, and categories
//! used throughout the support module.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use ool_domain::user::UserId;

// ── TicketId ────────────────────────────────────────────────────────────

/// Strongly-typed ticket identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TicketId(pub Uuid);

impl TicketId {
    /// Create a new time-ordered ticket ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) ticket ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for TicketId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TicketId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for TicketId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── TicketMessageId ─────────────────────────────────────────────────────

/// Strongly-typed ticket message identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TicketMessageId(pub Uuid);

impl TicketMessageId {
    /// Create a new time-ordered message ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) message ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for TicketMessageId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TicketMessageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for TicketMessageId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── Enums ───────────────────────────────────────────────────────────────

/// Current status of a support ticket.
///
/// State transitions:
/// - `Open` → `InProgress` (on agent assignment)
/// - `InProgress` → `WaitingOnUser` | `Resolved`
/// - `WaitingOnUser` → `InProgress`
/// - `Resolved` → `Closed` | `Open` (reopen)
/// - `Closed` is terminal except for reopen → `Open`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    /// Ticket is open and awaiting agent assignment.
    Open,
    /// An agent is actively working on the ticket.
    InProgress,
    /// The agent is waiting for additional information from the user.
    WaitingOnUser,
    /// The issue has been resolved but the ticket is not yet closed.
    Resolved,
    /// The ticket is closed (terminal state, except reopen).
    Closed,
}

impl fmt::Display for TicketStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Open => "open",
            Self::InProgress => "in_progress",
            Self::WaitingOnUser => "waiting_on_user",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
        };
        write!(f, "{s}")
    }
}

/// Priority level of a support ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketPriority {
    /// Low priority — non-urgent issues.
    Low,
    /// Normal priority — standard support requests.
    Normal,
    /// High priority — important issues requiring timely attention.
    High,
    /// Critical priority — urgent issues affecting core functionality.
    Critical,
}

/// Category of a support ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketCategory {
    /// Account-related issues (login, profile, etc.).
    AccountIssue,
    /// Bug reports and technical problems.
    TechnicalBug,
    /// Feature requests and suggestions.
    FeatureRequest,
    /// Billing and payment issues.
    Billing,
    /// Anything that doesn't fit other categories.
    Other,
}

// ── Structs ─────────────────────────────────────────────────────────────

/// A support ticket.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticket {
    /// Unique ticket identifier.
    pub id: TicketId,
    /// The user who created the ticket.
    pub user_id: UserId,
    /// The agent assigned to the ticket, if any.
    pub assigned_agent_id: Option<UserId>,
    /// Ticket category.
    pub category: TicketCategory,
    /// Ticket priority.
    pub priority: TicketPriority,
    /// Current ticket status.
    pub status: TicketStatus,
    /// Short description of the issue.
    pub subject: String,
    /// When the ticket was created.
    pub created_at: DateTime<Utc>,
    /// When the ticket was last updated.
    pub updated_at: DateTime<Utc>,
    /// When the ticket was resolved (if applicable).
    pub resolved_at: Option<DateTime<Utc>>,
}

/// Data required to create a new support ticket.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTicket {
    /// Ticket category.
    pub category: TicketCategory,
    /// Ticket priority.
    pub priority: TicketPriority,
    /// Short description of the issue.
    pub subject: String,
    /// Initial message body.
    pub body: String,
}

/// A message within a support ticket thread.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketMessage {
    /// Unique message identifier.
    pub id: TicketMessageId,
    /// The ticket this message belongs to.
    pub ticket_id: TicketId,
    /// The user or agent who authored the message.
    pub author_id: UserId,
    /// Message body text.
    pub body: String,
    /// Whether this is an internal note (not visible to the user).
    pub is_internal: bool,
    /// When the message was created.
    pub created_at: DateTime<Utc>,
}
