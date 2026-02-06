//! Map-specific domain types: routes, points of interest, and geofences.

use chrono::{DateTime, Utc};
use ool_domain::activity::ActivityId;
use ool_domain::user::UserId;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

// ── Identifier newtypes ─────────────────────────────────────────────────

/// Strongly-typed route identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RouteId(pub Uuid);

impl RouteId {
    /// Create a new time-ordered route ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) route ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for RouteId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for RouteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for RouteId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Strongly-typed point-of-interest identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PoiId(pub Uuid);

impl PoiId {
    /// Create a new time-ordered POI ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) POI ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for PoiId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for PoiId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for PoiId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Strongly-typed geofence identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GeofenceId(pub Uuid);

impl GeofenceId {
    /// Create a new time-ordered geofence ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create a nil (zero) geofence ID, useful for tests.
    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    /// Return the inner UUID.
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for GeofenceId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for GeofenceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for GeofenceId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

// ── Geographic primitives ───────────────────────────────────────────────

/// A geographic point in WGS 84 coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    /// Latitude in degrees (−90 to 90).
    pub lat: f64,
    /// Longitude in degrees (−180 to 180).
    pub lon: f64,
}

impl GeoPoint {
    /// Create a new `GeoPoint`.
    pub fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }

    /// Validate that coordinates are within legal WGS 84 ranges.
    ///
    /// Returns `Ok(())` if valid, or an error description if not.
    pub fn validate(&self) -> Result<(), String> {
        if !(-90.0..=90.0).contains(&self.lat) {
            return Err(format!(
                "latitude {} is out of range [-90, 90]",
                self.lat
            ));
        }
        if !(-180.0..=180.0).contains(&self.lon) {
            return Err(format!(
                "longitude {} is out of range [-180, 180]",
                self.lon
            ));
        }
        Ok(())
    }
}

impl fmt::Display for GeoPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.lat, self.lon)
    }
}

// ── Route ───────────────────────────────────────────────────────────────

/// A geographic route consisting of ordered waypoints.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    /// Unique route identifier.
    pub id: RouteId,
    /// Human-readable route name.
    pub name: String,
    /// Optional route description.
    pub description: Option<String>,
    /// Activity this route is associated with, if any.
    pub activity_id: Option<ActivityId>,
    /// Ordered list of waypoints defining the route.
    pub waypoints: Vec<GeoPoint>,
    /// Total route distance in meters, computed from waypoints.
    pub total_distance_meters: f64,
    /// User who created the route.
    pub created_by: UserId,
    /// Timestamp when the route was created.
    pub created_at: DateTime<Utc>,
}

/// Data required to create a new route.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewRoute {
    /// Human-readable route name.
    pub name: String,
    /// Optional route description.
    pub description: Option<String>,
    /// Activity this route is associated with, if any.
    pub activity_id: Option<ActivityId>,
    /// Ordered list of waypoints defining the route (must contain ≥ 2).
    pub waypoints: Vec<GeoPoint>,
}

// ── Point of Interest ───────────────────────────────────────────────────

/// Classification of a point of interest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum PoiType {
    /// A checkpoint along a route.
    Checkpoint,
    /// The starting point.
    Start,
    /// The finish line.
    Finish,
    /// A water/hydration station.
    WaterStation,
    /// A medical aid station.
    Medical,
    /// A custom POI type with a user-provided label.
    Custom(String),
}

/// A point of interest on the map.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointOfInterest {
    /// Unique POI identifier.
    pub id: PoiId,
    /// Human-readable name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Geographic location.
    pub location: GeoPoint,
    /// Classification of this POI.
    pub poi_type: PoiType,
    /// User who created the POI.
    pub created_by: UserId,
    /// Timestamp when the POI was created.
    pub created_at: DateTime<Utc>,
}

// ── Geofence ────────────────────────────────────────────────────────────

/// A circular geofence defined by a center point and radius.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geofence {
    /// Unique geofence identifier.
    pub id: GeofenceId,
    /// Human-readable name.
    pub name: String,
    /// Center of the geofence.
    pub center: GeoPoint,
    /// Radius in meters.
    pub radius_meters: f64,
    /// Activity this geofence is associated with, if any.
    pub activity_id: Option<ActivityId>,
}
