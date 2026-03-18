//! HTTP handler DTOs for the scoring module.
//!
//! These types are used for serialization/deserialization at the API boundary.
//! Actual Axum handlers will be added when the gateway integration is wired up.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Request body for submitting a scoring event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitEventRequest {
    /// Activity instance this event belongs to.
    pub instance_id: Uuid,
    /// The type of scoring event (e.g., "lap_completed", "checkpoint").
    pub event_type: String,
    /// Arbitrary event payload containing parameter values.
    pub data: serde_json::Value,
    /// Optional role of the data source (e.g., "oracle", "participant").
    pub source_role: Option<String>,
}

/// Response returned after a scoring event is processed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreResponse {
    /// The computed score identifier.
    pub id: Uuid,
    /// The computed score value.
    pub value: f64,
    /// When the score was computed.
    pub computed_at: DateTime<Utc>,
}

/// A single entry in the leaderboard response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntryDto {
    /// Position in the leaderboard (1-based).
    pub rank: u32,
    /// The user's identifier.
    pub user_id: Uuid,
    /// The user's display name.
    pub display_name: String,
    /// The user's score.
    pub score: f64,
    /// When this entry was last updated.
    pub updated_at: DateTime<Utc>,
}

/// Response wrapper for a leaderboard request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardResponse {
    /// The activity instance this leaderboard belongs to.
    pub instance_id: Uuid,
    /// Ranked list of participants.
    pub entries: Vec<LeaderboardEntryDto>,
}
