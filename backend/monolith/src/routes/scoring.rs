//! Scoring and leaderboard route handlers.
//!
//! Provides a leaderboard retrieval endpoint and a placeholder for event
//! scoring (which requires a `ScoringConfig` from the activity definition).

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use ool_domain::activity::ActivityInstanceId;
use ool_scoring::error::ScoringError;
use ool_scoring::handlers::{LeaderboardEntryDto, LeaderboardResponse, SubmitEventRequest};

use crate::extractors::AuthUser;
use crate::state::SharedState;

/// Convenience alias for handler error responses.
type ApiError = (StatusCode, Json<Value>);

/// Map a [`ScoringError`] to the appropriate HTTP status code and JSON body.
fn scoring_error(e: ScoringError) -> ApiError {
    let (status, msg) = match &e {
        ScoringError::NoParameters => (StatusCode::BAD_REQUEST, e.to_string()),
        ScoringError::ParameterEvaluation { .. } => (StatusCode::BAD_REQUEST, e.to_string()),
        ScoringError::ComputationFailed(_) => (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Query parameters for the leaderboard endpoint.
#[derive(Debug, Deserialize)]
pub struct LeaderboardQuery {
    /// Maximum number of entries to return (default 100).
    pub limit: Option<u32>,
}

/// Build the `/scoring` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/events", post(score_event))
        .route("/leaderboard/{instance_id}", get(get_leaderboard))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /scoring/events` — score an event (placeholder).
///
/// Accepts the event body but returns HTTP 501 because scoring requires a
/// `ScoringConfig` from the activity definition, which is not yet wired up.
async fn score_event(
    _auth: AuthUser,
    State(_state): State<SharedState>,
    Json(_body): Json<SubmitEventRequest>,
) -> Result<Json<Value>, ApiError> {
    Err((
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({
            "error": "event scoring is not yet implemented — requires ScoringConfig from activity"
        })),
    ))
}

/// `GET /scoring/leaderboard/{instance_id}` — retrieve the leaderboard for an activity instance.
///
/// Returns up to `limit` entries (default 100) ranked by score descending.
async fn get_leaderboard(
    State(state): State<SharedState>,
    Path(instance_id): Path<Uuid>,
    Query(q): Query<LeaderboardQuery>,
) -> Result<Json<LeaderboardResponse>, ApiError> {
    let limit = q.limit.unwrap_or(100);

    let entries = state
        .scoring
        .get_leaderboard(ActivityInstanceId(instance_id), limit)
        .await
        .map_err(scoring_error)?;

    let dto_entries: Vec<LeaderboardEntryDto> = entries
        .into_iter()
        .map(|e| LeaderboardEntryDto {
            rank: e.rank,
            user_id: e.user_id.0,
            display_name: e.display_name,
            score: e.score,
            updated_at: e.updated_at,
        })
        .collect();

    Ok(Json(LeaderboardResponse {
        instance_id,
        entries: dto_entries,
    }))
}
