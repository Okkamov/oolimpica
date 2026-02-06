//! Repository trait for media asset persistence.

use ool_db::DbError;
use ool_domain::user::UserId;

use crate::types::{MediaAsset, MediaId, ProcessingStatus};

/// Async repository abstraction for media asset storage.
///
/// Implementations may target PostgreSQL via `sqlx`, or an in-memory mock
/// for testing purposes.
pub trait MediaRepository: Send + Sync {
    /// Persist a new media asset record.
    fn create_asset(
        &self,
        asset: &MediaAsset,
    ) -> impl std::future::Future<Output = Result<MediaAsset, DbError>> + Send;

    /// Find a media asset by its unique identifier.
    fn find_by_id(
        &self,
        id: MediaId,
    ) -> impl std::future::Future<Output = Result<Option<MediaAsset>, DbError>> + Send;

    /// Update the processing status (and optionally the CDN URL) of a media asset.
    fn update_status(
        &self,
        id: MediaId,
        status: ProcessingStatus,
        cdn_url: Option<String>,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;

    /// List media assets owned by a given user, ordered by creation time descending.
    fn list_by_owner(
        &self,
        owner_id: UserId,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<MediaAsset>, DbError>> + Send;
}
