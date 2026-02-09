//! Tests for tracking point and batch validation.

use chrono::Utc;
use ool_domain::{ActivityInstanceId, TrackingPoint, TrackingSessionId, UserId};
use ool_tracking::validation::{validate_batch, validate_point};

/// Helper to create a valid tracking point with sensible defaults.
fn make_point(lat: f64, lon: f64) -> TrackingPoint {
    TrackingPoint {
        session_id: TrackingSessionId::new(),
        activity_id: ActivityInstanceId::new(),
        user_id: UserId::new(),
        timestamp: Utc::now(),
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

#[test]
fn valid_point_passes() {
    let point = make_point(45.0, 90.0);
    assert!(validate_point(&point).is_ok());
}

#[test]
fn valid_point_at_boundaries() {
    assert!(validate_point(&make_point(90.0, 180.0)).is_ok());
    assert!(validate_point(&make_point(-90.0, -180.0)).is_ok());
    assert!(validate_point(&make_point(0.0, 0.0)).is_ok());
}

#[test]
fn invalid_latitude_too_high() {
    let point = make_point(90.1, 0.0);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("latitude"),
        "error should mention latitude: {msg}"
    );
}

#[test]
fn invalid_latitude_too_low() {
    let point = make_point(-90.1, 0.0);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("latitude"),
        "error should mention latitude: {msg}"
    );
}

#[test]
fn invalid_longitude_too_high() {
    let point = make_point(0.0, 180.1);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("longitude"),
        "error should mention longitude: {msg}"
    );
}

#[test]
fn invalid_longitude_too_low() {
    let point = make_point(0.0, -180.1);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("longitude"),
        "error should mention longitude: {msg}"
    );
}

#[test]
fn invalid_negative_speed() {
    let mut point = make_point(0.0, 0.0);
    point.speed = Some(-1.0);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("speed"), "error should mention speed: {msg}");
}

#[test]
fn valid_zero_speed() {
    let mut point = make_point(0.0, 0.0);
    point.speed = Some(0.0);
    assert!(validate_point(&point).is_ok());
}

#[test]
fn invalid_negative_accuracy() {
    let mut point = make_point(0.0, 0.0);
    point.accuracy = Some(-5.0);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("accuracy"),
        "error should mention accuracy: {msg}"
    );
}

#[test]
fn invalid_heading_too_high() {
    let mut point = make_point(0.0, 0.0);
    point.heading = Some(361.0);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("heading"),
        "error should mention heading: {msg}"
    );
}

#[test]
fn invalid_heading_negative() {
    let mut point = make_point(0.0, 0.0);
    point.heading = Some(-1.0);
    let err = validate_point(&point).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("heading"),
        "error should mention heading: {msg}"
    );
}

#[test]
fn valid_heading_at_boundaries() {
    let mut point = make_point(0.0, 0.0);
    point.heading = Some(0.0);
    assert!(validate_point(&point).is_ok());

    point.heading = Some(360.0);
    assert!(validate_point(&point).is_ok());
}

// ── Batch validation ────────────────────────────────────────────────────

#[test]
fn empty_batch_rejected() {
    let err = validate_batch(&[]).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("at least one"),
        "error should mention empty batch: {msg}"
    );
}

#[test]
fn single_point_batch_valid() {
    let point = make_point(10.0, 20.0);
    assert!(validate_batch(&[point]).is_ok());
}

#[test]
fn batch_with_monotonic_timestamps() {
    let session_id = TrackingSessionId::new();
    let activity_id = ActivityInstanceId::new();
    let user_id = UserId::new();
    let now = Utc::now();

    let points: Vec<TrackingPoint> = (0..5)
        .map(|i| TrackingPoint {
            session_id,
            activity_id,
            user_id,
            timestamp: now + chrono::Duration::seconds(i),
            latitude: 40.0 + i as f64 * 0.001,
            longitude: -74.0,
            altitude: None,
            speed: None,
            heading: None,
            accuracy: None,
            heart_rate: None,
            cadence: None,
            power: None,
            extra: None,
        })
        .collect();

    assert!(validate_batch(&points).is_ok());
}

#[test]
fn batch_with_non_monotonic_timestamps_rejected() {
    let session_id = TrackingSessionId::new();
    let activity_id = ActivityInstanceId::new();
    let user_id = UserId::new();
    let now = Utc::now();

    let points = vec![
        TrackingPoint {
            session_id,
            activity_id,
            user_id,
            timestamp: now + chrono::Duration::seconds(2),
            latitude: 40.0,
            longitude: -74.0,
            altitude: None,
            speed: None,
            heading: None,
            accuracy: None,
            heart_rate: None,
            cadence: None,
            power: None,
            extra: None,
        },
        TrackingPoint {
            session_id,
            activity_id,
            user_id,
            timestamp: now + chrono::Duration::seconds(1),
            latitude: 40.001,
            longitude: -74.0,
            altitude: None,
            speed: None,
            heading: None,
            accuracy: None,
            heart_rate: None,
            cadence: None,
            power: None,
            extra: None,
        },
    ];

    let err = validate_batch(&points).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("monotonically"),
        "error should mention monotonic: {msg}"
    );
}

#[test]
fn batch_with_mixed_session_ids_rejected() {
    let activity_id = ActivityInstanceId::new();
    let user_id = UserId::new();
    let now = Utc::now();

    let points = vec![
        TrackingPoint {
            session_id: TrackingSessionId::new(),
            activity_id,
            user_id,
            timestamp: now,
            latitude: 40.0,
            longitude: -74.0,
            altitude: None,
            speed: None,
            heading: None,
            accuracy: None,
            heart_rate: None,
            cadence: None,
            power: None,
            extra: None,
        },
        TrackingPoint {
            session_id: TrackingSessionId::new(),
            activity_id,
            user_id,
            timestamp: now + chrono::Duration::seconds(1),
            latitude: 40.001,
            longitude: -74.0,
            altitude: None,
            speed: None,
            heading: None,
            accuracy: None,
            heart_rate: None,
            cadence: None,
            power: None,
            extra: None,
        },
    ];

    let err = validate_batch(&points).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("session"),
        "error should mention session ID mismatch: {msg}"
    );
}

#[test]
fn batch_with_invalid_point_rejected() {
    let session_id = TrackingSessionId::new();
    let activity_id = ActivityInstanceId::new();
    let user_id = UserId::new();

    let points = vec![TrackingPoint {
        session_id,
        activity_id,
        user_id,
        timestamp: Utc::now(),
        latitude: 999.0, // invalid
        longitude: 0.0,
        altitude: None,
        speed: None,
        heading: None,
        accuracy: None,
        heart_rate: None,
        cadence: None,
        power: None,
        extra: None,
    }];

    let err = validate_batch(&points).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("latitude"),
        "error should propagate point error: {msg}"
    );
}
