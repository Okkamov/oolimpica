//! Tests for the notification service with a mock repository.

use std::sync::{Arc, Mutex};

use ool_db::DbError;
use ool_domain::user::UserId;
use ool_notification::repository::NotificationRepository;
use ool_notification::service::NotificationService;
use ool_notification::types::{
    Notification, NotificationChannel, NotificationId, NotificationPreferences,
    NotificationPriority, SendNotification,
};

/// In-memory mock implementation of [`NotificationRepository`].
#[derive(Debug, Clone, Default)]
struct MockNotificationRepo {
    notifications: Arc<Mutex<Vec<Notification>>>,
    preferences: Arc<Mutex<Vec<NotificationPreferences>>>,
}

impl NotificationRepository for MockNotificationRepo {
    async fn create_notification(
        &self,
        notification: &Notification,
    ) -> Result<Notification, DbError> {
        let mut store = self.notifications.lock().unwrap();
        store.push(notification.clone());
        Ok(notification.clone())
    }

    async fn find_by_id(&self, id: NotificationId) -> Result<Option<Notification>, DbError> {
        let store = self.notifications.lock().unwrap();
        Ok(store.iter().find(|n| n.id == id).cloned())
    }

    async fn list_for_user(
        &self,
        user_id: UserId,
        unread_only: bool,
        limit: u32,
    ) -> Result<Vec<Notification>, DbError> {
        let store = self.notifications.lock().unwrap();
        let results: Vec<Notification> = store
            .iter()
            .filter(|n| n.user_id == user_id)
            .filter(|n| !unread_only || !n.is_read)
            .take(limit as usize)
            .cloned()
            .collect();
        Ok(results)
    }

    async fn mark_read(&self, id: NotificationId) -> Result<(), DbError> {
        let mut store = self.notifications.lock().unwrap();
        if let Some(n) = store.iter_mut().find(|n| n.id == id) {
            n.is_read = true;
            Ok(())
        } else {
            Err(DbError::NotFound(format!("notification {id}")))
        }
    }

    async fn mark_all_read(&self, user_id: UserId) -> Result<u64, DbError> {
        let mut store = self.notifications.lock().unwrap();
        let mut count: u64 = 0;
        for n in store
            .iter_mut()
            .filter(|n| n.user_id == user_id && !n.is_read)
        {
            n.is_read = true;
            count += 1;
        }
        Ok(count)
    }

    async fn get_preferences(
        &self,
        user_id: UserId,
    ) -> Result<Option<NotificationPreferences>, DbError> {
        let store = self.preferences.lock().unwrap();
        Ok(store.iter().find(|p| p.user_id == user_id).cloned())
    }

    async fn upsert_preferences(&self, prefs: &NotificationPreferences) -> Result<(), DbError> {
        let mut store = self.preferences.lock().unwrap();
        if let Some(existing) = store.iter_mut().find(|p| p.user_id == prefs.user_id) {
            *existing = prefs.clone();
        } else {
            store.push(prefs.clone());
        }
        Ok(())
    }
}

/// Helper to build a [`SendNotification`] command.
fn make_send(
    user_id: UserId,
    channel: NotificationChannel,
    priority: NotificationPriority,
    title: &str,
    body: &str,
) -> SendNotification {
    SendNotification {
        user_id,
        channel,
        priority,
        title: title.to_string(),
        body: body.to_string(),
        data: None,
    }
}

// ── Send notification ──────────────────────────────────────────────────

#[test]
fn test_send_notification() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo.clone());

        let user_id = UserId::new();
        let request = make_send(
            user_id,
            NotificationChannel::InApp,
            NotificationPriority::Normal,
            "Welcome",
            "Welcome to Oolimpica!",
        );

        let result = service.send(request).await;
        assert!(result.is_ok());

        let notification = result.unwrap();
        assert!(notification.is_some());

        let notification = notification.unwrap();
        assert_eq!(notification.user_id, user_id);
        assert_eq!(notification.channel, NotificationChannel::InApp);
        assert_eq!(notification.title, "Welcome");
        assert_eq!(notification.body, "Welcome to Oolimpica!");
        assert!(!notification.is_read);
        assert!(notification.sent_at.is_some());

        // Verify stored in repo.
        let stored = repo.notifications.lock().unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].user_id, user_id);
    });
}

// ── List notifications (all and unread only) ───────────────────────────

#[test]
fn test_list_notifications_all_and_unread_only() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo.clone());
        let user_id = UserId::new();

        // Send three notifications.
        for i in 0..3 {
            let request = make_send(
                user_id,
                NotificationChannel::InApp,
                NotificationPriority::Normal,
                &format!("Title {i}"),
                &format!("Body {i}"),
            );
            service.send(request).await.unwrap();
        }

        // Mark the first one as read.
        let first_id = {
            let store = repo.notifications.lock().unwrap();
            store[0].id
        };
        service.mark_read(first_id).await.unwrap();

        // List all → 3.
        let all = service
            .get_notifications(user_id, false, 100)
            .await
            .unwrap();
        assert_eq!(all.len(), 3);

        // List unread only → 2.
        let unread = service.get_notifications(user_id, true, 100).await.unwrap();
        assert_eq!(unread.len(), 2);
    });
}

