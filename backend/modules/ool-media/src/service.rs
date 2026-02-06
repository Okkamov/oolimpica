//! Core media service implementing upload initiation and processing lifecycle.

use chrono::Utc;
use ool_domain::user::UserId;
use tracing::info;

use crate::error::MediaError;
use crate::repository::MediaRepository;
use crate::types::{
    MediaAsset, MediaId, MediaType, ProcessingStatus, UploadRequest, ALLOWED_MIME_TYPES,
    MAX_FILE_SIZE,
};

/// Service responsible for media upload metadata and processing pipeline tracking.
///
/// Generic over the repository implementation so it can be tested with mocks.
pub struct MediaService<R: MediaRepository> {
    repo: R,
}

impl<R: MediaRepository> MediaService<R> {
    /// Create a new `MediaService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Initiate a new media upload.
    ///
    /// Validates the MIME type and file size, creates a [`MediaAsset`] record
    /// with [`ProcessingStatus::Pending`], and generates a deterministic storage key.
    ///
    /// # Errors
    ///
    /// - [`MediaError::UnsupportedFormat`] if the MIME type is not in [`ALLOWED_MIME_TYPES`].
    /// - [`MediaError::FileTooLarge`] if `size_bytes` exceeds [`MAX_FILE_SIZE`].
    /// - [`MediaError::Database`] if the repository insert fails.
    pub async fn initiate_upload(
        &self,
        owner_id: UserId,
        request: UploadRequest,
    ) -> Result<MediaAsset, MediaError> {
        // Validate MIME type.
        if !ALLOWED_MIME_TYPES.contains(&request.mime_type.as_str()) {
            return Err(MediaError::UnsupportedFormat(request.mime_type));
        }

        // Validate file size.
        if request.size_bytes > MAX_FILE_SIZE {
            return Err(MediaError::FileTooLarge {
                size_bytes: request.size_bytes,
                max_bytes: MAX_FILE_SIZE,
            });
        }

        let media_id = MediaId::new();
        let media_type = MediaType::from_mime(&request.mime_type);
        let storage_key = format!(
            "media/{}/{}/{}",
            owner_id, media_id, request.original_filename
        );
        let now = Utc::now();

        let asset = MediaAsset {
            id: media_id,
            owner_id,
            media_type,
            original_filename: request.original_filename,
            mime_type: request.mime_type,
            size_bytes: request.size_bytes,
            storage_key,
            cdn_url: None,
            processing_status: ProcessingStatus::Pending,
            metadata: serde_json::Value::Object(serde_json::Map::new()),
            created_at: now,
            updated_at: now,
        };

        let created = self.repo.create_asset(&asset).await?;
        info!(media_id = %created.id, "media upload initiated");
        Ok(created)
    }

    /// Transition a media asset to [`ProcessingStatus::Processing`].
    ///
    /// # Errors
    ///
    /// - [`MediaError::NotFound`] if no asset matches the given ID.
    /// - [`MediaError::Database`] if the repository update fails.
    pub async fn mark_processing(&self, media_id: MediaId) -> Result<(), MediaError> {
        self.ensure_exists(media_id).await?;
        self.repo
            .update_status(media_id, ProcessingStatus::Processing, None)
            .await?;
        info!(%media_id, "media processing started");
        Ok(())
    }

    /// Transition a media asset to [`ProcessingStatus::Completed`] with a CDN URL.
    ///
    /// # Errors
    ///
    /// - [`MediaError::NotFound`] if no asset matches the given ID.
    /// - [`MediaError::Database`] if the repository update fails.
    pub async fn mark_completed(
        &self,
        media_id: MediaId,
        cdn_url: String,
    ) -> Result<(), MediaError> {
        self.ensure_exists(media_id).await?;
        self.repo
            .update_status(media_id, ProcessingStatus::Completed, Some(cdn_url))
            .await?;
        info!(%media_id, "media processing completed");
        Ok(())
    }

    /// Transition a media asset to [`ProcessingStatus::Failed`].
    ///
    /// # Errors
    ///
    /// - [`MediaError::NotFound`] if no asset matches the given ID.
    /// - [`MediaError::Database`] if the repository update fails.
    pub async fn mark_failed(&self, media_id: MediaId) -> Result<(), MediaError> {
        self.ensure_exists(media_id).await?;
        self.repo
            .update_status(media_id, ProcessingStatus::Failed, None)
            .await?;
        info!(%media_id, "media processing failed");
        Ok(())
    }

    /// Retrieve a media asset by its identifier.
    ///
    /// # Errors
    ///
    /// - [`MediaError::NotFound`] if no asset matches the given ID.
    /// - [`MediaError::Database`] if the repository query fails.
    pub async fn get_asset(&self, media_id: MediaId) -> Result<MediaAsset, MediaError> {
        self.repo
            .find_by_id(media_id)
            .await?
            .ok_or_else(|| MediaError::NotFound(media_id.to_string()))
    }

    /// List media assets belonging to a user, ordered by creation time descending.
    ///
    /// # Errors
    ///
    /// - [`MediaError::Database`] if the repository query fails.
    pub async fn list_assets(
        &self,
        owner_id: UserId,
        limit: u32,
    ) -> Result<Vec<MediaAsset>, MediaError> {
        let assets = self.repo.list_by_owner(owner_id, limit).await?;
        Ok(assets)
    }

    // ── Private helpers ──────────────────────────────────────────────────

    /// Verify that an asset with the given ID exists.
    async fn ensure_exists(&self, media_id: MediaId) -> Result<MediaAsset, MediaError> {
        self.repo
            .find_by_id(media_id)
            .await?
            .ok_or_else(|| MediaError::NotFound(media_id.to_string()))
    }
}
