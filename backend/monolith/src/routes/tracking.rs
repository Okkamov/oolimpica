//! GPS tracking route handlers: session lifecycle and point ingestion.
//!
//! Provides endpoints to start tracking sessions, ingest batches of GPS/sensor
//! points, mark sessions as complete, and retrieve session details. All endpoints
//! require an authenticated user via [`AuthUser`].

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use uuid::Uuid;

use ool_domain::activity::ActivityInstanceId;
use ool_domain::tracking::{TrackingPoint, TrackingSessionId};
use ool_tracking::error::TrackingError;
use ool_tracking::handlers::{
    IngestPointsRequest, IngestPointsResponse, SessionResponse, StartSessionRequest,
};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

fn not_found(msg: &str) -> ApiError {
    (
        StatusCode::NOT_FOUND,
        Json(json!({"error": msg})),
    )
}

fn bad_request(msg: &str) -> ApiError {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({"error": msg})),
    )
}

/// Map a [`TrackingError`] to the appropriate HTTP status code and JSON body.
fn tracking_error(e: TrackingError) -> ApiError {
    match &e {
        TrackingError::SessionNotFound(_) => not_found(&e.to_string()),
        TrackingError::InvalidPoint(_)
        | TrackingError::SessionAlreadyCompleted(_)
        | TrackingError::InvalidBatch(_) => bad_request(&e.to_string()),
        _ => internal_error(e),
    }
}

/// Convert a [`TrackingSession`](ool_domain::tracking::TrackingSession) into a
/// [`SessionResponse`] DTO.
fn session_to_response(s: ool_domain::tracking::TrackingSession) -> SessionResponse {
    SessionResponse {
        id: s.id.0,
        activity_instance_id: s.activity_instance_id.0,
        user_id: s.user_id.0,
        started_at: s.started_at,
        completed_at: s.completed_at,
        point_count: s.point_count,
        total_distance_meters: s.total_distance_meters,
        total_duration_seconds: s.total_duration_seconds,
    }
}

/// Build the `/tracking` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/sessions", post(start_session))
        .route("/sessions/{session_id}", get(get_session))
        .route("/sessions/{session_id}/points", post(ingest_points))
        .route("/sessions/{session_id}/complete", post(complete_session))
}

/// `POST /tracking/sessions` — start a new tracking session.
///
/// Creates a tracking session linked to the given activity instance and the
/// authenticated user. Returns the newly created session details.
async fn start_session(
    State(state): State<SharedState>,
    auth: AuthUser,
    Json(body): Json<StartSessionRequest>,
) -> Result<Json<SessionResponse>, ApiError> {
    let session = state
        .tracking
        .start_session(ActivityInstanceId(body.activity_instance_id), auth.user_id)
        .await
        .map_err(tracking_error)?;

    Ok(Json(session_to_response(session)))
}

/// `GET /tracking/sessions/{session_id}` — retrieve a tracking session.
///
/// Returns the session details including point count and computed distance/duration
/// summaries. Returns 404 if the session does not exist.
async fn get_session(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(session_id): Path<Uuid>,
) -> Result<Json<SessionResponse>, ApiError> {
    let session = state
        .tracking
        .get_session(TrackingSessionId(session_id))
        .await
        .map_err(tracking_error)?;

    Ok(Json(session_to_response(session)))
}

/// `POST /tracking/sessions/{session_id}/points` — ingest a batch of tracking points.
///
/// Accepts an ordered list of GPS/sensor data points and inserts them into
/// the session. Each point is enriched with the session ID and authenticated
/// user ID. Returns the count of successfully inserted points.
///
/// Returns 400 if the session is already completed or the batch fails validation.
async fn ingest_points(
    State(state): State<SharedState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
    Json(body): Json<IngestPointsRequest>,
) -> Result<Json<IngestPointsResponse>, ApiError> {
    let sid = TrackingSessionId(session_id);

    let points: Vec<TrackingPoint> = body
        .points
        .into_iter()
        .map(|dto| TrackingPoint {
            session_id: sid,
            activity_id: ActivityInstanceId(Uuid::nil()),
            user_id: auth.user_id,
            timestamp: dto.timestamp,
            latitude: dto.latitude,
            longitude: dto.longitude,
            altitude: dto.altitude,
            speed: dto.speed,
            heading: dto.heading,
            accuracy: dto.accuracy,
            heart_rate: dto.heart_rate,
            cadence: dto.cadence,
            power: dto.power,
            extra: dto.extra,
        })
        .collect();

    let inserted = state
        .tracking
        .ingest_points(sid, points)
        .await
        .map_err(tracking_error)?;

    Ok(Json(IngestPointsResponse { inserted }))
}

/// `POST /tracking/sessions/{session_id}/complete` — mark a session as completed.
///
/// Finalizes the session, computing summary statistics (distance, duration).
/// Returns the updated session. Returns 400 if the session is already completed.
async fn complete_session(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(session_id): Path<Uuid>,
) -> Result<Json<SessionResponse>, ApiError> {
    let session = state
        .tracking
        .complete_session(TrackingSessionId(session_id))
        .await
        .map_err(tracking_error)?;

    Ok(Json(session_to_response(session)))
}
