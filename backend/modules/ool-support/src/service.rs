//! Core support service — ticket lifecycle, agent assignment, and messaging.

use chrono::Utc;
use ool_domain::user::UserId;

use crate::error::SupportError;
use crate::repository::SupportRepository;
use crate::types::{
    NewTicket, Ticket, TicketId, TicketMessage, TicketMessageId, TicketStatus,
};

/// Service for managing the support ticket lifecycle.
///
/// Handles ticket creation, agent assignment, replies, resolution,
/// closure, and reopening.
pub struct SupportService<R: SupportRepository> {
    repo: R,
}

impl<R: SupportRepository> SupportService<R> {
    /// Create a new `SupportService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a new support ticket with an initial message.
    ///
    /// The ticket starts in [`TicketStatus::Open`] status.
    pub async fn create_ticket(
        &self,
        user_id: UserId,
        new_ticket: NewTicket,
    ) -> Result<Ticket, SupportError> {
        let now = Utc::now();
        let ticket_id = TicketId::new();

        let ticket = Ticket {
            id: ticket_id,
            user_id,
            assigned_agent_id: None,
            category: new_ticket.category,
            priority: new_ticket.priority,
            status: TicketStatus::Open,
            subject: new_ticket.subject,
            created_at: now,
            updated_at: now,
            resolved_at: None,
        };

        let ticket = self
            .repo
            .create_ticket(&ticket)
            .await
            .map_err(SupportError::Database)?;

        // Create the initial message from the user.
        let initial_message = TicketMessage {
            id: TicketMessageId::new(),
            ticket_id,
            author_id: user_id,
            body: new_ticket.body,
            is_internal: false,
            created_at: now,
        };

        self.repo
            .create_message(&initial_message)
            .await
            .map_err(SupportError::Database)?;

        Ok(ticket)
    }

    /// Retrieve a single ticket by its ID.
    pub async fn get_ticket(
        &self,
        ticket_id: TicketId,
    ) -> Result<Ticket, SupportError> {
        self.repo
            .find_ticket_by_id(ticket_id)
            .await
            .map_err(SupportError::Database)?
            .ok_or_else(|| SupportError::TicketNotFound(ticket_id.to_string()))
    }

    /// List tickets with optional filters.
    pub async fn list_tickets(
        &self,
        user_id: Option<UserId>,
        status: Option<TicketStatus>,
        limit: u32,
    ) -> Result<Vec<Ticket>, SupportError> {
        self.repo
            .list_tickets(user_id, status, limit)
            .await
            .map_err(SupportError::Database)
    }

    /// Assign an agent to a ticket and transition to [`TicketStatus::InProgress`].
    ///
    /// Only tickets in [`TicketStatus::Open`] or [`TicketStatus::InProgress`]
    /// (re-assignment) can be assigned.
    pub async fn assign_agent(
        &self,
        ticket_id: TicketId,
        agent_id: UserId,
    ) -> Result<(), SupportError> {
        let mut ticket = self.get_ticket(ticket_id).await?;
        Self::ensure_not_closed(&ticket)?;

        ticket.assigned_agent_id = Some(agent_id);
        ticket.status = TicketStatus::InProgress;
        ticket.updated_at = Utc::now();

        self.repo
            .update_ticket(&ticket)
            .await
            .map_err(SupportError::Database)?;

        Ok(())
    }

    /// Add a reply (or internal note) to a ticket.
    ///
    /// If the ticket is in [`TicketStatus::WaitingOnUser`] and the author is
    /// the ticket owner, transitions back to [`TicketStatus::InProgress`].
    pub async fn reply(
        &self,
        ticket_id: TicketId,
        author_id: UserId,
        body: String,
        is_internal: bool,
    ) -> Result<TicketMessage, SupportError> {
        let mut ticket = self.get_ticket(ticket_id).await?;
        Self::ensure_not_closed(&ticket)?;

        let message = TicketMessage {
            id: TicketMessageId::new(),
            ticket_id,
            author_id,
            body,
            is_internal,
            created_at: Utc::now(),
        };

        let message = self
            .repo
            .create_message(&message)
            .await
            .map_err(SupportError::Database)?;

        // If the user replies while the ticket is waiting on them,
        // transition back to InProgress.
        if ticket.status == TicketStatus::WaitingOnUser && ticket.user_id == author_id {
            ticket.status = TicketStatus::InProgress;
            ticket.updated_at = Utc::now();
            self.repo
                .update_ticket(&ticket)
                .await
                .map_err(SupportError::Database)?;
        }

        Ok(message)
    }

    /// Resolve a ticket, marking it as [`TicketStatus::Resolved`].
    pub async fn resolve(
        &self,
        ticket_id: TicketId,
    ) -> Result<(), SupportError> {
        let mut ticket = self.get_ticket(ticket_id).await?;
        Self::ensure_not_closed(&ticket)?;

        ticket.status = TicketStatus::Resolved;
        ticket.resolved_at = Some(Utc::now());
        ticket.updated_at = Utc::now();

        self.repo
            .update_ticket(&ticket)
            .await
            .map_err(SupportError::Database)?;

        Ok(())
    }

    /// Close a ticket, marking it as [`TicketStatus::Closed`].
    ///
    /// Returns [`SupportError::AlreadyClosed`] if the ticket is already closed.
    pub async fn close(
        &self,
        ticket_id: TicketId,
    ) -> Result<(), SupportError> {
        let mut ticket = self.get_ticket(ticket_id).await?;
        Self::ensure_not_closed(&ticket)?;

        ticket.status = TicketStatus::Closed;
        ticket.updated_at = Utc::now();
        if ticket.resolved_at.is_none() {
            ticket.resolved_at = Some(Utc::now());
        }

        self.repo
            .update_ticket(&ticket)
            .await
            .map_err(SupportError::Database)?;

        Ok(())
    }

    /// Reopen a ticket, transitioning it back to [`TicketStatus::Open`].
    ///
    /// Only tickets in [`TicketStatus::Resolved`] or [`TicketStatus::Closed`]
    /// can be reopened.
    pub async fn reopen(
        &self,
        ticket_id: TicketId,
    ) -> Result<(), SupportError> {
        let mut ticket = self.get_ticket(ticket_id).await?;

        match ticket.status {
            TicketStatus::Resolved | TicketStatus::Closed => {}
            _ => {
                return Err(SupportError::AlreadyClosed(format!(
                    "ticket {} has status {}, only Resolved or Closed tickets can be reopened",
                    ticket.id, ticket.status,
                )));
            }
        }

        ticket.status = TicketStatus::Open;
        ticket.resolved_at = None;
        ticket.updated_at = Utc::now();

        self.repo
            .update_ticket(&ticket)
            .await
            .map_err(SupportError::Database)?;

        Ok(())
    }

    /// List all messages for a ticket, ordered by creation time.
    pub async fn list_messages(
        &self,
        ticket_id: TicketId,
    ) -> Result<Vec<TicketMessage>, SupportError> {
        self.repo
            .list_messages(ticket_id)
            .await
            .map_err(SupportError::Database)
    }

    // ── Helpers ─────────────────────────────────────────────────────

    /// Ensure a ticket is not in the [`TicketStatus::Closed`] terminal state.
    fn ensure_not_closed(ticket: &Ticket) -> Result<(), SupportError> {
        if ticket.status == TicketStatus::Closed {
            return Err(SupportError::AlreadyClosed(format!(
                "ticket {} is closed",
                ticket.id,
            )));
        }
        Ok(())
    }
}
