//! Geospatial utility functions.
//!
//! This module provides pure functions for geographic calculations:
//! Haversine distance, route distance aggregation, geofence checks,
//! and closest-point-on-route projection.

use crate::types::{Geofence, GeoPoint};

/// Mean Earth radius in meters (WGS 84 volumetric mean).
const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

/// Compute the great-circle distance between two geographic points using
/// the [Haversine formula](https://en.wikipedia.org/wiki/Haversine_formula).
///
/// # Returns
///
/// Distance in meters.
///
/// # Examples
///
/// ```
/// use ool_maps::types::GeoPoint;
/// use ool_maps::geo::haversine_distance;
///
/// let a = GeoPoint::new(0.0, 0.0);
/// let b = GeoPoint::new(0.0, 1.0);
/// let d = haversine_distance(&a, &b);
/// assert!((d - 111_195.0).abs() < 100.0); // ~111 km at equator
/// ```
pub fn haversine_distance(p1: &GeoPoint, p2: &GeoPoint) -> f64 {
    let lat1 = p1.lat.to_radians();
    let lat2 = p2.lat.to_radians();
    let dlat = (p2.lat - p1.lat).to_radians();
    let dlon = (p2.lon - p1.lon).to_radians();

    let a = (dlat / 2.0).sin().powi(2)
        + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);

    let c = 2.0 * a.sqrt().asin();

    EARTH_RADIUS_METERS * c
}

/// Compute the total distance of a route defined by ordered waypoints.
///
/// Sums the Haversine distance of each consecutive pair.
/// Returns `0.0` if fewer than 2 waypoints are provided.
pub fn route_total_distance(waypoints: &[GeoPoint]) -> f64 {
    waypoints
        .windows(2)
        .map(|pair| haversine_distance(&pair[0], &pair[1]))
        .sum()
}

/// Check whether a point lies within a circular geofence.
///
/// Returns `true` if the Haversine distance from `point` to the geofence
/// center is less than or equal to the geofence radius.
pub fn point_in_geofence(point: &GeoPoint, geofence: &Geofence) -> bool {
    haversine_distance(point, &geofence.center) <= geofence.radius_meters
}

/// Find the closest point on a route (polyline) to a given point.
///
/// For each segment of the route, the function projects the query point
/// onto the segment using an equirectangular approximation, then computes
/// the exact Haversine distance to the projected point.
///
/// # Returns
///
/// A tuple of `(closest_point, distance_in_meters)`.
///
/// # Panics
///
/// Panics if `waypoints` is empty.
pub fn closest_point_on_route(point: &GeoPoint, waypoints: &[GeoPoint]) -> (GeoPoint, f64) {
    assert!(!waypoints.is_empty(), "waypoints must not be empty");

    // Start with the first waypoint as the initial best.
    let mut best_point = waypoints[0];
    let mut best_dist = haversine_distance(point, &waypoints[0]);

    // Check each segment for a closer projection.
    for segment in waypoints.windows(2) {
        let (proj, dist) = closest_point_on_segment(point, &segment[0], &segment[1]);
        if dist < best_dist {
            best_dist = dist;
            best_point = proj;
        }
    }

    (best_point, best_dist)
}

/// Project a point onto a single line segment and return the projected
/// point and its Haversine distance from the query point.
///
/// Uses an equirectangular approximation to compute the projection
/// parameter `t`, then interpolates in geographic coordinates and
/// measures the true Haversine distance.
fn closest_point_on_segment(point: &GeoPoint, a: &GeoPoint, b: &GeoPoint) -> (GeoPoint, f64) {
    // Equirectangular projection: scale longitude by cos(avg latitude).
    let avg_lat = ((a.lat + b.lat) / 2.0).to_radians();
    let cos_lat = avg_lat.cos();

    // Convert to approximate local Cartesian coordinates relative to `a`.
    let ab_x = (b.lon - a.lon) * cos_lat;
    let ab_y = b.lat - a.lat;
    let ap_x = (point.lon - a.lon) * cos_lat;
    let ap_y = point.lat - a.lat;

    let dot_ab = ab_x * ab_x + ab_y * ab_y;

    // If the segment is degenerate (zero length), return endpoint `a`.
    let t = if dot_ab < 1e-15 {
        0.0
    } else {
        ((ap_x * ab_x + ap_y * ab_y) / dot_ab).clamp(0.0, 1.0)
    };

    // Interpolate back to geographic coordinates.
    let closest = GeoPoint {
        lat: a.lat + t * (b.lat - a.lat),
        lon: a.lon + t * (b.lon - a.lon),
    };

    let dist = haversine_distance(point, &closest);
    (closest, dist)
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn same_point_distance_is_zero() {
        let p = GeoPoint::new(48.8566, 2.3522);
        assert!((haversine_distance(&p, &p)).abs() < 1e-6);
    }

    #[test]
    fn degenerate_segment_returns_endpoint() {
        let p = GeoPoint::new(1.0, 1.0);
        let a = GeoPoint::new(0.0, 0.0);
        let (closest, _dist) = closest_point_on_segment(&p, &a, &a);
        assert!((closest.lat - a.lat).abs() < 1e-10);
        assert!((closest.lon - a.lon).abs() < 1e-10);
    }
}
