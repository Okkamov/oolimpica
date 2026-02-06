//! Tests for geospatial utility functions.

use chrono::Utc;
use ool_domain::{ActivityInstanceId, TrackingPoint, TrackingSessionId, UserId};
use ool_tracking::geo::{haversine_distance, total_distance, total_duration};

/// Helper to create a tracking point at the given coordinates and time offset.
fn make_point_at(lat: f64, lon: f64, seconds_offset: i64) -> TrackingPoint {
    let base = Utc::now();
    TrackingPoint {
        session_id: TrackingSessionId::nil(),
        activity_id: ActivityInstanceId::nil(),
        user_id: UserId::nil(),
        timestamp: base + chrono::Duration::seconds(seconds_offset),
        latitude: lat,
        longitude: lon,
        altitude: None,
        speed: None,
        heading: None,
        accuracy: None,
        heart_rate: None,
        cadence: None,
        power: None,
        extra: None,
    }
}

// ── Haversine distance ──────────────────────────────────────────────────

#[test]
fn same_point_zero_distance() {
    let d = haversine_distance(40.0, -74.0, 40.0, -74.0);
    assert!(
        d.abs() < 1e-6,
        "distance between same point should be ~0, got {d}"
    );
}

#[test]
fn known_distance_new_york_to_london() {
    // New York (40.7128° N, 74.0060° W) to London (51.5074° N, 0.1278° W)
    // Known great-circle distance ≈ 5,570 km
    let d = haversine_distance(40.7128, -74.0060, 51.5074, -0.1278);
    let d_km = d / 1000.0;
    assert!(
        (d_km - 5570.0).abs() < 50.0,
        "NY-London distance should be ~5570 km, got {d_km} km"
    );
}

#[test]
fn known_distance_equator_one_degree() {
    // One degree of longitude at the equator ≈ 111.32 km
    let d = haversine_distance(0.0, 0.0, 0.0, 1.0);
    let d_km = d / 1000.0;
    assert!(
        (d_km - 111.32).abs() < 1.0,
        "one degree at equator should be ~111.32 km, got {d_km} km"
    );
}

#[test]
fn antipodal_distance() {
    // North pole to south pole ≈ 20,015 km (half Earth circumference)
    let d = haversine_distance(90.0, 0.0, -90.0, 0.0);
    let d_km = d / 1000.0;
    assert!(
        (d_km - 20015.0).abs() < 100.0,
        "pole-to-pole distance should be ~20015 km, got {d_km} km"
    );
}

#[test]
fn symmetry() {
    let d1 = haversine_distance(40.0, -74.0, 51.0, -0.1);
    let d2 = haversine_distance(51.0, -0.1, 40.0, -74.0);
    assert!(
        (d1 - d2).abs() < 1e-6,
        "haversine should be symmetric: {d1} vs {d2}"
    );
}

// ── Total distance ──────────────────────────────────────────────────────

#[test]
fn total_distance_empty_slice() {
    let d = total_distance(&[]);
    assert!(d.abs() < 1e-6);
}

#[test]
fn total_distance_single_point() {
    let points = vec![make_point_at(0.0, 0.0, 0)];
    let d = total_distance(&points);
    assert!(d.abs() < 1e-6);
}

#[test]
fn total_distance_two_points() {
    let points = vec![
        make_point_at(0.0, 0.0, 0),
        make_point_at(0.0, 1.0, 60),
    ];
    let d = total_distance(&points);
    let d_km = d / 1000.0;
    assert!(
        (d_km - 111.32).abs() < 1.0,
        "should be ~111 km, got {d_km} km"
    );
}

#[test]
fn total_distance_multiple_points_sum_of_segments() {
    // Three points along the equator: 0°→1°→2°.
    // Total distance should be ~222.6 km.
    let points = vec![
        make_point_at(0.0, 0.0, 0),
        make_point_at(0.0, 1.0, 60),
        make_point_at(0.0, 2.0, 120),
    ];
    let d = total_distance(&points);
    let d_km = d / 1000.0;
    assert!(
        (d_km - 222.64).abs() < 2.0,
        "should be ~222.6 km, got {d_km} km"
    );
}

// ── Total duration ──────────────────────────────────────────────────────

#[test]
fn total_duration_empty_slice() {
    assert!(total_duration(&[]).is_none());
}

#[test]
fn total_duration_single_point() {
    let points = vec![make_point_at(0.0, 0.0, 0)];
    assert!(total_duration(&points).is_none());
}

#[test]
fn total_duration_two_points() {
    let points = vec![
        make_point_at(0.0, 0.0, 0),
        make_point_at(0.0, 1.0, 120),
    ];
    let dur = total_duration(&points).unwrap();
    assert!(
        (dur - 120.0).abs() < 0.1,
        "duration should be 120s, got {dur}"
    );
}

#[test]
fn total_duration_span_of_first_and_last() {
    let points = vec![
        make_point_at(0.0, 0.0, 0),
        make_point_at(0.0, 0.5, 30),
        make_point_at(0.0, 1.0, 300),
    ];
    let dur = total_duration(&points).unwrap();
    assert!(
        (dur - 300.0).abs() < 0.1,
        "duration should be 300s (first to last), got {dur}"
    );
}
