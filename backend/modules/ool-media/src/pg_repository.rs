//! PostgreSQL-backed implementation of [`MediaRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `media` schema.
//!
//! The `media.media_objects` table stores upload metadata, lifecycle status,
//! and optional CDN publication information for each media asset.

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_db::pool::DbPool;
use ool_domain::user::UserId;
use sqlx::Row;
use uuid::Uuid;

use crate::repository::MediaRepository;
use crate::types::{MediaAsset, MediaId, MediaType, ProcessingStatus};

/// PostgreSQL implementation of the [`MediaRepository`] trait.
///
/// Operates against the `media.media_objects` table using `sqlx::PgPool`.
pub struct PgMediaRepository {
    /// The connection pool used for all database operations.
    pool: DbPool,
}

impl PgMediaRepository {
    /// Create a new repository backed by the given connection pool.
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

// ── Helpers ────────────────────────────────────────────────────────────────

/// Map a [`sqlx::postgres::PgRow`] from `media.media_objects` into a
/// [`MediaAsset`].
///
fn row_to_media_asset(row: &sqlx::postgres::PgRow) -> Result<MediaAsset, DbError> {
    let content_type: String = row.try_get("content_type")?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let processing_status = row
        .try_get::<String, _>("processing_status")
        .ok()
        .as_deref()
        .map(processing_status_from_text)
        .transpose()?
        .unwrap_or(ProcessingStatus::Pending);
    let updated_at: DateTime<Utc> = row.try_get("updated_at").unwrap_or(created_at);

    Ok(MediaAsset {
        id: MediaId(row.try_get::<Uuid, _>("id")?),
        owner_id: UserId(row.try_get::<Uuid, _>("uploader_id")?),
        media_type: MediaType::from_mime(&content_type),
        original_filename: row.try_get("filename")?,
        mime_type: content_type,
        size_bytes: row.try_get::<i64, _>("size_bytes")? as u64,
        storage_key: row.try_get("storage_key")?,
        cdn_url: row.try_get("cdn_url").ok(),
        processing_status,
        metadata: serde_json::Value::Object(serde_json::Map::new()),
        created_at,
        updated_at,
    })
}

fn processing_status_from_text(text: &str) -> Result<ProcessingStatus, DbError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|e| DbError::Query(format!("failed to deserialize processing_status: {e}")))
}

fn processing_status_to_text(status: ProcessingStatus) -> &'static str {
    match status {
        ProcessingStatus::Pending => "pending",
        ProcessingStatus::Processing => "processing",
        ProcessingStatus::Completed => "completed",
        ProcessingStatus::Failed => "failed",
    }
}

// ── Trait Implementation ───────────────────────────────────────────────────

impl MediaRepository for PgMediaRepository {
    /// Insert a new media asset record into `media.media_objects`.
    ///
    /// Only the columns that exist in the table are persisted; the returned
    /// [`MediaAsset`] is reconstructed from the `RETURNING` row with defaults
    /// for the missing fields.
    async fn create_asset(&self, asset: &MediaAsset) -> Result<MediaAsset, DbError> {
        let row = sqlx::query(
            r#"
            INSERT INTO media.media_objects (
                id, uploader_id, filename, content_type,
                size_bytes, storage_key, processing_status
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, uploader_id, filename, content_type,
                      size_bytes, storage_key, cdn_url,
                      processing_status, created_at, updated_at
            "#,
        )
        .bind(asset.id.0)
        .bind(asset.owner_id.0)
        .bind(&asset.original_filename)
        .bind(&asset.mime_type)
        .bind(asset.size_bytes as i64)
        .bind(&asset.storage_key)
        .bind(processing_status_to_text(asset.processing_status))
        .fetch_one(self.pool.inner())
        .await?;

        row_to_media_asset(&row)
    }

    /// Find a media asset by its unique identifier.
    ///
    /// Returns `Ok(None)` when no matching row exists.
    async fn find_by_id(&self, id: MediaId) -> Result<Option<MediaAsset>, DbError> {
        let maybe_row = sqlx::query(
            "SELECT id, uploader_id, filename, content_type, \
                    size_bytes, storage_key, cdn_url, processing_status, \
                    created_at, updated_at \
             FROM media.media_objects WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(self.pool.inner())
        .await?;

        match maybe_row {
            Some(row) => Ok(Some(row_to_media_asset(&row)?)),
            None => Ok(None),
        }
    }

    /// Update the processing status (and optionally the CDN URL) of a media asset.
    ///
    async fn update_status(
        &self,
        id: MediaId,
        status: ProcessingStatus,
        cdn_url: Option<String>,
    ) -> Result<(), DbError> {
        let result = sqlx::query(
            r#"
            UPDATE media.media_objects
            SET processing_status = $1,
                cdn_url = COALESCE($2, cdn_url),
                updated_at = NOW()
            WHERE id = $3
            "#,
        )
        .bind(processing_status_to_text(status))
        .bind(cdn_url)
        .bind(id.0)
        .execute(self.pool.inner())
        .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!("media asset {id} not found")));
        }

        Ok(())
    }

    /// List media assets owned by a given user, ordered by creation time descending.
    async fn list_by_owner(
        &self,
        owner_id: UserId,
        limit: u32,
    ) -> Result<Vec<MediaAsset>, DbError> {
        let rows = sqlx::query(
            r#"
            SELECT id, uploader_id, filename, content_type,
                   size_bytes, storage_key, cdn_url,
                   processing_status, created_at, updated_at
            FROM media.media_objects
            WHERE uploader_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
        )
        .bind(owner_id.0)
        .bind(limit as i64)
        .fetch_all(self.pool.inner())
        .await?;

        rows.iter().map(row_to_media_asset).collect()
    }
}
