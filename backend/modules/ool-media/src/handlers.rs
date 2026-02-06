//! Data Transfer Objects for media HTTP handlers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Request body for initiating a media upload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitiateUploadRequest {
    /// Original filename of the file being uploaded.
    pub original_filename: String,
    /// MIME type of the file being uploaded (e.g. `image/jpeg`).
    pub mime_type: String,
    /// File size in bytes.
    pub size_bytes: u64,
}

/// Response returned after an upload is initiated.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAssetResponse {
    /// The media asset identifier.
    pub id: Uuid,
    /// The owning user.
    pub owner_id: Uuid,
    /// High-level media category (`image`, `video`, `audio`, `document`).
    pub media_type: String,
    /// Original filename as provided by the uploader.
    pub original_filename: String,
    /// MIME type of the uploaded file.
    pub mime_type: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Object storage key.
    pub storage_key: String,
    /// Public CDN URL, if processing has completed.
    pub cdn_url: Option<String>,
    /// Current processing status (`pending`, `processing`, `completed`, `failed`).
    pub processing_status: String,
    /// When the asset was created.
    pub created_at: DateTime<Utc>,
    /// When the asset was last updated.
    pub updated_at: DateTime<Utc>,
}

/// Request body for updating processing status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatusRequest {
    /// New processing status.
    pub status: String,
    /// CDN URL to set when status is `completed`.
    pub cdn_url: Option<String>,
}
