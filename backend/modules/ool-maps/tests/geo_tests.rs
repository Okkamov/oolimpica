//! Tests for geospatial calculation functions.

use ool_maps::geo::{
    closest_point_on_route, haversine_distance, point_in_geofence, route_total_distance,
};
use ool_maps::types::{Geofence, GeofenceId, GeoPoint};

// ── Haversine distance ──────────────────────────────────────────────────

#[test]
fn haversine_same_point_returns_zero() {
    let p = GeoPoint::new(48.8566, 2.3522); // Paris
    let d = haversine_distance(&p, &p);
    assert!(d.abs() < 1e-6, "expected 0, got {d}");
}

#[test]
fn haversine_one_degree_longitude_at_equator() {
    // 1° of longitude at the equator ≈ 111,195 m.
    let a = GeoPoint::new(0.0, 0.0);
    let b = GeoPoint::new(0.0, 1.0);
    let d = haversine_distance(&a, &b);
    assert!(
        (d - 111_195.0).abs() < 100.0,
        "expected ~111,195 m, got {d}"
    );
}

#[test]
fn haversine_one_degree_latitude() {
    // 1° of latitude ≈ 111,195 m (independent of longitude).
    let a = GeoPoint::new(0.0, 0.0);
    let b = GeoPoint::new(1.0, 0.0);
    let d = haversine_distance(&a, &b);
    assert!(
        (d - 111_195.0).abs() < 100.0,
        "expected ~111,195 m, got {d}"
    );
}

#[test]
fn haversine_antipodal_points() {
    // North Pole to South Pole ≈ π × R ≈ 20,015,087 m.
    let north = GeoPoint::new(90.0, 0.0);
    let south = GeoPoint::new(-90.0, 0.0);
    let d = haversine_distance(&north, &south);
    let expected = std::f64::consts::PI * 6_371_000.0;
    assert!(
        (d - expected).abs() < 1.0,
        "expected ~{expected}, got {d}"
    );
}

#[test]
fn haversine_known_city_pair() {
    // New York (40.7128, -74.0060) → London (51.5074, -0.1278) ≈ 5,570 km.
    let ny = GeoPoint::new(40.7128, -74.0060);
    let london = GeoPoint::new(51.5074, -0.1278);
    let d = haversine_distance(&ny, &london);
    assert!(
        (d - 5_570_000.0).abs() < 30_000.0, // within 30 km tolerance
        "expected ~5,570 km, got {:.0} m",
        d
    );
}

// ── Route total distance ────────────────────────────────────────────────

#[test]
fn route_total_distance_empty() {
    assert!((route_total_distance(&[]) - 0.0).abs() < 1e-6);
}

#[test]
fn route_total_distance_single_waypoint() {
    let wps = [GeoPoint::new(0.0, 0.0)];
    assert!((route_total_distance(&wps) - 0.0).abs() < 1e-6);
}

#[test]
fn route_total_distance_two_waypoints() {
    let wps = [GeoPoint::new(0.0, 0.0), GeoPoint::new(0.0, 1.0)];
    let d = route_total_distance(&wps);
    assert!(
        (d - 111_195.0).abs() < 100.0,
        "expected ~111,195 m, got {d}"
    );
}

#[test]
fn route_total_distance_multiple_waypoints_sums_segments() {
    // Three equidistant waypoints along the equator.
    let wps = [
        GeoPoint::new(0.0, 0.0),
        GeoPoint::new(0.0, 1.0),
        GeoPoint::new(0.0, 2.0),
    ];
    let d = route_total_distance(&wps);
    // Should be about 2 × 111,195 m.
    assert!(
        (d - 222_390.0).abs() < 200.0,
        "expected ~222,390 m, got {d}"
    );
}

// ── Point in geofence ───────────────────────────────────────────────────

fn make_geofence(center: GeoPoint, radius_meters: f64) -> Geofence {
    Geofence {
        id: GeofenceId::nil(),
        name: "test".into(),
        center,
        radius_meters,
        activity_id: None,
    }
}

#[test]
fn point_at_center_is_in_geofence() {
    let gf = make_geofence(GeoPoint::new(0.0, 0.0), 1000.0);
    assert!(point_in_geofence(&GeoPoint::new(0.0, 0.0), &gf));
}

