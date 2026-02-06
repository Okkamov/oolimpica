//! PostgreSQL-backed implementation of [`NotificationRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `notification` schema.
//!
//! ## Column mapping notes
//!
//! Several domain fields do not have corresponding columns in the database:
//!
//! | Domain field                              | DB mapping                            |
//! |-------------------------------------------|---------------------------------------|
//! | `Notification.user_id`                    | `recipient_id`                        |
//! | `Notification.channel`                    | `notification_type` (text)            |
//! | `Notification.is_read`                    | `read` (boolean)                      |
//! | `Notification.priority`                   | *not stored* — defaults to `Normal`   |
//! | `NotificationPreferences.in_app_enabled`  | *not stored* — defaults to `true`     |
//! | `NotificationPreferences.quiet_hours_*`   | *not stored* — defaults to `None`     |

use ool_db::pool::DbPool;
use ool_db::DbError;
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

use crate::repository::NotificationRepository;
use crate::types::{
    Notification, NotificationId, NotificationPreferences, NotificationPriority,
};

/// PostgreSQL implementation of the [`NotificationRepository`] trait.
///
/// Operates against the `notification.notification_queue` and
/// `notification.notification_preferences` tables using `sqlx::PgPool`.
pub struct PgNotificationRepository {
    pool: DbPool,
}

impl PgNotificationRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

// ── Helpers ────────────────────────────────────────────────────────────────

/// Serialize a `serde::Serialize` value to its `snake_case` string representation.
///
/// This leverages the `#[serde(rename_all = "snake_case")]` attribute on domain
/// enums so that the DB text columns match the canonical JSON representation.
fn enum_to_text<T: serde::Serialize>(val: &T) -> String {
    serde_json::to_value(val)
        .expect("enum serialization cannot fail")
        .as_str()
        .expect("unit-variant enum serializes to a JSON string")
        .to_owned()
}

/// Deserialize a `snake_case` text value back into a domain enum.
fn text_to_enum<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, DbError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|e| DbError::Query(format!("failed to deserialize enum: {e}")))
}

/// Map a [`sqlx::postgres::PgRow`] to a [`Notification`].
///
/// The `priority` field is not stored in the database and defaults to
/// [`NotificationPriority::Normal`].
fn row_to_notification(row: &sqlx::postgres::PgRow) -> Result<Notification, DbError> {
    Ok(Notification {
        id: NotificationId(row.try_get::<Uuid, _>("id").map_err(sqlx::Error::from)?),
        user_id: UserId(
            row.try_get::<Uuid, _>("recipient_id")
                .map_err(sqlx::Error::from)?,
        ),
        channel: text_to_enum(
            row.try_get::<&str, _>("notification_type")
                .map_err(sqlx::Error::from)?,
        )?,
        priority: NotificationPriority::Normal,
        title: row.try_get("title").map_err(sqlx::Error::from)?,
        body: row.try_get("body").map_err(sqlx::Error::from)?,
        data: row
            .try_get::<Option<serde_json::Value>, _>("data")
            .map_err(sqlx::Error::from)?,
        is_read: row.try_get("read").map_err(sqlx::Error::from)?,
        sent_at: row.try_get("sent_at").map_err(sqlx::Error::from)?,
        created_at: row.try_get("created_at").map_err(sqlx::Error::from)?,
    })
}

/// Map a [`sqlx::postgres::PgRow`] to [`NotificationPreferences`].
///
/// Fields not stored in the database (`in_app_enabled`, `quiet_hours_start`,
/// `quiet_hours_end`) are filled with sensible defaults.
fn row_to_preferences(
    row: &sqlx::postgres::PgRow,
) -> Result<NotificationPreferences, DbError> {
    Ok(NotificationPreferences {
        user_id: UserId(
            row.try_get::<Uuid, _>("user_id")
                .map_err(sqlx::Error::from)?,
        ),
        push_enabled: row.try_get("push_enabled").map_err(sqlx::Error::from)?,
        email_enabled: row.try_get("email_enabled").map_err(sqlx::Error::from)?,
        in_app_enabled: true,
        quiet_hours_start: None,
        quiet_hours_end: None,
    })
}

// ── Trait Implementation ───────────────────────────────────────────────────

