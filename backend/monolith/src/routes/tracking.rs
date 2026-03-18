//! GPS tracking route handlers: session lifecycle and point ingestion.
//!
//! Provides endpoints to start tracking sessions, ingest batches of GPS/sensor
//! points, mark sessions as complete, and retrieve session details. All endpoints
//! require an authenticated user via [`AuthUser`].

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use ool_domain::activity::ActivityInstanceId;
use ool_domain::tracking::{TrackingPoint, TrackingSessionId};
use ool_maps::types::{GeoPoint, RouteId};
use ool_tracking::error::TrackingError;
use ool_tracking::handlers::{
    IngestPointsRequest, IngestPointsResponse, RouteCheckpointResponse, RouteWaypointResponse,
    SectionComparisonContextResponse, SectionComparisonEntryResponse, SectionComparisonResponse,
    SessionResponse, StartSessionRequest,
};
use ool_tracking::service::{SectionBoundary, compute_section_elapsed};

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
    (StatusCode::NOT_FOUND, Json(json!({"error": msg})))
}

fn bad_request(msg: &str) -> ApiError {
    (StatusCode::BAD_REQUEST, Json(json!({"error": msg})))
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

fn activity_lookup_error(e: ool_activity::error::ActivityError) -> ApiError {
    match e {
        ool_activity::error::ActivityError::DefinitionNotFound(_)
        | ool_activity::error::ActivityError::InstanceNotFound(_) => {
            (StatusCode::NOT_FOUND, Json(json!({"error": e.to_string()})))
        }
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
        .route(
            "/instances/{activity_instance_id}/section-context",
            get(get_section_context),
        )
        .route(
            "/instances/{activity_instance_id}/section-comparison",
            get(compare_section),
        )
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
    let session = state
        .tracking
        .get_session(sid)
        .await
        .map_err(tracking_error)?;

    let points: Vec<TrackingPoint> = body
        .points
        .into_iter()
        .map(|dto| TrackingPoint {
            session_id: sid,
            activity_id: session.activity_instance_id,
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

#[derive(Debug, Deserialize)]
struct SectionComparisonQuery {
    start_checkpoint_id: String,
    end_checkpoint_id: String,
}

async fn get_section_context(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(activity_instance_id): Path<Uuid>,
) -> Result<Json<SectionComparisonContextResponse>, ApiError> {
    let (_, route, checkpoints) =
        load_section_context(&state, ActivityInstanceId(activity_instance_id)).await?;

    Ok(Json(SectionComparisonContextResponse {
        route_id: route.id.into_inner(),
        route_name: route.name,
        waypoints: route
            .waypoints
            .iter()
            .map(|point| RouteWaypointResponse {
                lat: point.lat,
                lon: point.lon,
            })
            .collect(),
        checkpoints: checkpoints.iter().map(checkpoint_to_response).collect(),
    }))
}

async fn compare_section(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(activity_instance_id): Path<Uuid>,
    Query(query): Query<SectionComparisonQuery>,
) -> Result<Json<SectionComparisonResponse>, ApiError> {
    let (instance, _route, checkpoints) =
        load_section_context(&state, ActivityInstanceId(activity_instance_id)).await?;

    let start = checkpoints
        .iter()
        .find(|checkpoint| checkpoint.id == query.start_checkpoint_id)
        .cloned()
        .ok_or_else(|| bad_request("unknown start checkpoint"))?;
    let end = checkpoints
        .iter()
        .find(|checkpoint| checkpoint.id == query.end_checkpoint_id)
        .cloned()
        .ok_or_else(|| bad_request("unknown end checkpoint"))?;

    if end.waypoint_index <= start.waypoint_index {
        return Err(bad_request(
            "end checkpoint must come after start checkpoint",
        ));
    }

    let sessions = state
        .tracking
        .list_completed_sessions(instance.id)
        .await
        .map_err(tracking_error)?;

    let mut entries = Vec::new();

    for session in sessions {
        let points = state
            .tracking
            .get_points(session.id)
            .await
            .map_err(tracking_error)?;

        let Some(elapsed_seconds) = compute_section_elapsed(&points, &start, &end) else {
            continue;
        };

        let display_name = match state.auth.get_user(session.user_id).await {
            Ok(user) => user.display_name,
            Err(_) => session.user_id.to_string(),
        };

        entries.push((session.id, session.user_id, display_name, elapsed_seconds));
    }

    entries.sort_by(|a, b| a.3.total_cmp(&b.3));

    let ranked_entries = entries
        .into_iter()
        .enumerate()
        .map(|(index, entry)| SectionComparisonEntryResponse {
            rank: index as u32 + 1,
            session_id: entry.0.0,
            user_id: entry.1.0,
            display_name: entry.2,
            elapsed_seconds: entry.3,
        })
        .collect();

    Ok(Json(SectionComparisonResponse {
        start_checkpoint: checkpoint_to_response(&start),
        end_checkpoint: checkpoint_to_response(&end),
        entries: ranked_entries,
    }))
}

async fn load_section_context(
    state: &SharedState,
    activity_instance_id: ActivityInstanceId,
) -> Result<
    (
        ool_domain::activity::ActivityInstance,
        ool_maps::types::Route,
        Vec<SectionBoundary>,
    ),
    ApiError,
> {
    let instance = state
        .activity
        .get_instance(activity_instance_id)
        .await
        .map_err(activity_lookup_error)?;
    let definition = state
        .activity
        .get_definition(instance.definition_id)
        .await
        .map_err(activity_lookup_error)?;
    let route_id = definition
        .route_id
        .ok_or_else(|| bad_request("activity instance has no attached route"))?;
    let route = state.maps.get_route(RouteId(route_id)).await.map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
    })?;
    let checkpoints = generate_route_checkpoints(&route.waypoints);

    if checkpoints.len() < 2 {
        return Err(bad_request(
            "route must have at least two generated checkpoints",
        ));
    }

    Ok((instance, route, checkpoints))
}

fn checkpoint_to_response(checkpoint: &SectionBoundary) -> RouteCheckpointResponse {
    RouteCheckpointResponse {
        id: checkpoint.id.clone(),
        name: checkpoint.name.clone(),
        latitude: checkpoint.latitude,
        longitude: checkpoint.longitude,
        radius_meters: checkpoint.radius_meters,
        waypoint_index: checkpoint.waypoint_index,
        distance_meters: checkpoint.distance_meters,
    }
}

fn generate_route_checkpoints(waypoints: &[GeoPoint]) -> Vec<SectionBoundary> {
    if waypoints.is_empty() {
        return Vec::new();
    }

    let mut cumulative = Vec::with_capacity(waypoints.len());
    let mut total_distance = 0.0;
    cumulative.push(0.0);
    for pair in waypoints.windows(2) {
        total_distance += ool_maps::geo::haversine_distance(&pair[0], &pair[1]);
        cumulative.push(total_distance);
    }

    let candidates = [
        ("start", "Start", 0.0),
        ("cp_25", "25%", 0.25),
        ("cp_50", "50%", 0.5),
        ("cp_75", "75%", 0.75),
        ("finish", "Finish", 1.0),
    ];

    let mut checkpoints = Vec::new();
    let mut used_indices = std::collections::HashSet::new();

    for (id, name, fraction) in candidates {
        let target_distance = total_distance * fraction;
        let mut best_index = 0usize;
        let mut best_delta = f64::MAX;

        for (index, distance) in cumulative.iter().enumerate() {
            let delta = (distance - target_distance).abs();
            if delta < best_delta {
                best_delta = delta;
                best_index = index;
            }
        }

        if used_indices.insert(best_index) {
            let point = waypoints[best_index];
            checkpoints.push(SectionBoundary {
                id: id.to_string(),
                name: name.to_string(),
                latitude: point.lat,
                longitude: point.lon,
                radius_meters: 30.0,
                waypoint_index: best_index,
                distance_meters: cumulative[best_index],
            });
        }
    }

    checkpoints.sort_by_key(|checkpoint| checkpoint.waypoint_index);
    checkpoints
}
