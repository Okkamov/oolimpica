//! Core notification domain types.

use chrono::{DateTime, Utc};
use ool_domain::user::UserId;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed notification identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NotificationId(pub Uuid);

impl NotificationId {
    /// Create a new time-ordered notification ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for NotificationId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for NotificationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The channel through which a notification is delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationChannel {
    /// Mobile/web push notification.
    Push,
    /// Email notification.
    Email,
    /// In-app notification (stored and displayed inside the application).
    InApp,
}

/// Priority level for a notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationPriority {
    /// Low-priority, can be batched or delayed.
    Low,
    /// Normal priority (default).
    Normal,
    /// High-priority, delivered promptly.
    High,
    /// Urgent, bypasses quiet hours and batching.
    Urgent,
}

/// A notification record stored in the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    /// Unique notification identifier.
    pub id: NotificationId,
    /// The user this notification is for.
    pub user_id: UserId,
    /// Delivery channel.
    pub channel: NotificationChannel,
    /// Priority level.
    pub priority: NotificationPriority,
    /// Short title / subject line.
    pub title: String,
    /// Full notification body.
    pub body: String,
    /// Optional structured payload (e.g., deep-link data).
    pub data: Option<serde_json::Value>,
    /// Whether the user has read this notification.
    pub is_read: bool,
    /// When the notification was actually sent/delivered.
    pub sent_at: Option<DateTime<Utc>>,
    /// When the notification record was created.
    pub created_at: DateTime<Utc>,
}

/// Per-user notification preferences.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreferences {
    /// The user these preferences belong to.
    pub user_id: UserId,
    /// Whether push notifications are enabled.
    pub push_enabled: bool,
    /// Whether email notifications are enabled.
    pub email_enabled: bool,
    /// Whether in-app notifications are enabled.
    pub in_app_enabled: bool,
    /// Start of quiet hours (hour 0-23), if set.
    pub quiet_hours_start: Option<u8>,
    /// End of quiet hours (hour 0-23), if set.
    pub quiet_hours_end: Option<u8>,
}

impl NotificationPreferences {
    /// Return default preferences: all channels enabled, no quiet hours.
    pub fn defaults_for(user_id: UserId) -> Self {
        Self {
            user_id,
            push_enabled: true,
            email_enabled: true,
            in_app_enabled: true,
            quiet_hours_start: None,
            quiet_hours_end: None,
        }
    }
}

/// Command to send a new notification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendNotification {
    /// Target user.
    pub user_id: UserId,
    /// Delivery channel.
    pub channel: NotificationChannel,
    /// Priority level.
    pub priority: NotificationPriority,
    /// Short title / subject line.
    pub title: String,
    /// Full notification body.
    pub body: String,
    /// Optional structured payload.
    pub data: Option<serde_json::Value>,
}
