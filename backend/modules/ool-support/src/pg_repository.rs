//! PostgreSQL-backed implementation of [`SupportRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `support` schema.

use chrono::{DateTime, Utc};
use ool_db::pool::DbPool;
use ool_db::DbError;
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

use crate::repository::SupportRepository;
use crate::types::{
    Ticket, TicketCategory, TicketId, TicketMessage, TicketMessageId, TicketPriority, TicketStatus,
};

/// PostgreSQL implementation of the [`SupportRepository`] trait.
///
/// Operates against the `support.tickets` and `support.ticket_messages`
/// tables using `sqlx::PgPool`.
pub struct PgSupportRepository {
    /// The connection pool used for all database operations.
    pool: DbPool,
}

impl PgSupportRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Convert a [`TicketStatus`] to its database TEXT representation.
fn status_to_text(status: TicketStatus) -> &'static str {
    match status {
        TicketStatus::Open => "open",
        TicketStatus::InProgress => "in_progress",
        TicketStatus::WaitingOnUser => "waiting_on_user",
        TicketStatus::Resolved => "resolved",
        TicketStatus::Closed => "closed",
    }
}

/// Parse a database TEXT value into a [`TicketStatus`].
fn text_to_status(text: &str) -> Result<TicketStatus, DbError> {
    match text {
        "open" => Ok(TicketStatus::Open),
        "in_progress" => Ok(TicketStatus::InProgress),
        "waiting_on_user" => Ok(TicketStatus::WaitingOnUser),
        "resolved" => Ok(TicketStatus::Resolved),
        "closed" => Ok(TicketStatus::Closed),
        other => Err(DbError::Query(format!("unknown ticket status: {other}"))),
    }
}

/// Convert a [`TicketPriority`] to its database TEXT representation.
fn priority_to_text(priority: TicketPriority) -> &'static str {
    match priority {
        TicketPriority::Low => "low",
        TicketPriority::Normal => "normal",
        TicketPriority::High => "high",
        TicketPriority::Critical => "critical",
    }
}

/// Parse a database TEXT value into a [`TicketPriority`].
fn text_to_priority(text: &str) -> Result<TicketPriority, DbError> {
    match text {
        "low" => Ok(TicketPriority::Low),
        "normal" => Ok(TicketPriority::Normal),
        "high" => Ok(TicketPriority::High),
        "critical" => Ok(TicketPriority::Critical),
        other => Err(DbError::Query(format!(
            "unknown ticket priority: {other}"
        ))),
    }
}

/// Convert a [`TicketCategory`] to its database TEXT representation.
fn category_to_text(category: TicketCategory) -> &'static str {
    match category {
        TicketCategory::AccountIssue => "account_issue",
        TicketCategory::TechnicalBug => "technical_bug",
        TicketCategory::FeatureRequest => "feature_request",
        TicketCategory::Billing => "billing",
        TicketCategory::Other => "other",
    }
}

