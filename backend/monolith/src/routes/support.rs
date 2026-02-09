//! Route handlers for the support module: ticket lifecycle, agent
//! assignment, replies, and message history.

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde_json::{Value, json};
use uuid::Uuid;

use ool_domain::user::UserId;
use ool_support::error::SupportError;
use ool_support::handlers::{
    AssignAgentRequest, CreateTicketRequest, ListMessagesResponse, ListTicketsQuery,
    ListTicketsResponse, ReplyRequest, TicketMessageResponse, TicketResponse,
};
use ool_support::types::{NewTicket, TicketId};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

#[allow(dead_code)]
fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

/// Map a [`SupportError`] to the appropriate HTTP status code and JSON body.
fn support_error(e: SupportError) -> ApiError {
    let (status, msg) = match &e {
        SupportError::TicketNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        SupportError::AlreadyClosed(_) => (StatusCode::CONFLICT, e.to_string()),
        SupportError::Unauthorized(_) => (StatusCode::FORBIDDEN, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/support` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/tickets", post(create_ticket).get(list_tickets))
        .route("/tickets/{ticket_id}", get(get_ticket))
        .route("/tickets/{ticket_id}/assign", post(assign_agent))
        .route("/tickets/{ticket_id}/reply", post(reply))
        .route("/tickets/{ticket_id}/resolve", post(resolve))
        .route("/tickets/{ticket_id}/close", post(close))
        .route("/tickets/{ticket_id}/reopen", post(reopen))
        .route("/tickets/{ticket_id}/messages", get(list_messages))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /support/tickets` — create a new support ticket.
///
/// Requires authentication. Creates a ticket with an initial message
/// and returns the ticket representation.
async fn create_ticket(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateTicketRequest>,
) -> Result<(StatusCode, Json<TicketResponse>), ApiError> {
    let new_ticket = NewTicket {
        category: body.category,
        priority: body.priority,
        subject: body.subject,
        body: body.body,
    };

    let ticket = state
        .support
        .create_ticket(auth.user_id, new_ticket)
        .await
        .map_err(support_error)?;

    Ok((StatusCode::CREATED, Json(TicketResponse::from(ticket))))
}

/// `GET /support/tickets` — list tickets with optional filters.
///
/// Requires authentication. Supports filtering by user and status,
/// with a configurable result limit.
async fn list_tickets(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Query(q): Query<ListTicketsQuery>,
) -> Result<Json<ListTicketsResponse>, ApiError> {
    let user_id = q.user_id.map(UserId);
    let limit = q.limit.unwrap_or(50);

    let tickets = state
        .support
        .list_tickets(user_id, q.status, limit)
        .await
        .map_err(support_error)?;

    Ok(Json(ListTicketsResponse {
        tickets: tickets.into_iter().map(TicketResponse::from).collect(),
    }))
}

/// `GET /support/tickets/{ticket_id}` — retrieve a single ticket.
///
/// Requires authentication. Returns 404 if the ticket does not exist.
async fn get_ticket(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
) -> Result<Json<TicketResponse>, ApiError> {
    let ticket = state
        .support
        .get_ticket(TicketId::from(ticket_id))
        .await
        .map_err(support_error)?;

    Ok(Json(TicketResponse::from(ticket)))
}

/// `POST /support/tickets/{ticket_id}/assign` — assign an agent.
///
/// Requires authentication. Transitions the ticket to `InProgress`.
async fn assign_agent(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
    Json(body): Json<AssignAgentRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .support
        .assign_agent(TicketId::from(ticket_id), UserId(body.agent_id))
        .await
        .map_err(support_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /support/tickets/{ticket_id}/reply` — reply to a ticket.
///
/// Requires authentication. The author is taken from the JWT token.
/// Internal notes are not visible to the ticket creator.
async fn reply(
    auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
    Json(body): Json<ReplyRequest>,
) -> Result<(StatusCode, Json<TicketMessageResponse>), ApiError> {
    let message = state
        .support
        .reply(
            TicketId::from(ticket_id),
            auth.user_id,
            body.body,
            body.is_internal,
        )
        .await
        .map_err(support_error)?;

    Ok((
        StatusCode::CREATED,
        Json(TicketMessageResponse::from(message)),
    ))
}

/// `POST /support/tickets/{ticket_id}/resolve` — resolve a ticket.
///
/// Requires authentication. Marks the ticket as resolved.
async fn resolve(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .support
        .resolve(TicketId::from(ticket_id))
        .await
        .map_err(support_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /support/tickets/{ticket_id}/close` — close a ticket.
///
/// Requires authentication. Closes the ticket (terminal state except reopen).
async fn close(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .support
        .close(TicketId::from(ticket_id))
        .await
        .map_err(support_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /support/tickets/{ticket_id}/reopen` — reopen a ticket.
///
/// Requires authentication. Only resolved or closed tickets can be reopened.
async fn reopen(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .support
        .reopen(TicketId::from(ticket_id))
        .await
        .map_err(support_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `GET /support/tickets/{ticket_id}/messages` — list messages for a ticket.
///
/// Requires authentication. Returns all messages in the ticket thread,
/// ordered by creation time.
async fn list_messages(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(ticket_id): Path<Uuid>,
) -> Result<Json<ListMessagesResponse>, ApiError> {
    let messages = state
        .support
        .list_messages(TicketId::from(ticket_id))
        .await
        .map_err(support_error)?;

    Ok(Json(ListMessagesResponse {
        messages: messages
            .into_iter()
            .map(TicketMessageResponse::from)
            .collect(),
    }))
}
