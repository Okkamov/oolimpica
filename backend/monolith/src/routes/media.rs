//! Media route handlers: upload initiation, asset retrieval, and listing.
//!
//! Delegates to [`MediaService`] and maps [`MediaError`] variants to
//! appropriate HTTP status codes.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use ool_media::error::MediaError;
use ool_media::handlers::{InitiateUploadRequest, MediaAssetResponse};
use ool_media::types::{MediaId, UploadRequest};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

/// Map a [`MediaError`] to the appropriate HTTP status code and JSON body.
fn media_error(e: MediaError) -> ApiError {
    match &e {
        MediaError::NotFound(_) => {
            (StatusCode::NOT_FOUND, Json(json!({"error": e.to_string()})))
        }
        MediaError::UnsupportedFormat(_) => {
            (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()})))
        }
        MediaError::FileTooLarge { .. } => (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error": e.to_string()})),
        ),
        _ => internal_error(e),
    }
}

/// Convert a domain `MediaAsset` into the API response DTO.
fn asset_to_response(asset: ool_media::types::MediaAsset) -> MediaAssetResponse {
    MediaAssetResponse {
        id: asset.id.into_inner(),
        owner_id: asset.owner_id.into_inner(),
        media_type: serde_json::to_value(&asset.media_type)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_else(|| format!("{:?}", asset.media_type)),
        original_filename: asset.original_filename,
        mime_type: asset.mime_type,
        size_bytes: asset.size_bytes,
        storage_key: asset.storage_key,
        cdn_url: asset.cdn_url,
        processing_status: serde_json::to_value(&asset.processing_status)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_else(|| format!("{:?}", asset.processing_status)),
        created_at: asset.created_at,
        updated_at: asset.updated_at,
    }
}

/// Default limit for listing assets.
fn default_limit() -> u32 {
    50
}

/// Query parameters for listing media assets.
#[derive(Debug, Deserialize)]
struct ListAssetsQuery {
    /// Maximum number of assets to return.
    #[serde(default = "default_limit")]
    limit: u32,
}

/// Build the `/media` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/upload", post(initiate_upload))
        .route("/", get(list_assets))
        .route("/{media_id}", get(get_asset))
}

/// `POST /media/upload` — initiate a new media upload (auth required).
///
/// Validates the MIME type and file size, then creates a pending media asset
/// record and returns its metadata.
async fn initiate_upload(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<InitiateUploadRequest>,
) -> Result<(StatusCode, Json<MediaAssetResponse>), ApiError> {
    let request = UploadRequest {
        original_filename: body.original_filename,
        mime_type: body.mime_type,
        size_bytes: body.size_bytes,
    };

    let asset = state
        .media
        .initiate_upload(auth.user_id, request)
        .await
        .map_err(media_error)?;

    Ok((StatusCode::CREATED, Json(asset_to_response(asset))))
}

/// `GET /media/{media_id}` — retrieve a media asset by ID.
///
/// Returns the full asset metadata including processing status and CDN URL.
async fn get_asset(
    State(state): State<SharedState>,
    Path(media_id): Path<Uuid>,
) -> Result<Json<MediaAssetResponse>, ApiError> {
    let asset = state
        .media
        .get_asset(MediaId(media_id))
        .await
        .map_err(media_error)?;

    Ok(Json(asset_to_response(asset)))
}

/// `GET /media` — list the authenticated user's media assets (auth required).
///
/// Supports an optional `limit` query parameter (defaults to 50).
async fn list_assets(
    auth: AuthUser,
    State(state): State<SharedState>,
    Query(params): Query<ListAssetsQuery>,
) -> Result<Json<Vec<MediaAssetResponse>>, ApiError> {
    let assets = state
        .media
        .list_assets(auth.user_id, params.limit)
        .await
        .map_err(media_error)?;

    let items: Vec<MediaAssetResponse> = assets.into_iter().map(asset_to_response).collect();

    Ok(Json(items))
}
