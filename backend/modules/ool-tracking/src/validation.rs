//! Validation logic for tracking points and batches.

use ool_domain::TrackingPoint;

use crate::error::TrackingError;

/// Validate a single tracking point.
///
/// Checks:
/// - Latitude is in `[-90, 90]`
/// - Longitude is in `[-180, 180]`
/// - Speed, if present, is non-negative
/// - Accuracy, if present, is non-negative
/// - Heading, if present, is in `[0, 360]`
pub fn validate_point(point: &TrackingPoint) -> Result<(), TrackingError> {
    if !(-90.0..=90.0).contains(&point.latitude) {
        return Err(TrackingError::InvalidPoint(format!(
            "latitude {} out of range [-90, 90]",
            point.latitude
        )));
    }

    if !(-180.0..=180.0).contains(&point.longitude) {
        return Err(TrackingError::InvalidPoint(format!(
            "longitude {} out of range [-180, 180]",
            point.longitude
        )));
    }

    if let Some(speed) = point.speed {
        if speed < 0.0 {
            return Err(TrackingError::InvalidPoint(format!(
                "speed {speed} must be non-negative"
            )));
        }
    }

    if let Some(accuracy) = point.accuracy {
        if accuracy < 0.0 {
            return Err(TrackingError::InvalidPoint(format!(
                "accuracy {accuracy} must be non-negative"
            )));
        }
    }

    if let Some(heading) = point.heading {
        if !(0.0..=360.0).contains(&heading) {
            return Err(TrackingError::InvalidPoint(format!(
                "heading {heading} out of range [0, 360]"
            )));
        }
    }

    Ok(())
}

/// Validate a batch of tracking points.
///
/// Checks:
/// - The batch is non-empty
/// - All points share the same `session_id`
/// - Timestamps are monotonically non-decreasing
/// - Each individual point passes [`validate_point`]
pub fn validate_batch(points: &[TrackingPoint]) -> Result<(), TrackingError> {
    if points.is_empty() {
        return Err(TrackingError::InvalidBatch(
            "batch must contain at least one point".to_string(),
        ));
    }

    let session_id = points[0].session_id;
    for point in points {
        if point.session_id != session_id {
            return Err(TrackingError::InvalidBatch(format!(
                "mixed session IDs in batch: expected {session_id}, found {}",
                point.session_id
            )));
        }
        validate_point(point)?;
    }

    for window in points.windows(2) {
        if window[1].timestamp < window[0].timestamp {
            return Err(TrackingError::InvalidBatch(format!(
                "timestamps not monotonically increasing: {} > {}",
                window[0].timestamp, window[1].timestamp
            )));
        }
    }

    Ok(())
}
