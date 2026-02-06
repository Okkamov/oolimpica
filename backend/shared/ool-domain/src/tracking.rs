//! Tracking and GPS telemetry domain types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::activity::ActivityInstanceId;
use crate::user::UserId;

/// Strongly-typed tracking session identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TrackingSessionId(pub Uuid);

impl TrackingSessionId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for TrackingSessionId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TrackingSessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for TrackingSessionId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// A single GPS/telemetry tracking point.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingPoint {
    pub session_id: TrackingSessionId,
    pub activity_id: ActivityInstanceId,
    pub user_id: UserId,
    pub timestamp: DateTime<Utc>,
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
    pub speed: Option<f32>,
    pub heading: Option<f32>,
    pub accuracy: Option<f32>,
    pub heart_rate: Option<u16>,
    pub cadence: Option<u16>,
    pub power: Option<u16>,
    pub extra: Option<serde_json::Value>,
}

/// A tracking session groups multiple tracking points.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingSession {
    pub id: TrackingSessionId,
    pub activity_instance_id: ActivityInstanceId,
    pub user_id: UserId,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub point_count: u64,
    pub total_distance_meters: Option<f64>,
    pub total_duration_seconds: Option<f64>,
}

/// Supported file formats for track upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrackFileFormat {
    Gpx,
    Fit,
    Tcx,
}
