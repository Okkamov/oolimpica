//! PostgreSQL-backed implementation of [`OracleRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `oracle` schema.

use ool_db::{DbError, DbPool, OracleRepository};
use ool_domain::{ActivityId, OracleId, OracleMessage, OracleRegistration, UserId};
use sqlx::Row;

/// PostgreSQL implementation of the [`OracleRepository`] trait.
///
/// Wraps a [`DbPool`] and executes queries against the `oracle` schema.
#[derive(Debug, Clone)]
pub struct PgOracleRepository {
    pool: DbPool,
}

impl PgOracleRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl OracleRepository for PgOracleRepository {
    /// Register a new oracle by inserting into `oracle.oracle_registrations`.
    ///
    /// Returns the registration as persisted (with server-side defaults
    /// such as `created_at` applied).
    async fn register_oracle(
        &self,
        registration: &OracleRegistration,
    ) -> Result<OracleRegistration, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO oracle.oracle_registrations
                (id, user_id, activity_id, name, message_schema, is_active, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING
                id, user_id, activity_id, name, message_schema, is_active, created_at
            "#,
        )
        .bind(registration.id.0)
        .bind(registration.user_id.0)
        .bind(registration.activity_id.0)
        .bind(&registration.name)
        .bind(&registration.message_schema)
        .bind(registration.is_active)
        .bind(registration.created_at)
        .fetch_one(self.pool.inner())
        .await?;

        Ok(map_registration_row(&row))
    }

    /// Look up an oracle registration by its unique identifier.
    ///
    /// Returns `None` when no registration with the given ID exists.
    async fn find_oracle_by_id(
        &self,
        id: OracleId,
    ) -> Result<Option<OracleRegistration>, DbError> {
        let row = sqlx::query(
            r#"
            SELECT id, user_id, activity_id, name, message_schema, is_active, created_at
            FROM oracle.oracle_registrations
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        Ok(row.as_ref().map(map_registration_row))
    }

    /// Find the oracle registration for a specific user and activity pair.
    ///
    /// Uses the `UNIQUE(user_id, activity_id)` constraint; returns at most
    /// one registration.
    async fn find_oracle_for_activity(
        &self,
        user_id: UserId,
        activity_id: ActivityId,
    ) -> Result<Option<OracleRegistration>, DbError> {
        let row = sqlx::query(
            r#"
            SELECT id, user_id, activity_id, name, message_schema, is_active, created_at
            FROM oracle.oracle_registrations
            WHERE user_id = $1 AND activity_id = $2
            "#,
        )
        .bind(user_id.0)
        .bind(activity_id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        Ok(row.as_ref().map(map_registration_row))
    }

    /// Persist an oracle message into `oracle.oracle_messages`.
    async fn store_message(&self, message: &OracleMessage) -> Result<(), DbError> {
        sqlx::query(
            r#"
            INSERT INTO oracle.oracle_messages
                (id, oracle_id, activity_id, schema_version, message_type,
                 timestamp, data)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(message.id)
        .bind(message.oracle_id.0)
        .bind(message.activity_id.0)
        .bind(&message.schema_version)
        .bind(&message.message_type)
        .bind(message.timestamp)
        .bind(&message.data)
        .execute(self.pool.inner())
        .await?;

        Ok(())
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Map a `sqlx::PgRow` to an [`OracleRegistration`].
fn map_registration_row(row: &sqlx::postgres::PgRow) -> OracleRegistration {
    OracleRegistration {
        id: OracleId(row.get("id")),
        user_id: UserId(row.get("user_id")),
        activity_id: ActivityId(row.get("activity_id")),
        name: row.get("name"),
        message_schema: row.get("message_schema"),
        is_active: row.get("is_active"),
        created_at: row.get("created_at"),
    }
}
