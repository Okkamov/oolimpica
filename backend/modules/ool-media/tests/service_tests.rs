//! Tests for the media service using a mock repository.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use ool_db::DbError;
use ool_domain::user::UserId;
use ool_media::repository::MediaRepository;
use ool_media::service::MediaService;
use ool_media::types::{
    MediaAsset, MediaId, MediaType, ProcessingStatus, UploadRequest, MAX_FILE_SIZE,
};

// ── Mock Repository ─────────────────────────────────────────────────────

/// In-memory mock implementation of [`MediaRepository`] for testing.
struct MockMediaRepository {
    assets: Arc<Mutex<HashMap<MediaId, MediaAsset>>>,
}

impl MockMediaRepository {
    fn new() -> Self {
        Self {
            assets: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl MediaRepository for MockMediaRepository {
    fn create_asset(
        &self,
        asset: &MediaAsset,
    ) -> impl std::future::Future<Output = Result<MediaAsset, DbError>> + Send {
        let assets = self.assets.clone();
        let asset = asset.clone();
        async move {
            let mut map = assets.lock().unwrap();
            map.insert(asset.id, asset.clone());
            Ok(asset)
        }
    }

    fn find_by_id(
        &self,
        id: MediaId,
    ) -> impl std::future::Future<Output = Result<Option<MediaAsset>, DbError>> + Send {
        let assets = self.assets.clone();
        async move {
            let map = assets.lock().unwrap();
            Ok(map.get(&id).cloned())
        }
    }

    fn update_status(
        &self,
        id: MediaId,
        status: ProcessingStatus,
        cdn_url: Option<String>,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send {
        let assets = self.assets.clone();
        async move {
            let mut map = assets.lock().unwrap();
            if let Some(asset) = map.get_mut(&id) {
                asset.processing_status = status;
                if let Some(url) = cdn_url {
                    asset.cdn_url = Some(url);
                }
                asset.updated_at = Utc::now();
                Ok(())
            } else {
                Err(DbError::NotFound(format!("media asset {id} not found")))
            }
        }
    }

    fn list_by_owner(
        &self,
        owner_id: UserId,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<MediaAsset>, DbError>> + Send {
        let assets = self.assets.clone();
        async move {
            let map = assets.lock().unwrap();
            let mut result: Vec<MediaAsset> = map
                .values()
                .filter(|a| a.owner_id == owner_id)
                .cloned()
                .collect();
            result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            result.truncate(limit as usize);
            Ok(result)
        }
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn initiate_upload_with_valid_image() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let owner_id = UserId::new();
        let request = UploadRequest {
            original_filename: "photo.jpg".to_string(),
            mime_type: "image/jpeg".to_string(),
            size_bytes: 1024 * 1024, // 1 MB
        };

        let asset = service.initiate_upload(owner_id, request).await.unwrap();

        assert_eq!(asset.owner_id, owner_id);
        assert_eq!(asset.media_type, MediaType::Image);
        assert_eq!(asset.original_filename, "photo.jpg");
        assert_eq!(asset.mime_type, "image/jpeg");
        assert_eq!(asset.size_bytes, 1024 * 1024);
        assert_eq!(asset.processing_status, ProcessingStatus::Pending);
        assert!(asset.cdn_url.is_none());
        assert!(
            asset.storage_key.starts_with("media/"),
            "storage_key should start with media/: {}",
            asset.storage_key
        );
        assert!(
            asset.storage_key.ends_with("/photo.jpg"),
            "storage_key should end with filename: {}",
            asset.storage_key
        );
        assert!(
            asset.storage_key.contains(&owner_id.to_string()),
            "storage_key should contain owner_id: {}",
            asset.storage_key
        );
        assert!(
            asset.storage_key.contains(&asset.id.to_string()),
            "storage_key should contain media_id: {}",
            asset.storage_key
        );
    });
}

#[test]
fn reject_unsupported_mime_type() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let request = UploadRequest {
            original_filename: "malware.exe".to_string(),
            mime_type: "application/x-msdownload".to_string(),
            size_bytes: 1024,
        };

        let result = service.initiate_upload(UserId::new(), request).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("unsupported"),
            "should mention unsupported: {msg}"
        );
    });
}

