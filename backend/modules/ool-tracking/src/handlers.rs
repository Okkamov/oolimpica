//! Data Transfer Objects for tracking HTTP handlers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Request body for starting a new tracking session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartSessionRequest {
    /// The activity instance to track for.
    pub activity_instance_id: Uuid,
}

/// Response returned after a session is created.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResponse {
    /// The tracking session identifier.
    pub id: Uuid,
    /// The linked activity instance.
    pub activity_instance_id: Uuid,
    /// The owning user.
    pub user_id: Uuid,
    /// When the session was started.
    pub started_at: DateTime<Utc>,
    /// When the session was completed, if applicable.
    pub completed_at: Option<DateTime<Utc>>,
    /// Number of points recorded so far.
    pub point_count: u64,
    /// Total distance in meters, if computed.
    pub total_distance_meters: Option<f64>,
    /// Total duration in seconds, if computed.
    pub total_duration_seconds: Option<f64>,
}

/// A single tracking point in the ingestion request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingPointDto {
    /// Timestamp of the measurement.
    pub timestamp: DateTime<Utc>,
    /// WGS-84 latitude in degrees.
    pub latitude: f64,
    /// WGS-84 longitude in degrees.
    pub longitude: f64,
    /// Altitude in meters above sea level.
    pub altitude: Option<f64>,
    /// Ground speed in m/s.
    pub speed: Option<f32>,
    /// Heading in degrees `[0, 360]`.
    pub heading: Option<f32>,
    /// Horizontal accuracy in meters.
    pub accuracy: Option<f32>,
    /// Heart rate in bpm.
    pub heart_rate: Option<u16>,
    /// Cadence in rpm.
    pub cadence: Option<u16>,
    /// Power in watts.
    pub power: Option<u16>,
    /// Arbitrary extra payload.
    pub extra: Option<serde_json::Value>,
}

/// Request body for ingesting a batch of tracking points.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestPointsRequest {
    /// Ordered list of tracking points to ingest.
    pub points: Vec<TrackingPointDto>,
}

/// Response returned after points are ingested.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestPointsResponse {
    /// Number of points successfully inserted.
    pub inserted: u64,
}