/// Parse a database TEXT value into a [`TicketCategory`].
///
/// Returns `None` when the value is not recognised, allowing the caller
/// to fall back to a default.
fn text_to_category(text: &str) -> Option<TicketCategory> {
    match text {
        "account_issue" => Some(TicketCategory::AccountIssue),
        "technical_bug" => Some(TicketCategory::TechnicalBug),
        "feature_request" => Some(TicketCategory::FeatureRequest),
        "billing" => Some(TicketCategory::Billing),
        "other" => Some(TicketCategory::Other),
        _ => None,
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `support.tickets` into a [`Ticket`].
///
/// The `category` is recovered from the `description` column where it is
/// stored as a snake_case text tag.
fn map_ticket_row(row: &sqlx::postgres::PgRow) -> Result<Ticket, DbError> {
    let status_text: String = row.try_get("status").map_err(sqlx::Error::from)?;
    let priority_text: String = row.try_get("priority").map_err(sqlx::Error::from)?;
    let description: Option<String> = row.try_get("description").map_err(sqlx::Error::from)?;

    let category = description
        .as_deref()
        .and_then(text_to_category)
        .unwrap_or(TicketCategory::Other);

    Ok(Ticket {
        id: TicketId(
            row.try_get::<Uuid, _>("id")
                .map_err(sqlx::Error::from)?,
        ),
        user_id: UserId(
            row.try_get::<Uuid, _>("reporter_id")
                .map_err(sqlx::Error::from)?,
        ),
        assigned_agent_id: row
            .try_get::<Option<Uuid>, _>("assigned_to")
            .map_err(sqlx::Error::from)?
            .map(UserId),
        category,
        priority: text_to_priority(&priority_text)?,
        status: text_to_status(&status_text)?,
        subject: row.try_get("subject").map_err(sqlx::Error::from)?,
        created_at: row
            .try_get::<DateTime<Utc>, _>("created_at")
            .map_err(sqlx::Error::from)?,
        updated_at: row
            .try_get::<DateTime<Utc>, _>("updated_at")
            .map_err(sqlx::Error::from)?,
        resolved_at: None, // not stored in the database
    })
}

/// Map a [`sqlx::postgres::PgRow`] from `support.ticket_messages` into a [`TicketMessage`].
fn map_message_row(row: &sqlx::postgres::PgRow) -> Result<TicketMessage, DbError> {
    Ok(TicketMessage {
        id: TicketMessageId(
            row.try_get::<Uuid, _>("id")
                .map_err(sqlx::Error::from)?,
        ),
        ticket_id: TicketId(
            row.try_get::<Uuid, _>("ticket_id")
                .map_err(sqlx::Error::from)?,
        ),
        author_id: UserId(
            row.try_get::<Uuid, _>("sender_id")
                .map_err(sqlx::Error::from)?,
        ),
        body: row.try_get("content").map_err(sqlx::Error::from)?,
        is_internal: row.try_get("is_internal").map_err(sqlx::Error::from)?,
        created_at: row
            .try_get::<DateTime<Utc>, _>("created_at")
            .map_err(sqlx::Error::from)?,
    })
}

// ── Trait Implementation ───────────────────────────────────────────────

impl SupportRepository for PgSupportRepository {
    /// Insert a new ticket into `support.tickets`.
    ///
    /// The `category` is stored in the `description` column and
    /// `priority` / `status` are persisted as lower-case text.
    async fn create_ticket(&self, ticket: &Ticket) -> Result<Ticket, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO support.tickets
                (id, reporter_id, assigned_to, subject, description,
                 priority, status, level, created_at, updated_at)
            VALUES
                ($1, $2, $3, $4, $5, $6, $7, 0, NOW(), NOW())
            RETURNING
                id, reporter_id, assigned_to, subject, description,
                priority, status, created_at, updated_at
            "#,
        )
        .bind(ticket.id.0)
        .bind(ticket.user_id.0)
        .bind(ticket.assigned_agent_id.map(|u| u.0))
        .bind(&ticket.subject)
        .bind(category_to_text(ticket.category))
        .bind(priority_to_text(ticket.priority))
        .bind(status_to_text(ticket.status))
        .fetch_one(self.pool.inner())
        .await?;

        map_ticket_row(&row)
    }

    /// Look up a ticket by its primary key.
    ///
    /// Returns `Ok(None)` when no matching row exists.
    async fn find_ticket_by_id(&self, id: TicketId) -> Result<Option<Ticket>, DbError> {
        let maybe_row = sqlx::query(
            r#"
            SELECT id, reporter_id, assigned_to, subject, description,
                   priority, status, created_at, updated_at
            FROM support.tickets
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => Ok(Some(map_ticket_row(&row)?)),
            None => Ok(None),
        }
    }

    /// List tickets matching optional user and status filters.
    ///
    /// Builds a dynamic `WHERE` clause.  Results are ordered by creation
    /// time (newest first) and limited to `limit` rows.
    async fn list_tickets(
        &self,
        user_id: Option<UserId>,
        status: Option<TicketStatus>,
        limit: u32,
    ) -> Result<Vec<Ticket>, DbError> {
        let mut builder = sqlx::QueryBuilder::<sqlx::Postgres>::new(
            "SELECT id, reporter_id, assigned_to, subject, description, \
                    priority, status, created_at, updated_at \
             FROM support.tickets WHERE TRUE",
        );

        if let Some(uid) = user_id {
            builder.push(" AND reporter_id = ");
            builder.push_bind(uid.0);
        }

        if let Some(st) = status {
            builder.push(" AND status = ");
            builder.push_bind(status_to_text(st));
        }

        builder.push(" ORDER BY created_at DESC LIMIT ");
        builder.push_bind(limit as i64);

        let rows = builder.build().fetch_all(self.pool.inner()).await?;

        rows.iter().map(map_ticket_row).collect()
    }

    /// Update an existing ticket.
    ///
    /// Only `assigned_to`, `status`, `priority`, and `updated_at` are modified.
    async fn update_ticket(&self, ticket: &Ticket) -> Result<(), DbError> {
        let result = sqlx::query(
            r#"
            UPDATE support.tickets
            SET assigned_to = $1,
                status      = $2,
                priority    = $3,
                updated_at  = NOW()
            WHERE id = $4
            "#,
        )
        .bind(ticket.assigned_agent_id.map(|u| u.0))
        .bind(status_to_text(ticket.status))
        .bind(priority_to_text(ticket.priority))
        .bind(ticket.id.0)
        .execute(self.pool.inner())
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!(
                "ticket {} not found",
                ticket.id
            )));
        }

        Ok(())
    }

    /// Insert a new message into `support.ticket_messages`.
    async fn create_message(&self, msg: &TicketMessage) -> Result<TicketMessage, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO support.ticket_messages
                (id, ticket_id, sender_id, content, is_internal, created_at)
            VALUES
                ($1, $2, $3, $4, $5, NOW())
            RETURNING
                id, ticket_id, sender_id, content, is_internal, created_at
            "#,
        )
        .bind(msg.id.0)
        .bind(msg.ticket_id.0)
        .bind(msg.author_id.0)
        .bind(&msg.body)
        .bind(msg.is_internal)
        .fetch_one(self.pool.inner())
        .await?;

        map_message_row(&row)
    }

    /// List all messages for a ticket, ordered by creation time ascending.
    async fn list_messages(
        &self,
        ticket_id: TicketId,
    ) -> Result<Vec<TicketMessage>, DbError> {
        let rows = sqlx::query(
            r#"
            SELECT id, ticket_id, sender_id, content, is_internal, created_at
            FROM support.ticket_messages
            WHERE ticket_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(ticket_id.0)
        .fetch_all(self.pool.inner())
        .await?;

        rows.iter().map(map_message_row).collect()
    }
}