#[test]
fn point_inside_geofence() {
    // 0.001° ≈ 111 m, well within 1 km radius.
    let gf = make_geofence(GeoPoint::new(0.0, 0.0), 1_000.0);
    assert!(point_in_geofence(&GeoPoint::new(0.001, 0.0), &gf));
}

#[test]
fn point_outside_geofence() {
    // 0.01° ≈ 1,112 m, just outside 1 km radius.
    let gf = make_geofence(GeoPoint::new(0.0, 0.0), 1_000.0);
    assert!(!point_in_geofence(&GeoPoint::new(0.01, 0.0), &gf));
}

#[test]
fn point_on_boundary_is_inside() {
    // Geofence with radius exactly equal to the distance.
    let center = GeoPoint::new(0.0, 0.0);
    let edge = GeoPoint::new(0.0, 1.0);
    let radius = haversine_distance(&center, &edge);
    let gf = make_geofence(center, radius);
    assert!(point_in_geofence(&edge, &gf));
}

// ── Closest point on route ──────────────────────────────────────────────

#[test]
fn closest_point_on_single_segment_perpendicular() {
    // Horizontal segment along the equator from (0,0) to (0,2).
    // Query point directly "above" the midpoint at (0.5, 1.0).
    let wps = [GeoPoint::new(0.0, 0.0), GeoPoint::new(0.0, 2.0)];
    let query = GeoPoint::new(0.5, 1.0);

    let (closest, dist) = closest_point_on_route(&query, &wps);

    // Closest point should be near (0, 1).
    assert!(
        (closest.lat - 0.0).abs() < 0.01,
        "expected lat ≈ 0, got {}",
        closest.lat
    );
    assert!(
        (closest.lon - 1.0).abs() < 0.01,
        "expected lon ≈ 1, got {}",
        closest.lon
    );

    // Distance should be ~0.5° of latitude ≈ 55,597 m.
    assert!(
        (dist - 55_597.0).abs() < 500.0,
        "expected ~55,597 m, got {dist}"
    );
}

#[test]
fn closest_point_clamped_to_start() {
    // Segment from (0,0) to (0,2). Query point at (0, -1) — "before" the start.
    let wps = [GeoPoint::new(0.0, 0.0), GeoPoint::new(0.0, 2.0)];
    let query = GeoPoint::new(0.0, -1.0);

    let (closest, _dist) = closest_point_on_route(&query, &wps);

    // Should clamp to the start endpoint (0, 0).
    assert!(
        (closest.lat - 0.0).abs() < 0.01,
        "expected lat ≈ 0, got {}",
        closest.lat
    );
    assert!(
        (closest.lon - 0.0).abs() < 0.01,
        "expected lon ≈ 0, got {}",
        closest.lon
    );
}

#[test]
fn closest_point_clamped_to_end() {
    // Segment from (0,0) to (0,2). Query point at (0, 3) — "past" the end.
    let wps = [GeoPoint::new(0.0, 0.0), GeoPoint::new(0.0, 2.0)];
    let query = GeoPoint::new(0.0, 3.0);

    let (closest, _dist) = closest_point_on_route(&query, &wps);

    // Should clamp to the end endpoint (0, 2).
    assert!(
        (closest.lat - 0.0).abs() < 0.01,
        "expected lat ≈ 0, got {}",
        closest.lat
    );
    assert!(
        (closest.lon - 2.0).abs() < 0.01,
        "expected lon ≈ 2, got {}",
        closest.lon
    );
}

#[test]
fn closest_point_multi_segment_picks_nearest() {
    // Two-segment route: (0,0) → (0,1) → (5,1).
    // Query at (0, 0.5) — sits right on the first segment.
    let wps = [
        GeoPoint::new(0.0, 0.0),
        GeoPoint::new(0.0, 1.0),
        GeoPoint::new(5.0, 1.0),
    ];
    let query = GeoPoint::new(0.0, 0.5);

    let (closest, dist) = closest_point_on_route(&query, &wps);

    // The closest point should be on the first segment at approximately (0, 0.5).
    assert!(
        (closest.lat - 0.0).abs() < 0.01,
        "expected lat ≈ 0, got {}",
        closest.lat
    );
    assert!(
        (closest.lon - 0.5).abs() < 0.01,
        "expected lon ≈ 0.5, got {}",
        closest.lon
    );
    // Distance should be essentially zero.
    assert!(
        dist < 100.0,
        "expected near-zero distance, got {dist}"
    );
}
