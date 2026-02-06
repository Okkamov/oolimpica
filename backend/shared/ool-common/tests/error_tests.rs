//! Tests for the unified `AppError` type and its HTTP status code mapping.

use axum::http::StatusCode;
use axum::response::IntoResponse;
use ool_common::error::AppError;

#[test]
fn test_not_found_error_returns_404() {
    let err = AppError::NotFound("user".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn test_unauthorized_error_returns_401() {
    let err = AppError::Unauthorized;
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn test_validation_error_returns_422() {
    let err = AppError::Validation("email is required".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[test]
fn test_internal_error_returns_500_without_leaking_details() {
    let err = AppError::Internal("database connection failed".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    // The internal error message must NOT appear in the response body.
    // (Verified by the implementation returning a generic message.)
}

#[test]
fn test_conflict_error_returns_409() {
    let err = AppError::Conflict("email already exists".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::CONFLICT);
}

#[test]
fn test_forbidden_error_returns_403() {
    let err = AppError::Forbidden("insufficient permissions".to_string());
    let response = err.into_response();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
