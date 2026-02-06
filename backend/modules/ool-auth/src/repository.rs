//! PostgreSQL repository implementation for auth data.
//!
//! Implements [`UserRepository`] trait from `ool-db` backed by a
//! connection pool to PostgreSQL. All queries target the `auth` schema.

use chrono::{DateTime, Utc};
use ool_db::{DbError, UserRepository};
use ool_domain::user::{NewUser, User, UserId};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// PostgreSQL-backed implementation of [`UserRepository`].
///
/// Reads and writes user and credential data in the `auth` schema.
pub struct PgUserRepository {
    /// The connection pool used for all database operations.
    pool: PgPool,
}

impl PgUserRepository {
    /// Create a new `PgUserRepository` from the given connection pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Map a [`sqlx::postgres::PgRow`] from the `auth.users` table into a [`User`].
///
/// System roles are always returned as an empty vec because they are
/// resolved from `iam.role_assignments` at a higher layer.
fn map_user_row(row: sqlx::postgres::PgRow) -> User {
    User {
        id: UserId(row.get::<Uuid, _>("id")),
        email: row.get("email"),
        display_name: row.get("display_name"),
        bio: row.get("bio"),
        avatar_url: row.get("avatar_url"),
        system_roles: Vec::new(),
        email_verified: row.get("email_verified"),
        totp_enabled: row.get("totp_enabled"),
        created_at: row.get::<DateTime<Utc>, _>("created_at"),
        updated_at: row.get::<DateTime<Utc>, _>("updated_at"),
    }
}

impl UserRepository for PgUserRepository {
    /// Insert a new user and their credentials inside a transaction.
    ///
    /// Generates a fresh [`UserId`], inserts into `auth.users` and
    /// `auth.credentials`, then returns the created [`User`].
    async fn create_user(&self, new_user: &NewUser) -> Result<User, DbError> {
        let user_id = UserId::new();
        let display_name = new_user
            .display_name
            .clone()
            .unwrap_or_default();

        let mut tx = self.pool.begin().await?;

        let row = sqlx::query(
            "INSERT INTO auth.users (id, email, display_name) \
             VALUES ($1, $2, $3) \
             RETURNING id, email, display_name, bio, avatar_url, \
                       email_verified, totp_enabled, created_at, updated_at",
        )
        .bind(user_id.0)
        .bind(&new_user.email)
        .bind(&display_name)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO auth.credentials (user_id, email, password_hash) \
             VALUES ($1, $2, $3)",
        )
        .bind(user_id.0)
        .bind(&new_user.email)
        .bind(&new_user.password)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(map_user_row(row))
    }

    /// Look up a user by their primary key.
    ///
    /// Returns `Ok(None)` when no row matches.
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT id, email, display_name, bio, avatar_url, \
                    email_verified, totp_enabled, created_at, updated_at \
             FROM auth.users WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;

        Ok(maybe_row.map(map_user_row))
    }

    /// Look up a user by email address (case-sensitive).
    ///
    /// Returns `Ok(None)` when no row matches.
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT id, email, display_name, bio, avatar_url, \
                    email_verified, totp_enabled, created_at, updated_at \
             FROM auth.users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(maybe_row.map(map_user_row))
    }

    /// Update mutable profile fields: `display_name`, `bio`, and `avatar_url`.
    ///
    /// Automatically bumps `updated_at` to the current timestamp.
    async fn update_user(&self, user: &User) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE auth.users \
             SET display_name = $2, bio = $3, avatar_url = $4, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(user.id.0)
        .bind(&user.display_name)
        .bind(&user.bio)
        .bind(&user.avatar_url)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Mark the user's email as verified.
    ///
    /// Sets `email_verified = TRUE` and bumps `updated_at`.
    async fn set_email_verified(&self, id: UserId) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE auth.users \
             SET email_verified = TRUE, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(id.0)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Enable or disable TOTP-based two-factor authentication for a user.
    ///
    /// Sets `totp_enabled` to the given value and bumps `updated_at`.
    async fn set_totp_enabled(&self, id: UserId, enabled: bool) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE auth.users \
             SET totp_enabled = $2, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(id.0)
        .bind(enabled)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
