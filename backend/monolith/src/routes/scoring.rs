//! Scoring and leaderboard route handlers.
//!
//! Provides a leaderboard retrieval endpoint and a placeholder for event
//! scoring (which requires a `ScoringConfig` from the activity definition).

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use ool_domain::activity::ActivityInstanceId;
use ool_domain::scoring::ScoringEvent;
use ool_scoring::error::ScoringError;
use ool_scoring::handlers::{
    LeaderboardEntryDto, LeaderboardResponse, ScoreResponse, SubmitEventRequest,
};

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

async fn score_event(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<SubmitEventRequest>,
) -> Result<(StatusCode, Json<ScoreResponse>), ApiError> {
    let instance = state
        .activity
        .get_instance(ActivityInstanceId(body.instance_id))
        .await
        .map_err(activity_lookup_error)?;
    let definition = state
        .activity
        .get_definition(instance.definition_id)
        .await
        .map_err(activity_lookup_error)?;

    let event = ScoringEvent {
        event_type: body.event_type,
        user_id: auth.user_id,
        timestamp: Utc::now(),
        data: body.data,
        source_role: body.source_role,
    };

    let score = state
        .scoring
        .process_event(instance.id, &definition.scoring, &event)
        .await
        .map_err(scoring_error)?;

    Ok((
        StatusCode::CREATED,
        Json(ScoreResponse {
            id: score.id,
            value: score.value,
            computed_at: score.computed_at,
        }),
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
    let instance = state
        .activity
        .get_instance(ActivityInstanceId(instance_id))
        .await
        .map_err(activity_lookup_error)?;
    let definition = state
        .activity
        .get_definition(instance.definition_id)
        .await
        .map_err(activity_lookup_error)?;

    let entries = state
        .scoring
        .get_leaderboard(
            ActivityInstanceId(instance_id),
            definition.scoring.rank_order,
            limit,
        )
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

fn activity_lookup_error(e: ool_activity::error::ActivityError) -> ApiError {
    match e {
        ool_activity::error::ActivityError::DefinitionNotFound(_)
        | ool_activity::error::ActivityError::InstanceNotFound(_) => {
            (StatusCode::NOT_FOUND, Json(json!({"error": e.to_string()})))
        }
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}
