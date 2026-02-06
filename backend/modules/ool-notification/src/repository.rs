//! Repository trait for notification persistence.

use ool_db::DbError;
use ool_domain::user::UserId;

use crate::types::{Notification, NotificationId, NotificationPreferences};

/// Persistence contract for notification and preference data.
pub trait NotificationRepository: Send + Sync {
    /// Insert a new notification record.
    fn create_notification(
        &self,
        notification: &Notification,
    ) -> impl std::future::Future<Output = Result<Notification, DbError>> + Send;

    /// Find a notification by its unique ID.
    fn find_by_id(
        &self,
        id: NotificationId,
    ) -> impl std::future::Future<Output = Result<Option<Notification>, DbError>> + Send;

    /// List notifications for a user, optionally filtering to unread only.
    fn list_for_user(
        &self,
        user_id: UserId,
        unread_only: bool,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<Notification>, DbError>> + Send;

    /// Mark a single notification as read.
    fn mark_read(
        &self,
        id: NotificationId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;

    /// Mark all notifications for a user as read, returning the count of updated rows.
    fn mark_all_read(
        &self,
        user_id: UserId,
    ) -> impl std::future::Future<Output = Result<u64, DbError>> + Send;

    /// Retrieve notification preferences for a user, if they exist.
    fn get_preferences(
        &self,
        user_id: UserId,
    ) -> impl std::future::Future<Output = Result<Option<NotificationPreferences>, DbError>> + Send;

    /// Insert or update notification preferences for a user.
    fn upsert_preferences(
        &self,
        prefs: &NotificationPreferences,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}