#[test]
fn reject_file_too_large() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let request = UploadRequest {
            original_filename: "huge_video.mp4".to_string(),
            mime_type: "video/mp4".to_string(),
            size_bytes: MAX_FILE_SIZE + 1,
        };

        let result = service.initiate_upload(UserId::new(), request).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("too large"),
            "should mention too large: {msg}"
        );
    });
}

#[test]
fn processing_lifecycle_pending_to_completed() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let owner_id = UserId::new();
        let request = UploadRequest {
            original_filename: "clip.mp4".to_string(),
            mime_type: "video/mp4".to_string(),
            size_bytes: 5 * 1024 * 1024, // 5 MB
        };

        // 1. Initiate upload — status should be Pending.
        let asset = service.initiate_upload(owner_id, request).await.unwrap();
        assert_eq!(asset.processing_status, ProcessingStatus::Pending);
        assert!(asset.cdn_url.is_none());

        // 2. Mark processing — status should be Processing.
        service.mark_processing(asset.id).await.unwrap();
        let updated = service.get_asset(asset.id).await.unwrap();
        assert_eq!(updated.processing_status, ProcessingStatus::Processing);
        assert!(updated.cdn_url.is_none());

        // 3. Mark completed — status should be Completed with CDN URL.
        let cdn_url = "https://cdn.example.com/media/clip.mp4".to_string();
        service
            .mark_completed(asset.id, cdn_url.clone())
            .await
            .unwrap();
        let completed = service.get_asset(asset.id).await.unwrap();
        assert_eq!(completed.processing_status, ProcessingStatus::Completed);
        assert_eq!(completed.cdn_url.as_deref(), Some(cdn_url.as_str()));
    });
}

#[test]
fn mark_failed_sets_failed_status() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let owner_id = UserId::new();
        let request = UploadRequest {
            original_filename: "broken.png".to_string(),
            mime_type: "image/png".to_string(),
            size_bytes: 2048,
        };

        let asset = service.initiate_upload(owner_id, request).await.unwrap();

        // Move to processing, then fail.
        service.mark_processing(asset.id).await.unwrap();
        service.mark_failed(asset.id).await.unwrap();

        let failed = service.get_asset(asset.id).await.unwrap();
        assert_eq!(failed.processing_status, ProcessingStatus::Failed);
        assert!(failed.cdn_url.is_none());
    });
}

#[test]
fn get_asset_not_found() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let result = service.get_asset(MediaId::new()).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("not found"), "should be not found: {msg}");
    });
}

#[test]
fn list_assets_returns_owner_assets_only() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);

        let owner_a = UserId::new();
        let owner_b = UserId::new();

        // Create 2 assets for owner_a and 1 for owner_b.
        for name in &["a1.jpg", "a2.png"] {
            let request = UploadRequest {
                original_filename: name.to_string(),
                mime_type: "image/jpeg".to_string(),
                size_bytes: 1024,
            };
            service.initiate_upload(owner_a, request).await.unwrap();
        }

        let request_b = UploadRequest {
            original_filename: "b1.webp".to_string(),
            mime_type: "image/webp".to_string(),
            size_bytes: 512,
        };
        service.initiate_upload(owner_b, request_b).await.unwrap();

        let assets_a = service.list_assets(owner_a, 10).await.unwrap();
        assert_eq!(assets_a.len(), 2);
        assert!(assets_a.iter().all(|a| a.owner_id == owner_a));

        let assets_b = service.list_assets(owner_b, 10).await.unwrap();
        assert_eq!(assets_b.len(), 1);
        assert_eq!(assets_b[0].owner_id, owner_b);
    });
}

#[test]
fn media_type_inferred_from_mime() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMediaRepository::new();
        let service = MediaService::new(repo);
        let owner_id = UserId::new();

        // Image
        let img = service
            .initiate_upload(
                owner_id,
                UploadRequest {
                    original_filename: "pic.gif".to_string(),
                    mime_type: "image/gif".to_string(),
                    size_bytes: 256,
                },
            )
            .await
            .unwrap();
        assert_eq!(img.media_type, MediaType::Image);

        // Video
        let vid = service
            .initiate_upload(
                owner_id,
                UploadRequest {
                    original_filename: "vid.webm".to_string(),
                    mime_type: "video/webm".to_string(),
                    size_bytes: 512,
                },
            )
            .await
            .unwrap();
        assert_eq!(vid.media_type, MediaType::Video);
    });
}
