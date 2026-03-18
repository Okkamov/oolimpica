//! Tests for the scoring service with a mock repository.

use std::sync::{Arc, Mutex};

use chrono::Utc;
use ool_db::{DbError, ScoreRepository};
use ool_domain::activity::{
    ActivityInstanceId, RankOrder, ScoringConfig, ScoringParameter, ScoringParameterType,
};
use ool_domain::scoring::{LeaderboardEntry, Score, ScoringEvent};
use ool_domain::user::UserId;
use ool_scoring::service::ScoringService;
use serde_json::json;

/// In-memory mock implementation of [`ScoreRepository`].
#[derive(Debug, Clone, Default)]
struct MockScoreRepo {
    scores: Arc<Mutex<Vec<Score>>>,
    leaderboard: Arc<Mutex<Vec<LeaderboardEntry>>>,
}

impl ScoreRepository for MockScoreRepo {
    async fn upsert_score(&self, score: &Score) -> Result<(), DbError> {
        let mut scores = self.scores.lock().unwrap();
        // Upsert: replace if same user + instance, otherwise push.
        if let Some(existing) = scores.iter_mut().find(|s| {
            s.user_id == score.user_id && s.activity_instance_id == score.activity_instance_id
        }) {
            *existing = score.clone();
        } else {
            scores.push(score.clone());
        }
        Ok(())
    }

    async fn get_leaderboard(
        &self,
        _instance_id: ActivityInstanceId,
        _rank_order: RankOrder,
        limit: u32,
    ) -> Result<Vec<LeaderboardEntry>, DbError> {
        let lb = self.leaderboard.lock().unwrap();
        Ok(lb.iter().take(limit as usize).cloned().collect())
    }
}

/// Helper to build a simple scoring config.
fn make_config(parameters: Vec<ScoringParameter>, rank_order: RankOrder) -> ScoringConfig {
    ScoringConfig {
        parameters,
        formula: None,
        dsl_code: None,
        rank_order,
    }
}

/// Helper to create a scoring event.
fn make_event(user_id: UserId, data: serde_json::Value) -> ScoringEvent {
    ScoringEvent {
        event_type: "test".to_string(),
        user_id,
        timestamp: Utc::now(),
        data,
        source_role: None,
    }
}

#[test]
fn test_process_event_upserts_score() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockScoreRepo::default();
        let service = ScoringService::new(repo.clone());

        let config = make_config(
            vec![ScoringParameter {
                name: "time".to_string(),
                param_type: ScoringParameterType::Time,
                weight: 1.0,
            }],
            RankOrder::Asc,
        );
        let instance_id = ActivityInstanceId::new();
        let user_id = UserId::new();

        let event = make_event(user_id, json!({"time": 55.0}));
        let result = service.process_event(instance_id, &config, &event).await;

        assert!(result.is_ok());
        let score = result.unwrap();
        assert!((score.value - 55.0).abs() < f64::EPSILON);
        assert_eq!(score.user_id, user_id);
        assert_eq!(score.activity_instance_id, instance_id);

        // Verify stored in repo
        let stored = repo.scores.lock().unwrap();
        assert_eq!(stored.len(), 1);
        assert!((stored[0].value - 55.0).abs() < f64::EPSILON);
    });
}

#[test]
fn test_process_event_rejects_empty_scoring_config() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockScoreRepo::default();
        let service = ScoringService::new(repo);

        let config = make_config(vec![], RankOrder::Asc);
        let instance_id = ActivityInstanceId::new();
        let user_id = UserId::new();
        let event = make_event(user_id, json!({"time": 55.0}));

        let err = service
            .process_event(instance_id, &config, &event)
            .await
            .expect_err("empty scoring config should be rejected");

        assert!(matches!(
            err,
            ool_scoring::error::ScoringError::NoParameters
        ));
    });
}

#[test]
fn test_process_event_upserts_overwrites_existing() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockScoreRepo::default();
        let service = ScoringService::new(repo.clone());

        let config = make_config(
            vec![ScoringParameter {
                name: "points".to_string(),
                param_type: ScoringParameterType::Custom,
                weight: 1.0,
            }],
            RankOrder::Desc,
        );
        let instance_id = ActivityInstanceId::new();
        let user_id = UserId::new();

        // First event
        let event1 = make_event(user_id, json!({"value": 10.0}));
        service
            .process_event(instance_id, &config, &event1)
            .await
            .unwrap();

        // Second event for same user → should overwrite
        let event2 = make_event(user_id, json!({"value": 25.0}));
        service
            .process_event(instance_id, &config, &event2)
            .await
            .unwrap();

        let stored = repo.scores.lock().unwrap();
        assert_eq!(stored.len(), 1);
        assert!((stored[0].value - 25.0).abs() < f64::EPSILON);
    });
}

#[test]
fn test_get_leaderboard_returns_entries() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockScoreRepo::default();

        // Pre-populate leaderboard
        {
            let mut lb = repo.leaderboard.lock().unwrap();
            lb.push(LeaderboardEntry {
                rank: 1,
                user_id: UserId::new(),
                display_name: "Alice".to_string(),
                score: 100.0,
                updated_at: Utc::now(),
            });
            lb.push(LeaderboardEntry {
                rank: 2,
                user_id: UserId::new(),
                display_name: "Bob".to_string(),
                score: 80.0,
                updated_at: Utc::now(),
            });
            lb.push(LeaderboardEntry {
                rank: 3,
                user_id: UserId::new(),
                display_name: "Charlie".to_string(),
                score: 60.0,
                updated_at: Utc::now(),
            });
        }

        let service = ScoringService::new(repo);
        let instance_id = ActivityInstanceId::new();

        let entries = service
            .get_leaderboard(instance_id, RankOrder::Desc, 2)
            .await
            .unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].rank, 1);
        assert_eq!(entries[0].display_name, "Alice");
        assert_eq!(entries[1].rank, 2);
        assert_eq!(entries[1].display_name, "Bob");
    });
}

#[test]
fn test_get_leaderboard_empty() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockScoreRepo::default();
        let service = ScoringService::new(repo);
        let instance_id = ActivityInstanceId::new();

        let entries = service
            .get_leaderboard(instance_id, RankOrder::Desc, 10)
            .await
            .unwrap();
        assert!(entries.is_empty());
    });
}

#[test]
fn test_process_event_multi_param() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockScoreRepo::default();
        let service = ScoringService::new(repo.clone());

        let config = make_config(
            vec![
                ScoringParameter {
                    name: "time".to_string(),
                    param_type: ScoringParameterType::Time,
                    weight: 0.6,
                },
                ScoringParameter {
                    name: "distance".to_string(),
                    param_type: ScoringParameterType::Distance,
                    weight: 0.4,
                },
            ],
            RankOrder::Desc,
        );
        let instance_id = ActivityInstanceId::new();
        let user_id = UserId::new();

        let event = make_event(user_id, json!({"time": 100.0, "distance": 50.0}));
        let score = service
            .process_event(instance_id, &config, &event)
            .await
            .unwrap();

        // 100*0.6 + 50*0.4 = 60 + 20 = 80
        assert!((score.value - 80.0).abs() < f64::EPSILON);
    });
}
