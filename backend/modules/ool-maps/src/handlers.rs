//! HTTP handler DTOs for the maps module.
//!
//! These types are used for serialization/deserialization at the API boundary.
//! Actual Axum handlers will be added when the gateway integration is wired up.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::PoiType;

// ── Route DTOs ──────────────────────────────────────────────────────────

/// Request body for creating a new route.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRouteRequest {
    /// Human-readable route name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Optional associated activity.
    pub activity_id: Option<Uuid>,
    /// Ordered waypoints (must contain ≥ 2).
    pub waypoints: Vec<GeoPointDto>,
}

/// Response returned after a route is created or retrieved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteResponse {
    /// Route identifier.
    pub id: Uuid,
    /// Human-readable name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Associated activity, if any.
    pub activity_id: Option<Uuid>,
    /// Ordered waypoints.
    pub waypoints: Vec<GeoPointDto>,
    /// Total route distance in meters.
    pub total_distance_meters: f64,
    /// User who created the route.
    pub created_by: Uuid,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
}

// ── POI DTOs ────────────────────────────────────────────────────────────

/// Request body for creating a new point of interest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePoiRequest {
    /// Human-readable name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Geographic location.
    pub location: GeoPointDto,
    /// POI classification.
    pub poi_type: PoiType,
}

/// Response returned after a POI is created or retrieved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoiResponse {
    /// POI identifier.
    pub id: Uuid,
    /// Human-readable name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Geographic location.
    pub location: GeoPointDto,
    /// POI classification.
    pub poi_type: PoiType,
    /// User who created the POI.
    pub created_by: Uuid,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
}

/// Request for searching nearby points of interest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearbyPoisRequest {
    /// Center of the search circle.
    pub center: GeoPointDto,
    /// Search radius in meters.
    pub radius_meters: f64,
    /// Maximum number of results.
    pub limit: u32,
}

// ── Geofence DTOs ───────────────────────────────────────────────────────

/// Request to check whether a point is inside a geofence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeofenceCheckRequest {
    /// The point to test.
    pub point: GeoPointDto,
    /// Center of the geofence.
    pub center: GeoPointDto,
    /// Geofence radius in meters.
    pub radius_meters: f64,
}

/// Response for a geofence check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeofenceCheckResponse {
    /// Whether the point is inside the geofence.
    pub inside: bool,
    /// Distance from the point to the geofence center, in meters.
    pub distance_meters: f64,
}

// ── Shared DTOs ─────────────────────────────────────────────────────────

/// A geographic point DTO for the API boundary.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct GeoPointDto {
    /// Latitude in degrees.
    pub lat: f64,
    /// Longitude in degrees.
    pub lon: f64,
}
