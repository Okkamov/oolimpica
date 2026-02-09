//! Integration tests for [`SupportService`].
//!
//! Uses an in-memory mock repository backed by `Arc<Mutex<...>>` to verify
//! the service logic without a real database.

use std::sync::{Arc, Mutex};

use ool_db::DbError;
use ool_domain::user::UserId;

use ool_support::error::SupportError;
use ool_support::repository::SupportRepository;
use ool_support::service::SupportService;
use ool_support::types::{
    NewTicket, Ticket, TicketCategory, TicketId, TicketMessage, TicketPriority, TicketStatus,
};

// ── Mock Repository ─────────────────────────────────────────────────────

/// In-memory store for tickets and messages.
#[derive(Clone, Default)]
struct MockRepo {
    tickets: Arc<Mutex<Vec<Ticket>>>,
    messages: Arc<Mutex<Vec<TicketMessage>>>,
}

impl SupportRepository for MockRepo {
    fn create_ticket(
        &self,
        ticket: &Ticket,
    ) -> impl std::future::Future<Output = Result<Ticket, DbError>> + Send {
        let tickets = self.tickets.clone();
        let ticket = ticket.clone();
        async move {
            tickets.lock().unwrap().push(ticket.clone());
            Ok(ticket)
        }
    }

    fn find_ticket_by_id(
        &self,
        id: TicketId,
    ) -> impl std::future::Future<Output = Result<Option<Ticket>, DbError>> + Send {
        let tickets = self.tickets.clone();
        async move {
            let tickets = tickets.lock().unwrap();
            Ok(tickets.iter().find(|t| t.id == id).cloned())
        }
    }

    fn list_tickets(
        &self,
        user_id: Option<UserId>,
        status: Option<TicketStatus>,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<Ticket>, DbError>> + Send {
        let tickets = self.tickets.clone();
        async move {
            let tickets = tickets.lock().unwrap();
            let result: Vec<_> = tickets
                .iter()
                .filter(|t| user_id.is_none_or(|uid| t.user_id == uid))
                .filter(|t| status.is_none_or(|s| t.status == s))
                .take(limit as usize)
                .cloned()
                .collect();
            Ok(result)
        }
    }

    fn update_ticket(
        &self,
        ticket: &Ticket,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send {
        let tickets = self.tickets.clone();
        let updated = ticket.clone();
        async move {
            let mut tickets = tickets.lock().unwrap();
            if let Some(existing) = tickets.iter_mut().find(|t| t.id == updated.id) {
                *existing = updated;
                Ok(())
            } else {
                Err(DbError::NotFound(format!("ticket {}", updated.id)))
            }
        }
    }

    fn create_message(
        &self,
        msg: &TicketMessage,
    ) -> impl std::future::Future<Output = Result<TicketMessage, DbError>> + Send {
        let messages = self.messages.clone();
        let msg = msg.clone();
        async move {
            messages.lock().unwrap().push(msg.clone());
            Ok(msg)
        }
    }

    fn list_messages(
        &self,
        ticket_id: TicketId,
    ) -> impl std::future::Future<Output = Result<Vec<TicketMessage>, DbError>> + Send {
        let messages = self.messages.clone();
        async move {
            let messages = messages.lock().unwrap();
            let result: Vec<_> = messages
                .iter()
                .filter(|m| m.ticket_id == ticket_id)
                .cloned()
                .collect();
            Ok(result)
        }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Build a service backed by a fresh mock repository.
fn make_service() -> SupportService<MockRepo> {
    SupportService::new(MockRepo::default())
}

/// Build a default [`NewTicket`] for tests.
fn sample_new_ticket() -> NewTicket {
    NewTicket {
        category: TicketCategory::TechnicalBug,
        priority: TicketPriority::Normal,
        subject: "App crashes on login".into(),
        body: "When I try to log in, the app crashes immediately.".into(),
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn create_ticket() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .expect("create_ticket should succeed");

        assert_eq!(ticket.status, TicketStatus::Open);
        assert_eq!(ticket.user_id, user);
        assert_eq!(ticket.subject, "App crashes on login");
        assert_eq!(ticket.category, TicketCategory::TechnicalBug);
        assert_eq!(ticket.priority, TicketPriority::Normal);
        assert!(ticket.assigned_agent_id.is_none());
        assert!(ticket.resolved_at.is_none());
    });
}

#[test]
fn assign_agent() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();
        let agent = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .unwrap();

        service
            .assign_agent(ticket.id, agent)
            .await
            .expect("assign_agent should succeed");

        let updated = service.get_ticket(ticket.id).await.unwrap();
        assert_eq!(updated.status, TicketStatus::InProgress);
        assert_eq!(updated.assigned_agent_id, Some(agent));
    });
}

