//! PostgreSQL-backed implementation of [`MediaRepository`].
//!
//! Uses `sqlx` with manual row mapping against the `media` schema.
//!
//! The `media.media_objects` table does not contain all fields present on
//! [`MediaAsset`] (e.g. `cdn_url`, `processing_status`, `metadata`,
//! `media_type`, `updated_at`).  Missing columns are filled with sensible
//! defaults when reading rows; `update_status` is a no-op until the schema
//! evolves.

use chrono::{DateTime, Utc};
use ool_db::pool::DbPool;
use ool_db::DbError;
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
/// Columns not present in the DB table are filled with defaults:
/// - `media_type` — inferred from `content_type` via [`MediaType::from_mime`].
/// - `cdn_url` — `None`.
/// - `processing_status` — [`ProcessingStatus::Pending`].
/// - `metadata` — empty JSON object (`{}`).
/// - `updated_at` — set equal to `created_at`.
fn row_to_media_asset(row: &sqlx::postgres::PgRow) -> Result<MediaAsset, DbError> {
    let content_type: String = row.try_get("content_type").map_err(sqlx::Error::from)?;
    let created_at: DateTime<Utc> = row.try_get("created_at").map_err(sqlx::Error::from)?;

    Ok(MediaAsset {
        id: MediaId(row.try_get::<Uuid, _>("id").map_err(sqlx::Error::from)?),
        owner_id: UserId(
            row.try_get::<Uuid, _>("uploader_id")
                .map_err(sqlx::Error::from)?,
        ),
        media_type: MediaType::from_mime(&content_type),
        original_filename: row.try_get("filename").map_err(sqlx::Error::from)?,
        mime_type: content_type,
        size_bytes: row
            .try_get::<i64, _>("size_bytes")
            .map_err(sqlx::Error::from)? as u64,
        storage_key: row.try_get("storage_key").map_err(sqlx::Error::from)?,
        cdn_url: None,
        processing_status: ProcessingStatus::Pending,
        metadata: serde_json::Value::Object(serde_json::Map::new()),
        created_at,
        updated_at: created_at,
    })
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
                size_bytes, storage_key
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, uploader_id, filename, content_type,
                      size_bytes, storage_key, created_at
            "#,
        )
        .bind(asset.id.0)
        .bind(asset.owner_id.0)
        .bind(&asset.original_filename)
        .bind(&asset.mime_type)
        .bind(asset.size_bytes as i64)
        .bind(&asset.storage_key)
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
                    size_bytes, storage_key, created_at \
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
    /// The current `media.media_objects` table does not have `status` or
    /// `cdn_url` columns, so this method is a **no-op** that returns `Ok(())`.
    /// It will perform real updates once the schema evolves.
    async fn update_status(
        &self,
        _id: MediaId,
        _status: ProcessingStatus,
        _cdn_url: Option<String>,
    ) -> Result<(), DbError> {
        // No-op: the table lacks status / cdn_url columns for now.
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
                   size_bytes, storage_key, created_at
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