impl NotificationRepository for PgNotificationRepository {
    /// Insert a new notification record.
    ///
    /// The `priority` field is not persisted (no DB column). The returned
    /// [`Notification`] will have `priority` set to `Normal` as read back from
    /// the database.
    async fn create_notification(
        &self,
        notification: &Notification,
    ) -> Result<Notification, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO notification.notification_queue (
                id, recipient_id, notification_type,
                title, body, data,
                read, sent_at, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
        )
        .bind(notification.id.0)
        .bind(notification.user_id.0)
        .bind(enum_to_text(&notification.channel))
        .bind(&notification.title)
        .bind(&notification.body)
        .bind(&notification.data)
        .bind(notification.is_read)
        .bind(notification.sent_at)
        .bind(notification.created_at)
        .fetch_one(self.pool.inner())
        .await?;

        row_to_notification(&row)
    }

    /// Find a notification by its unique ID.
    ///
    /// Returns `Ok(None)` when no matching row exists.
    async fn find_by_id(
        &self,
        id: NotificationId,
    ) -> Result<Option<Notification>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT * FROM notification.notification_queue WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => Ok(Some(row_to_notification(&row)?)),
            None => Ok(None),
        }
    }

    /// List notifications for a user, optionally filtering to unread only.
    ///
    /// Results are ordered by `created_at DESC` and limited by the caller.
    async fn list_for_user(
        &self,
        user_id: UserId,
        unread_only: bool,
        limit: u32,
    ) -> Result<Vec<Notification>, DbError> {
        let sql = if unread_only {
            "SELECT * FROM notification.notification_queue \
             WHERE recipient_id = $1 AND read = FALSE \
             ORDER BY created_at DESC LIMIT $2"
        } else {
            "SELECT * FROM notification.notification_queue \
             WHERE recipient_id = $1 \
             ORDER BY created_at DESC LIMIT $2"
        };

        let rows = sqlx::query(sql)
            .bind(user_id.0)
            .bind(limit as i64)
            .fetch_all(self.pool.inner())
            .await?;

        rows.iter().map(row_to_notification).collect()
    }

    /// Mark a single notification as read.
    ///
    /// Returns an error if the notification does not exist.
    async fn mark_read(&self, id: NotificationId) -> Result<(), DbError> {
        let result = sqlx::query(
            "UPDATE notification.notification_queue SET read = TRUE WHERE id = $1",
        )
        .bind(id.0)
        .execute(self.pool.inner())
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!(
                "notification {id} not found"
            )));
        }

        Ok(())
    }

    /// Mark all notifications for a user as read.
    ///
    /// Returns the number of rows that were updated (i.e., were previously unread).
    async fn mark_all_read(&self, user_id: UserId) -> Result<u64, DbError> {
        let result = sqlx::query(
            "UPDATE notification.notification_queue \
             SET read = TRUE \
             WHERE recipient_id = $1 AND read = FALSE",
        )
        .bind(user_id.0)
        .execute(self.pool.inner())
        .await?;

        Ok(result.rows_affected())
    }

    /// Retrieve notification preferences for a user, if they exist.
    ///
    /// Returns `Ok(None)` when no preferences row has been created for the user.
    async fn get_preferences(
        &self,
        user_id: UserId,
    ) -> Result<Option<NotificationPreferences>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT * FROM notification.notification_preferences WHERE user_id = $1",
        )
        .bind(user_id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => Ok(Some(row_to_preferences(&row)?)),
            None => Ok(None),
        }
    }

    /// Insert or update notification preferences for a user.
    ///
    /// Uses `INSERT … ON CONFLICT (user_id) DO UPDATE` to upsert. Fields not
    /// stored in the database (`in_app_enabled`, `quiet_hours_*`) are silently
    /// ignored.
    async fn upsert_preferences(
        &self,
        prefs: &NotificationPreferences,
    ) -> Result<(), DbError> {
        sqlx::query(
            r#"
            INSERT INTO notification.notification_preferences (
                user_id, email_enabled, push_enabled, updated_at
            )
            VALUES ($1, $2, $3, NOW())
            ON CONFLICT (user_id) DO UPDATE
            SET email_enabled = EXCLUDED.email_enabled,
                push_enabled  = EXCLUDED.push_enabled,
                updated_at    = NOW()
            "#,
        )
        .bind(prefs.user_id.0)
        .bind(prefs.email_enabled)
        .bind(prefs.push_enabled)
        .execute(self.pool.inner())
        .await?;

        Ok(())
    }
}
