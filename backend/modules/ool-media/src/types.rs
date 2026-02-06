//! Media-specific domain types, constants, and helpers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use ool_domain::user::UserId;

// ── Identifiers ──────────────────────────────────────────────────────────

/// Strongly-typed media asset identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MediaId(pub Uuid);

impl MediaId {
    /// Create a new time-ordered media ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) media ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for MediaId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for MediaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for MediaId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── Enumerations ─────────────────────────────────────────────────────────

/// High-level category of a media asset, inferred from its MIME type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    /// Still images (JPEG, PNG, WebP, GIF).
    Image,
    /// Video files (MP4, WebM).
    Video,
    /// Audio files (MP3, OGG, etc.).
    Audio,
    /// Any other document type (PDF, ZIP, etc.).
    Document,
}

impl MediaType {
    /// Infer the [`MediaType`] from a MIME type string.
    ///
    /// Uses the MIME type prefix: `image/*` → [`Image`](MediaType::Image),
    /// `video/*` → [`Video`](MediaType::Video), `audio/*` → [`Audio`](MediaType::Audio),
    /// everything else → [`Document`](MediaType::Document).
    pub fn from_mime(mime: &str) -> Self {
        if mime.starts_with("image/") {
            MediaType::Image
        } else if mime.starts_with("video/") {
            MediaType::Video
        } else if mime.starts_with("audio/") {
            MediaType::Audio
        } else {
            MediaType::Document
        }
    }
}

/// Current processing pipeline status for a media asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessingStatus {
    /// Upload registered; waiting for processing to start.
    Pending,
    /// Actively being processed (transcoding, thumbnail generation, etc.).
    Processing,
    /// Processing finished successfully; CDN URL is available.
    Completed,
    /// Processing failed; see logs for details.
    Failed,
}

// ── Core Structs ─────────────────────────────────────────────────────────

/// A media asset tracked by the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAsset {
    /// Unique identifier for this asset.
    pub id: MediaId,
    /// The user who uploaded the asset.
    pub owner_id: UserId,
    /// High-level media category.
    pub media_type: MediaType,
    /// Original filename as provided by the uploader.
    pub original_filename: String,
    /// MIME type of the uploaded file (e.g. `image/jpeg`).
    pub mime_type: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Object storage key (S3 / CDN path).
    pub storage_key: String,
    /// Public CDN URL, available after processing completes.
    pub cdn_url: Option<String>,
    /// Current processing pipeline status.
    pub processing_status: ProcessingStatus,
    /// Arbitrary metadata (width, height, duration, codec, etc.).
    pub metadata: serde_json::Value,
    /// When the asset record was created.
    pub created_at: DateTime<Utc>,
    /// When the asset record was last updated.
    pub updated_at: DateTime<Utc>,
}

/// Request payload to initiate a new media upload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadRequest {
    /// Original filename of the file being uploaded.
    pub original_filename: String,
    /// MIME type of the file being uploaded.
    pub mime_type: String,
    /// File size in bytes.
    pub size_bytes: u64,
}

// ── Constants ────────────────────────────────────────────────────────────

/// Maximum allowed file size in bytes (100 MB).
pub const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;

/// MIME types accepted for image uploads.
pub const ALLOWED_IMAGE_TYPES: &[&str] = &["image/jpeg", "image/png", "image/webp", "image/gif"];

/// MIME types accepted for video uploads.
pub const ALLOWED_VIDEO_TYPES: &[&str] = &["video/mp4", "video/webm"];

/// All MIME types accepted for upload (images + videos).
pub const ALLOWED_MIME_TYPES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
    "video/mp4",
    "video/webm",
];
