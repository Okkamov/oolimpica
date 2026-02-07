//! Messaging route handlers: conversations (DM and group) and messages.
//!
//! All endpoints require authentication via the `AuthUser` extractor.
//! Delegates to [`MessagingService`] and maps [`MessagingError`] variants
//! to appropriate HTTP status codes.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use uuid::Uuid;

use ool_domain::user::UserId;
use ool_messaging::error::MessagingError;
use ool_messaging::handlers::{
    ConversationResponse, CreateDmRequest, CreateGroupChatRequest, ListConversationsQuery,
    ListMessagesQuery, MessageResponse, SendMessageRequest,
};
use ool_messaging::types::{ConversationId, NewMessage};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

/// Map a [`MessagingError`] to the appropriate HTTP status code and JSON body.
fn messaging_error(e: MessagingError) -> ApiError {
    let (status, msg) = match &e {
        MessagingError::ConversationNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        MessagingError::NotParticipant(_) => (StatusCode::FORBIDDEN, e.to_string()),
        MessagingError::MessageTooLong { .. } => (StatusCode::BAD_REQUEST, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/messaging` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/conversations/dm", post(create_dm))
        .route("/conversations/group", post(create_group_chat))
        .route("/conversations", get(list_conversations))
        .route(
            "/conversations/{conversation_id}/messages",
            post(send_message).get(list_messages),
        )
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Convert a domain [`Conversation`] into its API response DTO.
fn conversation_to_response(
    conv: ool_messaging::types::Conversation,
) -> ConversationResponse {
    let conversation_type = serde_json::to_value(&conv.conversation_type)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default();

    ConversationResponse {
        id: conv.id.into_inner(),
        conversation_type,
        name: conv.name,
        participant_ids: conv.participants.into_iter().map(|u| u.0).collect(),
        created_at: conv.created_at,
        updated_at: conv.updated_at,
    }
}

/// Convert a domain [`Message`] into its API response DTO.
fn message_to_response(msg: ool_messaging::types::Message) -> MessageResponse {
    MessageResponse {
        id: msg.id.into_inner(),
        conversation_id: msg.conversation_id.into_inner(),
        sender_id: msg.sender_id.0,
        body: msg.body,
        is_edited: msg.is_edited,
        created_at: msg.created_at,
    }
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /messaging/conversations/dm` — create a direct message conversation.
///
/// Requires authentication. Creates a one-to-one DM between the
/// authenticated user and the specified other user.
async fn create_dm(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateDmRequest>,
) -> Result<(StatusCode, Json<ConversationResponse>), ApiError> {
    let conv = state
        .messaging
        .create_dm(auth.user_id, UserId(body.other_user_id))
        .await
        .map_err(messaging_error)?;

    Ok((StatusCode::CREATED, Json(conversation_to_response(conv))))
}

/// `POST /messaging/conversations/group` — create a group chat conversation.
///
/// Requires authentication. The creator is automatically added to the
/// participants list.
async fn create_group_chat(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<CreateGroupChatRequest>,
) -> Result<(StatusCode, Json<ConversationResponse>), ApiError> {
    let participants: Vec<UserId> = body.participant_ids.into_iter().map(UserId).collect();

    let conv = state
        .messaging
        .create_group_chat(auth.user_id, participants, body.name)
        .await
        .map_err(messaging_error)?;

    Ok((StatusCode::CREATED, Json(conversation_to_response(conv))))
}

/// `GET /messaging/conversations` — list the authenticated user's conversations.
///
/// Accepts an optional `limit` query parameter (defaults to 50).
async fn list_conversations(
    auth: AuthUser,
    State(state): State<SharedState>,
    Query(q): Query<ListConversationsQuery>,
) -> Result<Json<Vec<ConversationResponse>>, ApiError> {
    let limit = q.limit.unwrap_or(50);

    let conversations = state
        .messaging
        .get_conversations(auth.user_id, limit)
        .await
        .map_err(messaging_error)?;

    let response: Vec<ConversationResponse> = conversations
        .into_iter()
        .map(conversation_to_response)
        .collect();

    Ok(Json(response))
}

/// `POST /messaging/conversations/{conversation_id}/messages` — send a message.
///
/// Requires authentication. The sender must be a participant of the
/// conversation. Returns `403 Forbidden` if not, or `400 Bad Request`
/// if the message body exceeds the maximum length.
async fn send_message(
    auth: AuthUser,
    State(state): State<SharedState>,
    Path(conversation_id): Path<Uuid>,
    Json(body): Json<SendMessageRequest>,
) -> Result<(StatusCode, Json<MessageResponse>), ApiError> {
    let new_msg = NewMessage { body: body.body };

    let message = state
        .messaging
        .send_message(ConversationId::from(conversation_id), auth.user_id, new_msg)
        .await
        .map_err(messaging_error)?;

    Ok((StatusCode::CREATED, Json(message_to_response(message))))
}

/// `GET /messaging/conversations/{conversation_id}/messages` — list messages.
///
/// Requires authentication. Supports cursor-based pagination via `limit`
/// and `before` query parameters. The requesting user must be a participant.
async fn list_messages(
    auth: AuthUser,
    State(state): State<SharedState>,
    Path(conversation_id): Path<Uuid>,
    Query(q): Query<ListMessagesQuery>,
) -> Result<Json<Vec<MessageResponse>>, ApiError> {
    let limit = q.limit.unwrap_or(50);

    let messages = state
        .messaging
        .get_messages(
            ConversationId::from(conversation_id),
            auth.user_id,
            limit,
            q.before,
        )
        .await
        .map_err(messaging_error)?;

    let response: Vec<MessageResponse> = messages.into_iter().map(message_to_response).collect();

    Ok(Json(response))
}
