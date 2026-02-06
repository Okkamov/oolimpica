//! Maps module error types.

use ool_db::DbError;

/// Errors that can occur during maps operations.
#[derive(Debug, thiserror::Error)]
pub enum MapsError {
    /// The requested route was not found.
    #[error("route not found: {0}")]
    RouteNotFound(String),

    /// The requested point of interest was not found.
    #[error("point of interest not found: {0}")]
    PoiNotFound(String),

    /// The provided geometry is invalid (e.g., out-of-range coordinates).
    #[error("invalid geometry: {0}")]
    InvalidGeometry(String),

    /// A point lies outside the expected geofence boundary.
    #[error("geofence violation: point is outside the geofence '{name}'")]
    GeofenceViolation {
        /// Name of the violated geofence.
        name: String,
    },

    /// An underlying database error.
    #[error(transparent)]
    Database(#[from] DbError),
}
