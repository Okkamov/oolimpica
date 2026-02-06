//! Repository trait for support ticket persistence.

use ool_db::DbError;
use ool_domain::user::UserId;

use crate::types::{Ticket, TicketId, TicketMessage, TicketStatus};

/// Persistence layer for support tickets and messages.
pub trait SupportRepository: Send + Sync {
    /// Persist a new ticket and return the stored entity.
    fn create_ticket(
        &self,
        ticket: &Ticket,
    ) -> impl std::future::Future<Output = Result<Ticket, DbError>> + Send;

    /// Look up a single ticket by its ID.
    fn find_ticket_by_id(
        &self,
        id: TicketId,
    ) -> impl std::future::Future<Output = Result<Option<Ticket>, DbError>> + Send;

    /// List tickets matching the given filters.
    ///
    /// - `user_id`: if set, only return tickets belonging to that user.
    /// - `status`: if set, only return tickets with that status.
    /// - `limit`: maximum number of results to return.
    fn list_tickets(
        &self,
        user_id: Option<UserId>,
        status: Option<TicketStatus>,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<Ticket>, DbError>> + Send;

    /// Update an existing ticket in the store.
    fn update_ticket(
        &self,
        ticket: &Ticket,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;

    /// Persist a new ticket message and return the stored entity.
    fn create_message(
        &self,
        msg: &TicketMessage,
    ) -> impl std::future::Future<Output = Result<TicketMessage, DbError>> + Send;

    /// List all messages for a given ticket, ordered by creation time.
    fn list_messages(
        &self,
        ticket_id: TicketId,
    ) -> impl std::future::Future<Output = Result<Vec<TicketMessage>, DbError>> + Send;
}
