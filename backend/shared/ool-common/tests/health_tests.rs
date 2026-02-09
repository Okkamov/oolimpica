//! Tests for the health check endpoint.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use tower::ServiceExt;

#[tokio::test]
async fn test_healthz_returns_200_with_status_json() {
    let app = Router::new().route("/healthz", get(ool_common::health::health_handler));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn test_healthz_includes_service_name_and_version() {
    let app = Router::new().route("/healthz", get(ool_common::health::health_handler));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json["service"].is_string());
    assert!(json["version"].is_string());
    assert!(!json["service"].as_str().unwrap().is_empty());
    assert!(!json["version"].as_str().unwrap().is_empty());
}
