//! Activity definition and lifecycle types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::user::UserId;

/// Strongly-typed activity definition identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActivityId(pub Uuid);

impl ActivityId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for ActivityId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ActivityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ActivityId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Strongly-typed activity instance identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActivityInstanceId(pub Uuid);

impl ActivityInstanceId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for ActivityInstanceId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ActivityInstanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ActivityInstanceId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Strongly-typed sport identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SportId(pub Uuid);

impl SportId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for SportId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for SportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for SportId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Whether an activity is for individuals or groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityType {
    Individual,
    Group,
}

/// Participation openness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Openness {
    Open,
    Closed,
    Limited,
}

/// Geographic scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Locality {
    Local,
    Global,
}

/// Time constraint type for an activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TimeConstraint {
    /// Fixed start and end time.
    Bounded {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    /// No time limit.
    Unbounded,
    /// Repeating schedule (cron-like).
    Recurring { cron: String },
}

/// A role that participants can have within an activity protocol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoleDefinition {
    pub name: String,
    pub is_oracle: bool,
    pub min_count: Option<u32>,
    pub max_count: Option<u32>,
}

/// Configuration for a data source feeding into the activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataSourceConfig {
    pub source_type: DataSourceType,
    pub required_role: Option<String>,
    pub schema: Option<serde_json::Value>,
}

/// Types of data sources an activity can ingest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataSourceType {
    SmartphoneGps,
    FileUpload,
    Sensor,
    Oracle,
    ExternalApi,
}

/// Scoring configuration for an activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoringConfig {
    pub parameters: Vec<ScoringParameter>,
    pub formula: Option<serde_json::Value>,
    pub dsl_code: Option<String>,
    pub rank_order: RankOrder,
}

/// A single parameter used in scoring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoringParameter {
    pub name: String,
    pub param_type: ScoringParameterType,
    pub weight: f64,
}

/// Type of scoring parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoringParameterType {
    Time,
    Distance,
    Iterations,
    Custom,
}

/// Ranking order for scoring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RankOrder {
    Asc,
    Desc,
}

/// Activity definition lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityDefinitionState {
    Draft,
    Published,
    Deprecated,
}

/// Activity instance lifecycle state (state machine).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityState {
    Draft,
    Published,
    Active,
    Paused,
    Completed,
    Archived,
    Cancelled,
}

impl ActivityState {
    /// Check whether a transition from this state to `target` is valid.
    pub fn can_transition_to(self, target: ActivityState) -> bool {
        matches!(
            (self, target),
            (Self::Draft, Self::Published)
                | (Self::Published, Self::Active)
                | (Self::Active, Self::Paused)
                | (Self::Active, Self::Completed)
                | (Self::Paused, Self::Active)
                | (Self::Completed, Self::Archived)
                // Cancel is allowed from any non-archived state
                | (Self::Draft, Self::Cancelled)
                | (Self::Published, Self::Cancelled)
                | (Self::Active, Self::Cancelled)
                | (Self::Paused, Self::Cancelled)
                | (Self::Completed, Self::Cancelled)
        )
    }

    /// Attempt to transition; returns the new state or an error.
    pub fn transition(
        self,
        target: ActivityState,
    ) -> Result<ActivityState, crate::error::DomainError> {
        if self.can_transition_to(target) {
            Ok(target)
        } else {
            Err(crate::error::DomainError::InvalidStateTransition {
                from: format!("{self:?}"),
                to: format!("{target:?}"),
            })
        }
    }
}

/// The full activity definition (template / smart contract blueprint).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityDefinition {
    pub id: ActivityId,
    pub version: u32,
    pub author_id: UserId,
    pub sport_id: SportId,
    pub route_id: Option<Uuid>,
    pub name: String,
    pub description: String,
    pub activity_type: ActivityType,
    pub openness: Openness,
    pub membership_rules: Option<serde_json::Value>,
    pub locality: Locality,
    pub time_constraint: TimeConstraint,
    pub roles: Vec<RoleDefinition>,
    pub data_sources: Vec<DataSourceConfig>,
    pub scoring: ScoringConfig,
    pub additional_settings: serde_json::Value,
    pub state: ActivityDefinitionState,
    pub parent_id: Option<ActivityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Data required to create a new activity definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewActivityDefinition {
    pub sport_id: SportId,
    pub route_id: Option<Uuid>,
    pub name: String,
    pub description: String,
    pub activity_type: ActivityType,
    pub openness: Openness,
    pub locality: Locality,
    pub time_constraint: TimeConstraint,
    pub roles: Vec<RoleDefinition>,
    pub data_sources: Vec<DataSourceConfig>,
    pub scoring: ScoringConfig,
    pub additional_settings: serde_json::Value,
    pub parent_id: Option<ActivityId>,
}

/// A live execution of an activity definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityInstance {
    pub id: ActivityInstanceId,
    pub definition_id: ActivityId,
    pub state: ActivityState,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The final result of a completed activity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityResult {
    pub instance_id: ActivityInstanceId,
    pub rankings: Vec<ParticipantRanking>,
    pub finalized_at: DateTime<Utc>,
}

/// A participant's final ranking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticipantRanking {
    pub user_id: UserId,
    pub rank: u32,
    pub score: f64,
    pub elapsed_seconds: Option<f64>,
}
