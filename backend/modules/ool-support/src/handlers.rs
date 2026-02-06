//! HTTP Data Transfer Objects for the support API.
//!
//! These DTOs decouple the wire format from internal domain types so the
//! HTTP contract can evolve independently.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use ool_domain::user::UserId;

use crate::types::{
    Ticket, TicketCategory, TicketId, TicketMessage, TicketMessageId, TicketPriority,
    TicketStatus,
};

// ── Request DTOs ────────────────────────────────────────────────────────

/// Request body for creating a new support ticket.
#[derive(Debug, Deserialize)]
pub struct CreateTicketRequest {
    /// Ticket category.
    pub category: TicketCategory,
    /// Ticket priority.
    pub priority: TicketPriority,
    /// Short description of the issue.
    pub subject: String,
    /// Initial message body.
    pub body: String,
}

/// Request body for replying to a ticket.
#[derive(Debug, Deserialize)]
pub struct ReplyRequest {
    /// Message body text.
    pub body: String,
    /// Whether this is an internal note (not visible to the user).
    #[serde(default)]
    pub is_internal: bool,
}

/// Request body for assigning an agent to a ticket.
#[derive(Debug, Deserialize)]
pub struct AssignAgentRequest {
    /// The agent to assign.
    pub agent_id: Uuid,
}

/// Query parameters for listing tickets.
#[derive(Debug, Deserialize)]
pub struct ListTicketsQuery {
    /// Filter by the ticket owner.
    pub user_id: Option<Uuid>,
    /// Filter by ticket status.
    pub status: Option<TicketStatus>,
    /// Maximum number of results (defaults to 50).
    pub limit: Option<u32>,
}

// ── Response DTOs ───────────────────────────────────────────────────────

/// Response body representing a single support ticket.
#[derive(Debug, Serialize)]
pub struct TicketResponse {
    /// Ticket identifier.
    pub id: TicketId,
    /// The user who created the ticket.
    pub user_id: UserId,
    /// The assigned agent, if any.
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

impl From<Ticket> for TicketResponse {
    fn from(t: Ticket) -> Self {
        Self {
            id: t.id,
            user_id: t.user_id,
            assigned_agent_id: t.assigned_agent_id,
            category: t.category,
            priority: t.priority,
            status: t.status,
            subject: t.subject,
            created_at: t.created_at,
            updated_at: t.updated_at,
            resolved_at: t.resolved_at,
        }
    }
}

/// Response body for a paginated list of tickets.
#[derive(Debug, Serialize)]
pub struct ListTicketsResponse {
    /// The matching tickets.
    pub tickets: Vec<TicketResponse>,
}

/// Response body representing a single ticket message.
#[derive(Debug, Serialize)]
pub struct TicketMessageResponse {
    /// Message identifier.
    pub id: TicketMessageId,
    /// The ticket this message belongs to.
    pub ticket_id: TicketId,
    /// The author of the message.
    pub author_id: UserId,
    /// Message body text.
    pub body: String,
    /// Whether this is an internal note.
    pub is_internal: bool,
    /// When the message was created.
    pub created_at: DateTime<Utc>,
}

impl From<TicketMessage> for TicketMessageResponse {
    fn from(m: TicketMessage) -> Self {
        Self {
            id: m.id,
            ticket_id: m.ticket_id,
            author_id: m.author_id,
            body: m.body,
            is_internal: m.is_internal,
            created_at: m.created_at,
        }
    }
}

/// Response body for a list of ticket messages.
#[derive(Debug, Serialize)]
pub struct ListMessagesResponse {
    /// The messages in the ticket thread.
    pub messages: Vec<TicketMessageResponse>,
}
