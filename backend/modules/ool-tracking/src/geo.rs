//! Geospatial utility functions for tracking data.

use ool_domain::TrackingPoint;

/// Earth's mean radius in meters.
const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

/// Compute the haversine distance between two geographic coordinates.
///
/// Returns the great-circle distance in meters between the two points
/// `(lat1, lon1)` and `(lat2, lon2)`, where latitudes and longitudes
/// are given in **degrees**.
///
/// Formula:
/// ```text
/// a = sin²(Δlat/2) + cos(lat1) · cos(lat2) · sin²(Δlon/2)
/// c = 2 · atan2(√a, √(1−a))
/// d = R · c
/// ```
pub fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();

    let a =
        (dlat / 2.0).sin().powi(2) + lat1_rad.cos() * lat2_rad.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_METERS * c
}

/// Compute the total distance traversed by a sequence of tracking points.
///
/// Returns the sum of haversine distances between consecutive points,
/// in meters. Returns `0.0` for slices with fewer than 2 points.
pub fn total_distance(points: &[TrackingPoint]) -> f64 {
    if points.len() < 2 {
        return 0.0;
    }

    points
        .windows(2)
        .map(|w| haversine_distance(w[0].latitude, w[0].longitude, w[1].latitude, w[1].longitude))
        .sum()
}

/// Compute the total duration of a sequence of tracking points.
///
/// Returns the time difference in seconds between the first and last
/// point's timestamp. Returns `None` for slices with fewer than 2 points.
pub fn total_duration(points: &[TrackingPoint]) -> Option<f64> {
    if points.len() < 2 {
        return None;
    }

    let first = points.first()?;
    let last = points.last()?;
    let duration = (last.timestamp - first.timestamp).num_milliseconds() as f64 / 1000.0;

    Some(duration)
}
