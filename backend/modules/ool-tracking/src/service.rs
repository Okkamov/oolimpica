//! Core tracking service implementing session lifecycle and point ingestion.

use chrono::Utc;
use ool_db::TrackingRepository;
use ool_domain::{
    ActivityInstanceId, TrackingPoint, TrackingSession, TrackingSessionId, UserId,
};

use crate::error::TrackingError;
use crate::geo;
use crate::validation;

/// Service responsible for tracking session management and data ingestion.
///
/// Generic over the repository implementation so it can be tested with mocks.
pub struct TrackingService<R: TrackingRepository> {
    repo: R,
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
