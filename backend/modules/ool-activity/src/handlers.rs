//! Request and response DTOs for activity HTTP endpoints.
//!
//! These structs define the API contract. Handler functions that wire
//! them to `ActivityService` will be added when the monolith router is assembled.

use ool_domain::activity::{
    ActivityDefinitionState, ActivityId, ActivityInstanceId, ActivityState, ActivityType, Locality,
    Openness, RankOrder, RoleDefinition, ScoringConfig, SportId, TimeConstraint,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Definition endpoints ─────────────────────────────────────────────

/// Request body for `POST /activities/definitions`.
#[derive(Debug, Deserialize)]
pub struct CreateDefinitionRequest {
    /// Sport this activity belongs to.
    pub sport_id: SportId,
    /// Optional saved course route to attach to this activity.
    #[serde(default)]
    pub route_id: Option<Uuid>,
    /// Human-readable name.
    pub name: String,
    /// Free-text description.
    #[serde(default)]
    pub description: String,
    /// Individual or Group.
    pub activity_type: ActivityType,
    /// Participation openness policy.
    pub openness: Openness,
    /// Geographic scope.
    pub locality: Locality,
    /// Time constraints for the activity.
    #[serde(default = "default_time_constraint")]
    pub time_constraint: TimeConstraint,
    /// Roles available to participants.
    #[serde(default)]
    pub roles: Vec<RoleDefinition>,
    /// Scoring configuration.
    #[serde(default = "default_scoring_config")]
    pub scoring: ScoringConfig,
    /// Additional free-form settings.
    #[serde(default = "default_additional_settings")]
    pub additional_settings: serde_json::Value,
    /// Optional parent definition for versioning lineage.
    #[serde(default)]
    pub parent_id: Option<ActivityId>,
}

fn default_time_constraint() -> TimeConstraint {
    TimeConstraint::Unbounded
}

fn default_scoring_config() -> ScoringConfig {
    ScoringConfig {
        parameters: Vec::new(),
        formula: None,
        dsl_code: None,
        rank_order: RankOrder::Asc,
    }
}

fn default_additional_settings() -> serde_json::Value {
    serde_json::json!({})
}

/// Response body for a single activity definition.
#[derive(Debug, Serialize)]
pub struct ActivityDefinitionResponse {
    /// Definition ID.
    pub id: ActivityId,
    /// Version number.
    pub version: u32,
    /// Author user ID.
    pub author_id: String,
    /// Sport ID.
    pub sport_id: SportId,
    /// Optional saved course route attached to the activity.
    pub route_id: Option<Uuid>,
    /// Human-readable name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Activity type.
    pub activity_type: ActivityType,
    /// Openness policy.
    pub openness: Openness,
    /// Geographic scope.
    pub locality: Locality,
    /// Current lifecycle state.
    pub state: ActivityDefinitionState,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
    /// ISO 8601 last-update timestamp.
    pub updated_at: String,
}

/// Query parameters for `GET /activities/definitions`.
#[derive(Debug, Deserialize)]
pub struct ListDefinitionsQuery {
    /// Filter by sport.
    pub sport_id: Option<SportId>,
    /// Filter by activity type.
    pub activity_type: Option<ActivityType>,
    /// Filter by lifecycle state.
    pub state: Option<ActivityDefinitionState>,
    /// Pagination limit.
    pub limit: Option<i64>,
    /// Pagination offset.
    pub offset: Option<i64>,
}

// ── Instance endpoints ───────────────────────────────────────────────

/// Request body for `POST /activities/instances`.
#[derive(Debug, Deserialize)]
pub struct CreateInstanceRequest {
    /// The definition to instantiate.
    pub definition_id: ActivityId,
}

/// Request body for `POST /activities/instances/:id/transition`.
#[derive(Debug, Deserialize)]
pub struct TransitionInstanceRequest {
    /// The current state the caller believes the instance is in.
    pub current_state: ActivityState,
    /// The desired target state.
    pub target_state: ActivityState,
}

/// Response body for a single activity instance.
#[derive(Debug, Serialize)]
pub struct ActivityInstanceResponse {
    /// Instance ID.
    pub id: ActivityInstanceId,
    /// Parent definition ID.
    pub definition_id: ActivityId,
    /// Current lifecycle state.
    pub state: ActivityState,
    /// ISO 8601 start timestamp, if started.
    pub started_at: Option<String>,
    /// ISO 8601 completion timestamp, if completed.
    pub completed_at: Option<String>,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
    /// ISO 8601 last-update timestamp.
    pub updated_at: String,
}
