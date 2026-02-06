//! PostgreSQL repository implementation for audit data.
//!
//! Implements [`AuditRepository`] trait from `ool-db` backed by a
//! connection pool to PostgreSQL. All queries target the `audit` schema.

use chrono::{DateTime, Utc};
use ool_db::{AuditEntry, AuditFilter, AuditRepository, DbError};
use ool_domain::user::UserId;
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// PostgreSQL-backed implementation of [`AuditRepository`].
///
/// All writes go to `audit.audit_events`. This table is append-only:
/// entries are never updated or deleted.
pub struct PgAuditRepository {
    /// The connection pool used for all database operations.
    pool: PgPool,
}

impl PgAuditRepository {
    /// Create a new `PgAuditRepository` from the given connection pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Map a [`sqlx::postgres::PgRow`] from `audit.audit_events` into an [`AuditEntry`].
fn map_audit_row(row: sqlx::postgres::PgRow) -> AuditEntry {
    AuditEntry {
        id: row.get::<Uuid, _>("id"),
        actor_id: UserId(row.get::<Uuid, _>("actor_id")),
        action: row.get("action"),
        resource_type: row.get("resource_type"),
        resource_id: row.get("resource_id"),
        ip_address: row.get("ip_address"),
        device_id: row.get("device_id"),
        details: row.get("details"),
        created_at: row.get::<DateTime<Utc>, _>("created_at"),
    }
}

impl AuditRepository for PgAuditRepository {
    /// Insert a single audit entry into `audit.audit_events`.
    async fn append(&self, entry: &AuditEntry) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO audit.audit_events \
                (id, actor_id, action, resource_type, resource_id, \
                 ip_address, device_id, details, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(entry.id)
        .bind(entry.actor_id.0)
        .bind(&entry.action)
        .bind(&entry.resource_type)
        .bind(&entry.resource_id)
        .bind(&entry.ip_address)
        .bind(&entry.device_id)
        .bind(&entry.details)
        .bind(entry.created_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Query audit entries with dynamic filtering.
    ///
    /// Builds a `WHERE` clause from the non-`None` fields in [`AuditFilter`].
    /// Results are ordered by `created_at DESC` and paginated via `limit`/`offset`.
    async fn query(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, DbError> {
        let mut builder = sqlx::QueryBuilder::<sqlx::Postgres>::new(
            "SELECT id, actor_id, action, resource_type, resource_id, \
                    ip_address, device_id, details, created_at \
             FROM audit.audit_events WHERE TRUE",
        );

        if let Some(actor_id) = &filter.actor_id {
            builder.push(" AND actor_id = ");
            builder.push_bind(actor_id.0);
        }

        if let Some(action) = &filter.action {
            builder.push(" AND action = ");
            builder.push_bind(action);
        }

        if let Some(resource_type) = &filter.resource_type {
            builder.push(" AND resource_type = ");
            builder.push_bind(resource_type);
        }

        if let Some(from) = &filter.from {
            builder.push(" AND created_at >= ");
            builder.push_bind(*from);
        }

        if let Some(to) = &filter.to {
            builder.push(" AND created_at <= ");
            builder.push_bind(*to);
        }

        builder.push(" ORDER BY created_at DESC");

        if let Some(limit) = filter.limit {
            builder.push(" LIMIT ");
            builder.push_bind(limit);
        }

        if let Some(offset) = filter.offset {
            builder.push(" OFFSET ");
            builder.push_bind(offset);
        }

        let rows = builder
            .build()
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(map_audit_row).collect())
    }
}