#[test]
fn reply_to_ticket() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();
        let agent = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .unwrap();

        // Agent replies to the ticket.
        let message = service
            .reply(ticket.id, agent, "Looking into this now.".into(), false)
            .await
            .expect("reply should succeed");

        assert_eq!(message.ticket_id, ticket.id);
        assert_eq!(message.author_id, agent);
        assert_eq!(message.body, "Looking into this now.");
        assert!(!message.is_internal);
    });
}

#[test]
fn resolve_ticket() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .unwrap();

        service
            .resolve(ticket.id)
            .await
            .expect("resolve should succeed");

        let updated = service.get_ticket(ticket.id).await.unwrap();
        assert_eq!(updated.status, TicketStatus::Resolved);
        assert!(updated.resolved_at.is_some());
    });
}

#[test]
fn close_ticket() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .unwrap();

        service
            .close(ticket.id)
            .await
            .expect("close should succeed");

        let updated = service.get_ticket(ticket.id).await.unwrap();
        assert_eq!(updated.status, TicketStatus::Closed);
        assert!(updated.resolved_at.is_some());
    });
}

#[test]
fn reopen_ticket() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .unwrap();

        // Resolve, then reopen.
        service.resolve(ticket.id).await.unwrap();

        service
            .reopen(ticket.id)
            .await
            .expect("reopen should succeed on a resolved ticket");

        let updated = service.get_ticket(ticket.id).await.unwrap();
        assert_eq!(updated.status, TicketStatus::Open);
        assert!(updated.resolved_at.is_none());
    });
}

#[test]
fn cannot_close_already_closed_ticket() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user = UserId::new();

        let ticket = service
            .create_ticket(user, sample_new_ticket())
            .await
            .unwrap();

        // Close the ticket.
        service.close(ticket.id).await.unwrap();

        // Attempting to close again must fail.
        let err = service
            .close(ticket.id)
            .await
            .expect_err("should not be able to close an already-closed ticket");

        assert!(
            matches!(err, SupportError::AlreadyClosed(_)),
            "expected AlreadyClosed, got: {err:?}",
        );
    });
}

#[test]
fn list_tickets_with_filter() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let user_a = UserId::new();
        let user_b = UserId::new();

        // User A creates two tickets.
        let t1 = service
            .create_ticket(user_a, sample_new_ticket())
            .await
            .unwrap();
        let _t2 = service
            .create_ticket(
                user_a,
                NewTicket {
                    category: TicketCategory::Billing,
                    priority: TicketPriority::High,
                    subject: "Billing issue".into(),
                    body: "I was charged twice.".into(),
                },
            )
            .await
            .unwrap();

        // User B creates one ticket.
        let _t3 = service
            .create_ticket(user_b, sample_new_ticket())
            .await
            .unwrap();

        // Close the first ticket.
        service.close(t1.id).await.unwrap();

        // List all open tickets — should be 2 (one from user A, one from user B).
        let open_tickets = service
            .list_tickets(None, Some(TicketStatus::Open), 50)
            .await
            .unwrap();
        assert_eq!(open_tickets.len(), 2, "expected 2 open tickets");

        // List user A's tickets — should be 2 (one open, one closed).
        let user_a_tickets = service.list_tickets(Some(user_a), None, 50).await.unwrap();
        assert_eq!(user_a_tickets.len(), 2, "expected 2 tickets for user A");

        // List closed tickets — should be 1.
        let closed_tickets = service
            .list_tickets(None, Some(TicketStatus::Closed), 50)
            .await
            .unwrap();
        assert_eq!(closed_tickets.len(), 1, "expected 1 closed ticket");
        assert_eq!(closed_tickets[0].id, t1.id);
    });
}
