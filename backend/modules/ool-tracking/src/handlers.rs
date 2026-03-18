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

/// One generated checkpoint on a route for section comparison.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteCheckpointResponse {
    /// Stable checkpoint identifier within the route context.
    pub id: String,
    /// Human-readable checkpoint label.
    pub name: String,
    /// Latitude in degrees.
    pub latitude: f64,
    /// Longitude in degrees.
    pub longitude: f64,
    /// Radius used to detect checkpoint hits.
    pub radius_meters: f64,
    /// Approximate waypoint index on the route polyline.
    pub waypoint_index: usize,
    /// Distance from route start in meters.
    pub distance_meters: f64,
}

/// A route waypoint returned as part of section-comparison context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteWaypointResponse {
    /// Latitude in degrees.
    pub lat: f64,
    /// Longitude in degrees.
    pub lon: f64,
}

/// Route context for section comparison within an activity instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionComparisonContextResponse {
    /// Attached route identifier.
    pub route_id: Uuid,
    /// Route name.
    pub route_name: String,
    /// Ordered route waypoints.
    pub waypoints: Vec<RouteWaypointResponse>,
    /// Generated checkpoints available for section selection.
    pub checkpoints: Vec<RouteCheckpointResponse>,
}

/// One ranked comparison entry for a selected route section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionComparisonEntryResponse {
    /// Tracking session identifier.
    pub session_id: Uuid,
    /// Participant identifier.
    pub user_id: Uuid,
    /// Best-effort display name.
    pub display_name: String,
    /// Rank within the selected section.
    pub rank: u32,
    /// Elapsed seconds for the selected section.
    pub elapsed_seconds: f64,
}

/// Response for a selected route-section comparison.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionComparisonResponse {
    /// Start checkpoint.
    pub start_checkpoint: RouteCheckpointResponse,
    /// End checkpoint.
    pub end_checkpoint: RouteCheckpointResponse,
    /// Ranked comparison entries.
    pub entries: Vec<SectionComparisonEntryResponse>,
}
