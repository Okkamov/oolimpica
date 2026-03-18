//! Core tracking service implementing session lifecycle and point ingestion.

use chrono::Utc;
use ool_db::TrackingRepository;
use ool_domain::{ActivityInstanceId, TrackingPoint, TrackingSession, TrackingSessionId, UserId};

use crate::error::TrackingError;
use crate::geo;
use crate::validation;

/// Service responsible for tracking session management and data ingestion.
///
/// Generic over the repository implementation so it can be tested with mocks.
pub struct TrackingService<R: TrackingRepository> {
    repo: R,
}

/// A predefined route checkpoint boundary used for section comparisons.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionBoundary {
    pub id: String,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: f64,
    pub waypoint_index: usize,
    pub distance_meters: f64,
}

/// One participant's elapsed time for a selected route section.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionComparisonEntry {
    pub session_id: TrackingSessionId,
    pub user_id: UserId,
    pub elapsed_seconds: f64,
}

impl<R: TrackingRepository> TrackingService<R> {
    /// Create a new `TrackingService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Start a new tracking session for the given activity instance and user.
    ///
    /// Generates a new [`TrackingSessionId`] and persists the session via the
    /// repository.
    pub async fn start_session(
        &self,
        activity_instance_id: ActivityInstanceId,
        user_id: UserId,
    ) -> Result<TrackingSession, TrackingError> {
        let session = TrackingSession {
            id: TrackingSessionId::new(),
            activity_instance_id,
            user_id,
            started_at: Utc::now(),
            completed_at: None,
            point_count: 0,
            total_distance_meters: None,
            total_duration_seconds: None,
        };

        let created = self.repo.create_session(&session).await?;
        Ok(created)
    }

    /// Ingest a batch of tracking points into an existing session.
    ///
    /// Validates all points and the batch ordering, then inserts them via the
    /// repository. Returns the number of points inserted.
    pub async fn ingest_points(
        &self,
        session_id: TrackingSessionId,
        points: Vec<TrackingPoint>,
    ) -> Result<u64, TrackingError> {
        // Verify the session exists and is not completed.
        let session = self
            .repo
            .find_session_by_id(session_id)
            .await?
            .ok_or_else(|| TrackingError::SessionNotFound(session_id.to_string()))?;

        if session.completed_at.is_some() {
            return Err(TrackingError::SessionAlreadyCompleted(
                session_id.to_string(),
            ));
        }

        // Validate the batch.
        validation::validate_batch(&points)?;

        // Ensure all points reference the correct session.
        for point in &points {
            if point.session_id != session_id {
                return Err(TrackingError::InvalidBatch(format!(
                    "point session_id {} does not match target session {session_id}",
                    point.session_id
                )));
            }
        }

        let inserted = self.repo.insert_points(&points).await?;
        Ok(inserted)
    }

    /// Mark a tracking session as completed and compute summary statistics.
    ///
    /// Calls the repository's `complete_session` method and then retrieves
    /// the updated session.
    pub async fn complete_session(
        &self,
        session_id: TrackingSessionId,
    ) -> Result<TrackingSession, TrackingError> {
        let session = self
            .repo
            .find_session_by_id(session_id)
            .await?
            .ok_or_else(|| TrackingError::SessionNotFound(session_id.to_string()))?;

        if session.completed_at.is_some() {
            return Err(TrackingError::SessionAlreadyCompleted(
                session_id.to_string(),
            ));
        }

        self.repo.complete_session(session_id).await?;

        // Retrieve the updated session.
        let completed = self
            .repo
            .find_session_by_id(session_id)
            .await?
            .ok_or_else(|| TrackingError::SessionNotFound(session_id.to_string()))?;

        Ok(completed)
    }

    /// Retrieve a tracking session by its identifier.
    pub async fn get_session(
        &self,
        session_id: TrackingSessionId,
    ) -> Result<TrackingSession, TrackingError> {
        self.repo
            .find_session_by_id(session_id)
            .await?
            .ok_or_else(|| TrackingError::SessionNotFound(session_id.to_string()))
    }

    /// Retrieve all tracking points for a session, ordered by timestamp.
    pub async fn get_points(
        &self,
        session_id: TrackingSessionId,
    ) -> Result<Vec<TrackingPoint>, TrackingError> {
        let points = self.repo.find_points_by_session(session_id).await?;
        Ok(points)
    }

    /// Retrieve completed sessions for an activity instance.
    pub async fn list_completed_sessions(
        &self,
        activity_instance_id: ActivityInstanceId,
    ) -> Result<Vec<TrackingSession>, TrackingError> {
        let sessions = self
            .repo
            .find_completed_sessions_by_activity_instance(activity_instance_id)
            .await?;
        Ok(sessions)
    }
}

/// Compute summary statistics from a slice of tracking points.
///
/// Returns `(total_distance_meters, total_duration_seconds)`.
pub fn compute_summary(points: &[TrackingPoint]) -> (Option<f64>, Option<f64>) {
    let distance = if points.len() >= 2 {
        Some(geo::total_distance(points))
    } else {
        None
    };
    let duration = geo::total_duration(points);

    (distance, duration)
}

/// Compute elapsed time between two section boundaries based on checkpoint hits.
pub fn compute_section_elapsed(
    points: &[TrackingPoint],
    start: &SectionBoundary,
    end: &SectionBoundary,
) -> Option<f64> {
    if end.waypoint_index <= start.waypoint_index {
        return None;
    }

    let mut start_timestamp = None;

    for point in points {
        let distance_to_start = geo::haversine_distance(
            point.latitude,
            point.longitude,
            start.latitude,
            start.longitude,
        );

        if start_timestamp.is_none() && distance_to_start <= start.radius_meters {
            start_timestamp = Some(point.timestamp);
            continue;
        }

        if let Some(start_time) = start_timestamp {
            let distance_to_end = geo::haversine_distance(
                point.latitude,
                point.longitude,
                end.latitude,
                end.longitude,
            );

            if distance_to_end <= end.radius_meters && point.timestamp >= start_time {
                let elapsed_ms = (point.timestamp - start_time).num_milliseconds();
                if elapsed_ms >= 0 {
                    return Some(elapsed_ms as f64 / 1000.0);
                }
            }
        }
    }

    None
}
