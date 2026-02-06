//! PostgreSQL-backed implementation of [`ModerationRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `moderation` schema.

use ool_db::pool::DbPool;
use ool_db::DbError;
use ool_domain::moderation::{ContentReport, ReportId, ReportStatus};
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

use crate::repository::ModerationRepository;
use crate::types::{ModerationDecision, ReportFilter};

/// PostgreSQL implementation of the [`ModerationRepository`] trait.
///
/// Operates against the `moderation.content_reports` and
/// `moderation.moderation_actions` tables using `sqlx::PgPool`.
pub struct PgModerationRepository {
    pool: DbPool,
}

impl PgModerationRepository {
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

/// Map a [`sqlx::postgres::PgRow`] to a [`ContentReport`].
fn row_to_report(row: &sqlx::postgres::PgRow) -> Result<ContentReport, DbError> {
    Ok(ContentReport {
        id: ReportId(row.try_get::<Uuid, _>("id").map_err(sqlx::Error::from)?),
        reporter_id: UserId(
            row.try_get::<Uuid, _>("reporter_id")
                .map_err(sqlx::Error::from)?,
        ),
        target_type: row.try_get("target_type").map_err(sqlx::Error::from)?,
        target_id: row.try_get("target_id").map_err(sqlx::Error::from)?,
        reason: row.try_get("reason").map_err(sqlx::Error::from)?,
        description: row.try_get("description").map_err(sqlx::Error::from)?,
        tier: text_to_enum(
            row.try_get::<&str, _>("tier").map_err(sqlx::Error::from)?,
        )?,
        status: text_to_enum(
            row.try_get::<&str, _>("status").map_err(sqlx::Error::from)?,
        )?,
        created_at: row.try_get("created_at").map_err(sqlx::Error::from)?,
        resolved_at: row.try_get("resolved_at").map_err(sqlx::Error::from)?,
    })
}

// ── Trait Implementation ───────────────────────────────────────────────────

impl ModerationRepository for PgModerationRepository {
    /// Persist a new content report and return the stored entity.
    ///
    /// The caller provides the full [`ContentReport`] (including its ID).
    /// The row is inserted and returned via `RETURNING *`.
    async fn create_report(
        &self,
        report: &ContentReport,
    ) -> Result<ContentReport, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO moderation.content_reports (
                id, reporter_id, target_type, target_id,
                reason, description, tier, status,
                created_at, resolved_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
        )
        .bind(report.id.0)
        .bind(report.reporter_id.0)
        .bind(&report.target_type)
        .bind(report.target_id)
        .bind(&report.reason)
        .bind(&report.description)
        .bind(enum_to_text(&report.tier))
        .bind(enum_to_text(&report.status))
        .bind(report.created_at)
        .bind(report.resolved_at)
        .fetch_one(self.pool.inner())
        .await?;

        row_to_report(&row)
    }

    /// Look up a single report by its ID.
    ///
    /// Returns `Ok(None)` when no matching row exists.
    async fn find_report_by_id(
        &self,
        id: ReportId,
    ) -> Result<Option<ContentReport>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT * FROM moderation.content_reports WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => Ok(Some(row_to_report(&row)?)),
            None => Ok(None),
        }
    }

    /// List reports matching the given filter criteria.
    ///
    /// Builds a dynamic `WHERE` clause from the non-`None` filter fields and
    /// applies `LIMIT` / `OFFSET` for pagination.
    async fn list_reports(
        &self,
        filter: &ReportFilter,
    ) -> Result<Vec<ContentReport>, DbError> {
        let mut sql = String::from(
            "SELECT * FROM moderation.content_reports WHERE true",
        );
        let mut bind_idx: u32 = 0;

        let mut next_param = || {
            bind_idx += 1;
            format!("${bind_idx}")
        };

        if filter.status.is_some() {
            sql.push_str(&format!(" AND status = {}", next_param()));
        }
        if filter.tier.is_some() {
            sql.push_str(&format!(" AND tier = {}", next_param()));
        }
        if filter.target_type.is_some() {
            sql.push_str(&format!(" AND target_type = {}", next_param()));
        }

        sql.push_str(" ORDER BY created_at DESC");
        sql.push_str(&format!(" LIMIT {}", next_param()));
        sql.push_str(&format!(" OFFSET {}", next_param()));

        let mut query = sqlx::query(&sql);

        if let Some(ref status) = filter.status {
            query = query.bind(enum_to_text(status));
        }
        if let Some(ref tier) = filter.tier {
            query = query.bind(enum_to_text(tier));
        }
        if let Some(ref target_type) = filter.target_type {
            query = query.bind(target_type.clone());
        }

        query = query.bind(filter.limit as i64);
        query = query.bind(filter.offset as i64);

        let rows = query.fetch_all(self.pool.inner()).await?;

        rows.iter().map(row_to_report).collect()
    }

    /// Update the status of an existing report.
    ///
    /// If the new status is `Resolved` or `Dismissed`, `resolved_at` is also
    /// set to the current timestamp.
    async fn update_status(
        &self,
        id: ReportId,
        status: ReportStatus,
    ) -> Result<(), DbError> {
        let result = sqlx::query(
            r#"
            UPDATE moderation.content_reports
            SET status = $1,
                resolved_at = CASE
                    WHEN $1 IN ('resolved', 'dismissed') THEN NOW()
                    ELSE resolved_at
                END
            WHERE id = $2
            "#,
        )
        .bind(enum_to_text(&status))
        .bind(id.0)
        .execute(self.pool.inner())
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!(
                "content report {id} not found"
            )));
        }

        Ok(())
    }

    /// Store a moderation decision (the audit trail of an action).
    ///
    /// Inserts a row into `moderation.moderation_actions` with a new UUIDv7
    /// primary key.
    async fn store_decision(
        &self,
        decision: &ModerationDecision,
    ) -> Result<(), DbError> {
        let id = Uuid::now_v7();

        sqlx::query(
            r#"
            INSERT INTO moderation.moderation_actions (
                id, report_id, moderator_id, action, reason, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(id)
        .bind(decision.report_id.0)
        .bind(decision.moderator_id.0)
        .bind(enum_to_text(&decision.action))
        .bind(&decision.reason)
        .bind(decision.decided_at)
        .execute(self.pool.inner())
        .await?;

        Ok(())
    }
}
