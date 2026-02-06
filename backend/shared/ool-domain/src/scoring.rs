//! Scoring and leaderboard domain types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::activity::ActivityInstanceId;
use crate::user::UserId;

/// A participant's current score within an activity instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Score {
    pub id: Uuid,
    pub activity_instance_id: ActivityInstanceId,
    pub user_id: UserId,
    pub value: f64,
    pub breakdown: Option<serde_json::Value>,
    pub computed_at: DateTime<Utc>,
}

/// A leaderboard entry (position + score snapshot).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub user_id: UserId,
    pub display_name: String,
    pub score: f64,
    pub updated_at: DateTime<Utc>,
}

/// A scoring event that can be fed into the scoring engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringEvent {
    pub event_type: String,
    pub user_id: UserId,
    pub timestamp: DateTime<Utc>,
    pub data: serde_json::Value,
    pub source_role: Option<String>,
}
