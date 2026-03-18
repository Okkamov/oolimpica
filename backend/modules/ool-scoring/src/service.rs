//! Scoring service — orchestrates event processing and leaderboard retrieval.
//!
//! [`ScoringService`] sits between the transport layer (handlers) and the
//! persistence layer ([`ScoreRepository`]) and uses [`ScoringEngine`] to
//! compute scores before upserting them.

use chrono::Utc;
use ool_db::ScoreRepository;
use ool_domain::activity::{ActivityInstanceId, RankOrder, ScoringConfig};
use ool_domain::scoring::{LeaderboardEntry, Score, ScoringEvent};
use uuid::Uuid;

use crate::engine::ScoringEngine;
use crate::error::ScoringError;

/// Service for processing scoring events and retrieving leaderboards.
///
/// Generic over the repository implementation so that production code can
/// inject a real database-backed repo while tests use an in-memory mock.
pub struct ScoringService<R: ScoreRepository> {
    /// Underlying score repository.
    repo: R,
}

impl<R: ScoreRepository> ScoringService<R> {
    /// Create a new `ScoringService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Process a scoring event: compute the score using the provided config
    /// and upsert it into the repository.
    ///
    /// # Errors
    ///
    /// Returns [`ScoringError::Database`] if the upsert fails.
    pub async fn process_event(
        &self,
        instance_id: ActivityInstanceId,
        config: &ScoringConfig,
        event: &ScoringEvent,
    ) -> Result<Score, ScoringError> {
        if config.parameters.is_empty() {
            return Err(ScoringError::NoParameters);
        }

        let engine = ScoringEngine::new(config.clone());
        let value = engine.compute_score(std::slice::from_ref(event));

        let score = Score {
            id: Uuid::now_v7(),
            activity_instance_id: instance_id,
            user_id: event.user_id,
            value,
            breakdown: None,
            computed_at: Utc::now(),
        };

        self.repo.upsert_score(&score).await?;

        Ok(score)
    }

    /// Retrieve the leaderboard for an activity instance.
    ///
    /// Returns up to `limit` entries ranked according to the repository's
    /// ordering.
    ///
    /// # Errors
    ///
    /// Returns [`ScoringError::Database`] if the query fails.
    pub async fn get_leaderboard(
        &self,
        instance_id: ActivityInstanceId,
        rank_order: RankOrder,
        limit: u32,
    ) -> Result<Vec<LeaderboardEntry>, ScoringError> {
        let entries = self
            .repo
            .get_leaderboard(instance_id, rank_order, limit)
            .await?;
        Ok(entries)
    }
}
