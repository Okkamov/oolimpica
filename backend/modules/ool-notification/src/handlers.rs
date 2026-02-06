//! Axum HTTP handler DTOs for notification endpoints.

use serde::{Deserialize, Serialize};

/// Request body for `POST /notifications/send`.
#[derive(Debug, Deserialize)]
pub struct SendNotificationRequest {
    /// Target user ID.
    pub user_id: String,
    /// Delivery channel: "push", "email", or "in_app".
    pub channel: String,
    /// Priority: "low", "normal", "high", or "urgent".
    pub priority: String,
    /// Short title / subject line.
    pub title: String,
    /// Full notification body.
    pub body: String,
    /// Optional structured payload.
    pub data: Option<serde_json::Value>,
}

/// Response body for a sent notification.
#[derive(Debug, Serialize)]
pub struct NotificationResponse {
    /// Notification ID.
    pub id: String,
    /// Target user ID.
    pub user_id: String,
    /// Delivery channel.
    pub channel: String,
    /// Priority level.
    pub priority: String,
    /// Short title.
    pub title: String,
    /// Full body.
    pub body: String,
    /// Whether the notification has been read.
    pub is_read: bool,
    /// When the notification was sent (ISO 8601).
    pub sent_at: Option<String>,
    /// When the notification was created (ISO 8601).
    pub created_at: String,
}

/// Query parameters for `GET /notifications`.
#[derive(Debug, Deserialize)]
pub struct ListNotificationsQuery {
    /// If true, only return unread notifications.
    pub unread_only: Option<bool>,
    /// Maximum number of notifications to return.
    pub limit: Option<u32>,
}

/// Response body for marking all notifications as read.
#[derive(Debug, Serialize)]
pub struct MarkAllReadResponse {
    /// Number of notifications marked as read.
    pub updated: u64,
}

/// Request body for `PUT /notifications/preferences`.
#[derive(Debug, Deserialize)]
pub struct UpdatePreferencesRequest {
    /// Whether push notifications are enabled.
    pub push_enabled: bool,
    /// Whether email notifications are enabled.
    pub email_enabled: bool,
    /// Whether in-app notifications are enabled.
    pub in_app_enabled: bool,
    /// Start of quiet hours (hour 0-23).
    pub quiet_hours_start: Option<u8>,
    /// End of quiet hours (hour 0-23).
    pub quiet_hours_end: Option<u8>,
}

/// Response body for notification preferences.
#[derive(Debug, Serialize)]
pub struct PreferencesResponse {
    /// Target user ID.
    pub user_id: String,
    /// Whether push notifications are enabled.
    pub push_enabled: bool,
    /// Whether email notifications are enabled.
    pub email_enabled: bool,
    /// Whether in-app notifications are enabled.
    pub in_app_enabled: bool,
    /// Start of quiet hours (hour 0-23).
    pub quiet_hours_start: Option<u8>,
    /// End of quiet hours (hour 0-23).
    pub quiet_hours_end: Option<u8>,
}

// Handler implementations will be wired when the monolith main.rs
// is assembled. They delegate to NotificationService.
