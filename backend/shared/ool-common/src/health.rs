//! Health check endpoint handler.

use axum::Json;
use axum::response::IntoResponse;
use serde::Serialize;

/// Health check response body.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

/// Returns a JSON health response indicating the service is alive.
///
/// The service name and version are compiled from environment/constants.
pub async fn healthz(service_name: &str) -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: service_name.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Axum handler for `GET /healthz`.
pub async fn health_handler() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "oolimpica".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
