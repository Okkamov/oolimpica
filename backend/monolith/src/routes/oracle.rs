//! Oracle registration and message submission route handlers.
//!
//! Provides endpoints to register oracles, retrieve oracle details,
//! submit structured messages, and deactivate oracles. All mutating
//! endpoints require authentication via [`AuthUser`].

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use uuid::Uuid;

use ool_domain::oracle::{NewOracleMessage, OracleId};
use ool_oracle::error::OracleError;
use ool_oracle::handlers::{
    MessageResponse, OracleResponse, RegisterOracleRequest, SubmitMessageRequest,
};

use crate::extractors::AuthUser;
use crate::state::SharedState;

/// Convenience alias for handler error responses.
type ApiError = (StatusCode, Json<Value>);

/// Map an [`OracleError`] to the appropriate HTTP status code and JSON body.
fn oracle_error(e: OracleError) -> ApiError {
    let (status, msg) = match &e {
        OracleError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        OracleError::NotActive(_) => (StatusCode::CONFLICT, e.to_string()),
        OracleError::SchemaValidationFailed(_) => (StatusCode::BAD_REQUEST, e.to_string()),
        OracleError::AlreadyRegistered(_) => (StatusCode::CONFLICT, e.to_string()),
        OracleError::Unauthorized(_) => (StatusCode::FORBIDDEN, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/oracles` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/", post(register_oracle))
        .route("/{oracle_id}", get(get_oracle))
        .route("/{oracle_id}/messages", post(submit_message))
        .route("/{oracle_id}/deactivate", post(deactivate_oracle))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /oracles` — register a new oracle for an activity.
///
/// Requires authentication. The authenticated user becomes the oracle's owner.
async fn register_oracle(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<RegisterOracleRequest>,
) -> Result<(StatusCode, Json<OracleResponse>), ApiError> {
    let reg = state
        .oracle
        .register(
            auth.user_id,
            body.activity_id,
            body.name,
            body.message_schema,
        )
        .await
        .map_err(oracle_error)?;

    Ok((StatusCode::CREATED, Json(OracleResponse::from(reg))))
}

/// `GET /oracles/{oracle_id}` — retrieve a single oracle registration.
///
/// Returns 404 if the oracle does not exist.
async fn get_oracle(
    State(state): State<SharedState>,
    Path(oracle_id): Path<Uuid>,
) -> Result<Json<OracleResponse>, ApiError> {
    let reg = state
        .oracle
        .get_oracle(OracleId(oracle_id))
        .await
        .map_err(oracle_error)?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({"error": format!("oracle not found: {oracle_id}")})),
            )
        })?;

    Ok(Json(OracleResponse::from(reg)))
}

/// `POST /oracles/{oracle_id}/messages` — submit a structured message.
///
/// Requires authentication. The message is validated against the oracle's
/// registered schema before being persisted.
async fn submit_message(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(oracle_id): Path<Uuid>,
    Json(body): Json<SubmitMessageRequest>,
) -> Result<(StatusCode, Json<MessageResponse>), ApiError> {
    let new_msg = NewOracleMessage {
        schema_version: body.schema_version,
        message_type: body.message_type,
        data: body.data,
    };

    let msg = state
        .oracle
        .submit_message(OracleId(oracle_id), new_msg)
        .await
        .map_err(oracle_error)?;

    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            id: msg.id,
            oracle_id: msg.oracle_id,
            timestamp: msg.timestamp.to_rfc3339(),
        }),
    ))
}

/// `POST /oracles/{oracle_id}/deactivate` — deactivate an oracle.
///
/// Requires authentication. After deactivation the oracle can no longer
/// accept messages.
async fn deactivate_oracle(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(oracle_id): Path<Uuid>,
) -> Result<Json<OracleResponse>, ApiError> {
    let reg = state
        .oracle
        .deactivate(OracleId(oracle_id))
        .await
        .map_err(oracle_error)?;

    Ok(Json(OracleResponse::from(reg)))
}
