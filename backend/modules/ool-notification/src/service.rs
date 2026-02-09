//! Notification business logic.

use chrono::Utc;
use ool_domain::user::UserId;

use crate::error::NotificationError;
use crate::repository::NotificationRepository;
use crate::types::{
    Notification, NotificationChannel, NotificationId, NotificationPreferences, SendNotification,
};

/// The main notification service.
///
/// Manages sending notifications, reading notification lists,
/// marking notifications as read, and managing per-user preferences.
pub struct NotificationService<R: NotificationRepository> {
    repo: R,
}

impl<R: NotificationRepository> NotificationService<R> {
    /// Create a new `NotificationService` with the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Send a notification to a user.
    ///
    /// Checks the user's preferences first — if the requested channel is
    /// disabled, the notification is silently skipped (returns `Ok(None)`).
    /// Otherwise the notification is created, marked as sent, and returned.
    pub async fn send(
        &self,
        request: SendNotification,
    ) -> Result<Option<Notification>, NotificationError> {
        // Load preferences (fall back to defaults if none stored).
        let prefs = self
            .repo
            .get_preferences(request.user_id)
            .await
            .map_err(NotificationError::Database)?
            .unwrap_or_else(|| NotificationPreferences::defaults_for(request.user_id));

        // Check whether the requested channel is enabled.
        let channel_enabled = match request.channel {
            NotificationChannel::Push => prefs.push_enabled,
            NotificationChannel::Email => prefs.email_enabled,
            NotificationChannel::InApp => prefs.in_app_enabled,
        };

        if !channel_enabled {
            tracing::debug!(
                user_id = %request.user_id,
                channel = ?request.channel,
                "notification skipped: channel disabled in preferences",
            );
            return Ok(None);
        }

        let now = Utc::now();

        let notification = Notification {
            id: NotificationId::new(),
            user_id: request.user_id,
            channel: request.channel,
            priority: request.priority,
            title: request.title,
            body: request.body,
            data: request.data,
            is_read: false,
            sent_at: Some(now),
            created_at: now,
        };

        let created = self
            .repo
            .create_notification(&notification)
            .await
            .map_err(NotificationError::Database)?;

        tracing::info!(
            notification_id = %created.id,
            user_id = %created.user_id,
            channel = ?created.channel,
            "notification sent",
        );

        Ok(Some(created))
    }

    /// List notifications for a user.
    pub async fn get_notifications(
        &self,
        user_id: UserId,
        unread_only: bool,
        limit: u32,
    ) -> Result<Vec<Notification>, NotificationError> {
        self.repo
            .list_for_user(user_id, unread_only, limit)
            .await
            .map_err(NotificationError::Database)
    }

    /// Mark a single notification as read.
    pub async fn mark_read(
        &self,
        notification_id: NotificationId,
    ) -> Result<(), NotificationError> {
        self.repo
            .mark_read(notification_id)
            .await
            .map_err(NotificationError::Database)
    }

    /// Mark all notifications for a user as read.
    pub async fn mark_all_read(&self, user_id: UserId) -> Result<u64, NotificationError> {
        self.repo
            .mark_all_read(user_id)
            .await
            .map_err(NotificationError::Database)
    }

    /// Get notification preferences for a user.
    ///
    /// Returns stored preferences if they exist, otherwise returns defaults
    /// with all channels enabled and no quiet hours.
    pub async fn get_preferences(
        &self,
        user_id: UserId,
    ) -> Result<NotificationPreferences, NotificationError> {
        let prefs = self
            .repo
            .get_preferences(user_id)
            .await
            .map_err(NotificationError::Database)?;

        Ok(prefs.unwrap_or_else(|| NotificationPreferences::defaults_for(user_id)))
    }

    /// Insert or update notification preferences for a user.
    pub async fn update_preferences(
        &self,
        prefs: NotificationPreferences,
    ) -> Result<(), NotificationError> {
        self.repo
            .upsert_preferences(&prefs)
            .await
            .map_err(NotificationError::Database)
    }
}
