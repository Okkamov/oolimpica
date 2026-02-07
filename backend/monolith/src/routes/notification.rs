//! Route handlers for the notification module: send, list, mark read,
//! and preference management.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use uuid::Uuid;

use ool_domain::user::UserId;
use ool_notification::error::NotificationError;
use ool_notification::handlers::{
    ListNotificationsQuery, MarkAllReadResponse, NotificationResponse, PreferencesResponse,
    SendNotificationRequest, UpdatePreferencesRequest,
};
use ool_notification::types::{
    Notification, NotificationChannel, NotificationId, NotificationPreferences, SendNotification,
};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

/// Map a [`NotificationError`] to the appropriate HTTP status code and JSON body.
fn notification_error(e: NotificationError) -> ApiError {
    let (status, msg) = match &e {
        NotificationError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        NotificationError::InvalidChannel(_) => (StatusCode::BAD_REQUEST, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/notifications` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/", get(list_notifications).post(send_notification))
        .route("/{notification_id}/read", post(mark_read))
        .route("/read-all", post(mark_all_read))
        .route("/preferences", get(get_preferences).put(update_preferences))
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Parse a notification channel from a string.
fn parse_channel(s: &str) -> Result<NotificationChannel, ApiError> {
    match s {
        "push" => Ok(NotificationChannel::Push),
        "email" => Ok(NotificationChannel::Email),
        "in_app" => Ok(NotificationChannel::InApp),
        other => Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("invalid channel: {other}")})),
        )),
    }
}

/// Parse a notification priority from a string.
fn parse_priority(s: &str) -> Result<ool_notification::types::NotificationPriority, ApiError> {
    use ool_notification::types::NotificationPriority;
    match s {
        "low" => Ok(NotificationPriority::Low),
        "normal" => Ok(NotificationPriority::Normal),
        "high" => Ok(NotificationPriority::High),
        "urgent" => Ok(NotificationPriority::Urgent),
        other => Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("invalid priority: {other}")})),
        )),
    }
}

/// Convert a domain [`Notification`] to a [`NotificationResponse`].
fn to_notification_response(n: Notification) -> NotificationResponse {
    NotificationResponse {
        id: n.id.into_inner().to_string(),
        user_id: n.user_id.0.to_string(),
        channel: format!("{:?}", n.channel).to_lowercase(),
        priority: format!("{:?}", n.priority).to_lowercase(),
        title: n.title,
        body: n.body,
        is_read: n.is_read,
        sent_at: n.sent_at.map(|t| t.to_rfc3339()),
        created_at: n.created_at.to_rfc3339(),
    }
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `GET /notifications` — list notifications for the authenticated user.
///
/// Supports `unread_only` and `limit` query parameters.
async fn list_notifications(
    auth: AuthUser,
    State(state): State<SharedState>,
    Query(q): Query<ListNotificationsQuery>,
) -> Result<Json<Vec<NotificationResponse>>, ApiError> {
    let unread_only = q.unread_only.unwrap_or(false);
    let limit = q.limit.unwrap_or(50);

    let notifications = state
        .notification
        .get_notifications(auth.user_id, unread_only, limit)
        .await
        .map_err(notification_error)?;

    let response: Vec<NotificationResponse> =
        notifications.into_iter().map(to_notification_response).collect();

    Ok(Json(response))
}

/// `POST /notifications` — send a notification.
///
/// Requires authentication. The request body specifies the target user,
/// channel, priority, title, body, and optional data payload.
async fn send_notification(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<SendNotificationRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let user_id: Uuid = body
        .user_id
        .parse()
        .map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "invalid user_id"})),
            )
        })?;

    let channel = parse_channel(&body.channel)?;
    let priority = parse_priority(&body.priority)?;

    let request = SendNotification {
        user_id: UserId(user_id),
        channel,
        priority,
        title: body.title,
        body: body.body,
        data: body.data,
    };

    let result = state
        .notification
        .send(request)
        .await
        .map_err(notification_error)?;

    match result {
        Some(n) => Ok((
            StatusCode::CREATED,
            Json(serde_json::to_value(to_notification_response(n)).map_err(internal_error)?),
        )),
        None => Ok((
            StatusCode::OK,
            Json(json!({"message": "notification skipped (channel disabled)"})),
        )),
    }
}

/// `POST /notifications/{notification_id}/read` — mark a notification as read.
///
/// Requires authentication.
async fn mark_read(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(notification_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .notification
        .mark_read(NotificationId(notification_id))
        .await
        .map_err(notification_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /notifications/read-all` — mark all notifications as read.
///
/// Requires authentication. Returns the count of updated notifications.
async fn mark_all_read(
    auth: AuthUser,
    State(state): State<SharedState>,
) -> Result<Json<MarkAllReadResponse>, ApiError> {
    let updated = state
        .notification
        .mark_all_read(auth.user_id)
        .await
        .map_err(notification_error)?;

    Ok(Json(MarkAllReadResponse { updated }))
}

/// `GET /notifications/preferences` — get notification preferences.
///
/// Requires authentication. Returns the user's current notification
/// preferences, or defaults if none have been set.
async fn get_preferences(
    auth: AuthUser,
    State(state): State<SharedState>,
) -> Result<Json<PreferencesResponse>, ApiError> {
    let prefs = state
        .notification
        .get_preferences(auth.user_id)
        .await
        .map_err(notification_error)?;

    Ok(Json(PreferencesResponse {
        user_id: prefs.user_id.0.to_string(),
        push_enabled: prefs.push_enabled,
        email_enabled: prefs.email_enabled,
        in_app_enabled: prefs.in_app_enabled,
        quiet_hours_start: prefs.quiet_hours_start,
        quiet_hours_end: prefs.quiet_hours_end,
    }))
}

/// `PUT /notifications/preferences` — update notification preferences.
///
/// Requires authentication. Replaces the user's preferences with the
/// provided values.
async fn update_preferences(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<UpdatePreferencesRequest>,
) -> Result<StatusCode, ApiError> {
    let prefs = NotificationPreferences {
        user_id: auth.user_id,
        push_enabled: body.push_enabled,
        email_enabled: body.email_enabled,
        in_app_enabled: body.in_app_enabled,
        quiet_hours_start: body.quiet_hours_start,
        quiet_hours_end: body.quiet_hours_end,
    };

    state
        .notification
        .update_preferences(prefs)
        .await
        .map_err(notification_error)?;

    Ok(StatusCode::NO_CONTENT)
}