// ── Mark read ──────────────────────────────────────────────────────────

#[test]
fn test_mark_read() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo.clone());
        let user_id = UserId::new();

        let request = make_send(
            user_id,
            NotificationChannel::Email,
            NotificationPriority::High,
            "Alert",
            "Something happened.",
        );
        let notification = service.send(request).await.unwrap().unwrap();
        assert!(!notification.is_read);

        // Mark as read.
        service.mark_read(notification.id).await.unwrap();

        // Verify in repo.
        let stored = repo.notifications.lock().unwrap();
        assert!(stored[0].is_read);
    });
}

// ── Mark all read ──────────────────────────────────────────────────────

#[test]
fn test_mark_all_read() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo.clone());
        let user_id = UserId::new();

        // Send five notifications.
        for i in 0..5 {
            let request = make_send(
                user_id,
                NotificationChannel::Push,
                NotificationPriority::Low,
                &format!("Notif {i}"),
                "body",
            );
            service.send(request).await.unwrap();
        }

        let updated = service.mark_all_read(user_id).await.unwrap();
        assert_eq!(updated, 5);

        // Unread count should now be 0.
        let unread = service.get_notifications(user_id, true, 100).await.unwrap();
        assert!(unread.is_empty());
    });
}

// ── Preferences default ────────────────────────────────────────────────

#[test]
fn test_preferences_default() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo);
        let user_id = UserId::new();

        // No preferences stored yet → service returns defaults.
        let prefs = service.get_preferences(user_id).await.unwrap();
        assert_eq!(prefs.user_id, user_id);
        assert!(prefs.push_enabled);
        assert!(prefs.email_enabled);
        assert!(prefs.in_app_enabled);
        assert!(prefs.quiet_hours_start.is_none());
        assert!(prefs.quiet_hours_end.is_none());
    });
}

// ── Update preferences ─────────────────────────────────────────────────

#[test]
fn test_update_preferences() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo.clone());
        let user_id = UserId::new();

        let prefs = NotificationPreferences {
            user_id,
            push_enabled: false,
            email_enabled: true,
            in_app_enabled: true,
            quiet_hours_start: Some(22),
            quiet_hours_end: Some(7),
        };

        service.update_preferences(prefs.clone()).await.unwrap();

        // Retrieve stored preferences.
        let stored = service.get_preferences(user_id).await.unwrap();
        assert!(!stored.push_enabled);
        assert!(stored.email_enabled);
        assert!(stored.in_app_enabled);
        assert_eq!(stored.quiet_hours_start, Some(22));
        assert_eq!(stored.quiet_hours_end, Some(7));

        // Update again → upsert overwrites.
        let prefs2 = NotificationPreferences {
            user_id,
            push_enabled: true,
            email_enabled: false,
            in_app_enabled: false,
            quiet_hours_start: None,
            quiet_hours_end: None,
        };
        service.update_preferences(prefs2).await.unwrap();

        let stored2 = service.get_preferences(user_id).await.unwrap();
        assert!(stored2.push_enabled);
        assert!(!stored2.email_enabled);
        assert!(!stored2.in_app_enabled);
        assert!(stored2.quiet_hours_start.is_none());
    });
}

// ── Channel disabled in preferences skips notification ──────────────────

#[test]
fn test_channel_disabled_skips_notification() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockNotificationRepo::default();
        let service = NotificationService::new(repo.clone());
        let user_id = UserId::new();

        // Disable push channel.
        let prefs = NotificationPreferences {
            user_id,
            push_enabled: false,
            email_enabled: true,
            in_app_enabled: true,
            quiet_hours_start: None,
            quiet_hours_end: None,
        };
        service.update_preferences(prefs).await.unwrap();

        // Try to send a push notification → should be silently skipped.
        let request = make_send(
            user_id,
            NotificationChannel::Push,
            NotificationPriority::Normal,
            "Push test",
            "Should be skipped",
        );
        let result = service.send(request).await.unwrap();
        assert!(result.is_none());

        // No notification in repo.
        {
            let stored = repo.notifications.lock().unwrap();
            assert!(stored.is_empty());
        }

        // Email on the same user should still work.
        let email_request = make_send(
            user_id,
            NotificationChannel::Email,
            NotificationPriority::Normal,
            "Email test",
            "Should be delivered",
        );
        let email_result = service.send(email_request).await.unwrap();
        assert!(email_result.is_some());
    });
}
