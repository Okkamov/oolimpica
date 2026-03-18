//! Unit tests for `ActivityService` using a mock in-memory repository.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use ool_activity::error::ActivityError;
use ool_activity::service::ActivityService;
use ool_db::{ActivityFilter, ActivityRepository, DbError};
use ool_domain::activity::{
    ActivityDefinition, ActivityDefinitionState, ActivityId, ActivityInstance, ActivityInstanceId,
    ActivityState, ActivityType, Locality, NewActivityDefinition, Openness, RankOrder,
    RoleDefinition, ScoringConfig, ScoringParameter, ScoringParameterType, SportId, TimeConstraint,
};
use ool_domain::user::UserId;
use uuid::Uuid;

// ── Mock Repository ──────────────────────────────────────────────────

/// Shared in-memory state for the mock repository.
#[derive(Debug, Default)]
struct MockState {
    definitions: HashMap<ActivityId, ActivityDefinition>,
    instances: HashMap<ActivityInstanceId, ActivityInstance>,
}

/// A mock `ActivityRepository` backed by `Arc<Mutex<HashMap>>` collections.
#[derive(Debug, Clone, Default)]
struct MockActivityRepository {
    state: Arc<Mutex<MockState>>,
}

impl ActivityRepository for MockActivityRepository {
    async fn create_definition(
        &self,
        author_id: UserId,
        new: &NewActivityDefinition,
    ) -> Result<ActivityDefinition, DbError> {
        let now = Utc::now();
        let definition = ActivityDefinition {
            id: ActivityId::new(),
            version: 1,
            author_id,
            sport_id: new.sport_id,
            route_id: new.route_id,
            name: new.name.clone(),
            description: new.description.clone(),
            activity_type: new.activity_type,
            openness: new.openness,
            membership_rules: None,
            locality: new.locality,
            time_constraint: new.time_constraint.clone(),
            roles: new.roles.clone(),
            data_sources: new.data_sources.clone(),
            scoring: new.scoring.clone(),
            additional_settings: new.additional_settings.clone(),
            state: ActivityDefinitionState::Draft,
            parent_id: new.parent_id,
            created_at: now,
            updated_at: now,
        };

        let mut s = self.state.lock().unwrap();
        s.definitions.insert(definition.id, definition.clone());
        Ok(definition)
    }

    async fn find_definition_by_id(
        &self,
        id: ActivityId,
    ) -> Result<Option<ActivityDefinition>, DbError> {
        let s = self.state.lock().unwrap();
        Ok(s.definitions.get(&id).cloned())
    }

    async fn list_definitions(
        &self,
        filter: &ActivityFilter,
    ) -> Result<Vec<ActivityDefinition>, DbError> {
        let s = self.state.lock().unwrap();
        let mut results: Vec<_> = s
            .definitions
            .values()
            .filter(|d| {
                filter.sport_id.is_none_or(|sid| d.sport_id == sid)
                    && filter.activity_type.is_none_or(|at| d.activity_type == at)
                    && filter.state.is_none_or(|st| d.state == st)
                    && filter.author_id.is_none_or(|aid| d.author_id == aid)
            })
            .cloned()
            .collect();

        // Apply offset and limit.
        if let Some(offset) = filter.offset {
            results = results.into_iter().skip(offset as usize).collect();
        }
        if let Some(limit) = filter.limit {
            results.truncate(limit as usize);
        }

        Ok(results)
    }

    async fn update_definition_state(
        &self,
        id: ActivityId,
        state: ActivityDefinitionState,
    ) -> Result<(), DbError> {
        let mut s = self.state.lock().unwrap();
        let def = s
            .definitions
            .get_mut(&id)
            .ok_or_else(|| DbError::NotFound(format!("definition {id}")))?;
        def.state = state;
        def.updated_at = Utc::now();
        Ok(())
    }

    async fn create_instance(
        &self,
        definition_id: ActivityId,
    ) -> Result<ActivityInstance, DbError> {
        let now = Utc::now();
        let instance = ActivityInstance {
            id: ActivityInstanceId::new(),
            definition_id,
            state: ActivityState::Draft,
            started_at: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };

        let mut s = self.state.lock().unwrap();
        s.instances.insert(instance.id, instance.clone());
        Ok(instance)
    }

    async fn find_instance_by_id(
        &self,
        id: ActivityInstanceId,
    ) -> Result<Option<ActivityInstance>, DbError> {
        let s = self.state.lock().unwrap();
        Ok(s.instances.get(&id).cloned())
    }

    async fn update_instance_state(
        &self,
        id: ActivityInstanceId,
        state: ActivityState,
    ) -> Result<(), DbError> {
        let mut s = self.state.lock().unwrap();
        let inst = s
            .instances
            .get_mut(&id)
            .ok_or_else(|| DbError::NotFound(format!("instance {id}")))?;
        inst.state = state;
        if state == ActivityState::Active && inst.started_at.is_none() {
            inst.started_at = Some(Utc::now());
        }
        if state == ActivityState::Completed {
            inst.completed_at = Some(Utc::now());
        }
        inst.updated_at = Utc::now();
        Ok(())
    }
}

// ── Helpers ──────────────────────────────────────────────────────────

/// Build a minimal `NewActivityDefinition` for testing.
fn sample_new_definition() -> NewActivityDefinition {
    NewActivityDefinition {
        sport_id: SportId::new(),
        route_id: None,
        name: "Test Run".to_string(),
        description: "A test running activity".to_string(),
        activity_type: ActivityType::Individual,
        openness: Openness::Open,
        locality: Locality::Local,
        time_constraint: TimeConstraint::Unbounded,
        roles: vec![RoleDefinition {
            name: "runner".to_string(),
            is_oracle: false,
            min_count: Some(1),
            max_count: None,
        }],
        data_sources: vec![],
        scoring: ScoringConfig {
            parameters: vec![ScoringParameter {
                name: "time".to_string(),
                param_type: ScoringParameterType::Time,
                weight: 1.0,
            }],
            formula: None,
            dsl_code: None,
            rank_order: RankOrder::Asc,
        },
        additional_settings: serde_json::json!({}),
        parent_id: None,
    }
}

/// Shorthand: run an async block on a fresh Tokio runtime.
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().unwrap().block_on(f)
}

// ── Tests ────────────────────────────────────────────────────────────

#[test]
fn test_create_definition_returns_draft_state() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .expect("create_definition should succeed");

        assert_eq!(def.state, ActivityDefinitionState::Draft);
        assert_eq!(def.author_id, author);
        assert_eq!(def.name, "Test Run");
    });
}

#[test]
fn test_create_definition_preserves_route_id() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();
        let route_id = Uuid::now_v7();
        let mut new_definition = sample_new_definition();
        new_definition.route_id = Some(route_id);

        let def = service
            .create_definition(author, &new_definition)
            .await
            .expect("create_definition should succeed");

        assert_eq!(def.route_id, Some(route_id));
    });
}

#[test]
fn test_publish_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        service.publish_definition(def.id).await.unwrap();

        let published = service.get_definition(def.id).await.unwrap();
        assert_eq!(published.state, ActivityDefinitionState::Published);
    });
}

#[test]
fn test_cannot_publish_already_published_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        service.publish_definition(def.id).await.unwrap();

        // Attempting to publish again should fail.
        let err = service
            .publish_definition(def.id)
            .await
            .expect_err("should fail on already-published definition");

        assert!(
            matches!(err, ActivityError::InvalidDefinitionState { .. }),
            "expected InvalidDefinitionState, got {err:?}"
        );
    });
}

#[test]
fn test_deprecate_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        service.publish_definition(def.id).await.unwrap();
        service.deprecate_definition(def.id).await.unwrap();

        let deprecated = service.get_definition(def.id).await.unwrap();
        assert_eq!(deprecated.state, ActivityDefinitionState::Deprecated);
    });
}

#[test]
fn test_cannot_deprecate_draft_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        let err = service
            .deprecate_definition(def.id)
            .await
            .expect_err("should fail on draft definition");

        assert!(
            matches!(err, ActivityError::InvalidDefinitionState { .. }),
            "expected InvalidDefinitionState, got {err:?}"
        );
    });
}

#[test]
fn test_create_instance_from_published_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        service.publish_definition(def.id).await.unwrap();

        let instance = service.create_instance(def.id).await.unwrap();

        assert_eq!(instance.definition_id, def.id);
        assert_eq!(instance.state, ActivityState::Draft);
    });
}

#[test]
fn test_cannot_create_instance_from_draft_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        let err = service
            .create_instance(def.id)
            .await
            .expect_err("should fail on draft definition");

        assert!(
            matches!(err, ActivityError::DefinitionNotPublished),
            "expected DefinitionNotPublished, got {err:?}"
        );
    });
}

#[test]
fn test_valid_instance_state_transitions() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def.id).await.unwrap();

        let instance = service.create_instance(def.id).await.unwrap();
        let id = instance.id;

        // Draft -> Published
        let state = service
            .transition_instance(def.id, id, ActivityState::Draft, ActivityState::Published)
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Published);

        // Published -> Active
        let state = service
            .transition_instance(def.id, id, ActivityState::Published, ActivityState::Active)
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Active);

        // Active -> Paused
        let state = service
            .transition_instance(def.id, id, ActivityState::Active, ActivityState::Paused)
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Paused);

        // Paused -> Active (resume)
        let state = service
            .transition_instance(def.id, id, ActivityState::Paused, ActivityState::Active)
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Active);

        // Active -> Completed
        let state = service
            .transition_instance(def.id, id, ActivityState::Active, ActivityState::Completed)
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Completed);

        // Completed -> Archived
        let state = service
            .transition_instance(
                def.id,
                id,
                ActivityState::Completed,
                ActivityState::Archived,
            )
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Archived);
    });
}

#[test]
fn test_cancel_from_any_non_archived_state() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def.id).await.unwrap();

        // Test cancel from Draft.
        let instance = service.create_instance(def.id).await.unwrap();
        let state = service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Draft,
                ActivityState::Cancelled,
            )
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Cancelled);

        // Test cancel from Published.
        let instance = service.create_instance(def.id).await.unwrap();
        service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Draft,
                ActivityState::Published,
            )
            .await
            .unwrap();
        let state = service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Published,
                ActivityState::Cancelled,
            )
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Cancelled);

        // Test cancel from Active.
        let instance = service.create_instance(def.id).await.unwrap();
        service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Draft,
                ActivityState::Published,
            )
            .await
            .unwrap();
        service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Published,
                ActivityState::Active,
            )
            .await
            .unwrap();
        let state = service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Active,
                ActivityState::Cancelled,
            )
            .await
            .unwrap()
            .state;
        assert_eq!(state, ActivityState::Cancelled);
    });
}

#[test]
fn test_invalid_state_transitions_are_rejected() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def.id).await.unwrap();
        let instance = service.create_instance(def.id).await.unwrap();
        let id = instance.id;

        // Draft -> Active (must go through Published first)
        let err = service
            .transition_instance(def.id, id, ActivityState::Draft, ActivityState::Active)
            .await
            .expect_err("Draft -> Active should be invalid");
        assert!(
            matches!(err, ActivityError::InvalidStateTransition { .. }),
            "expected InvalidStateTransition, got {err:?}"
        );

        // Draft -> Completed (must go through Published -> Active first)
        let err = service
            .transition_instance(def.id, id, ActivityState::Draft, ActivityState::Completed)
            .await
            .expect_err("Draft -> Completed should be invalid");
        assert!(
            matches!(err, ActivityError::InvalidStateTransition { .. }),
            "expected InvalidStateTransition, got {err:?}"
        );

        // Draft -> Archived (not a valid transition)
        let err = service
            .transition_instance(def.id, id, ActivityState::Draft, ActivityState::Archived)
            .await
            .expect_err("Draft -> Archived should be invalid");
        assert!(
            matches!(err, ActivityError::InvalidStateTransition { .. }),
            "expected InvalidStateTransition, got {err:?}"
        );
    });
}

#[test]
fn test_transition_rejects_stale_client_state() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def.id).await.unwrap();
        let instance = service.create_instance(def.id).await.unwrap();

        service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Draft,
                ActivityState::Published,
            )
            .await
            .unwrap();

        let err = service
            .transition_instance(
                def.id,
                instance.id,
                ActivityState::Draft,
                ActivityState::Active,
            )
            .await
            .expect_err("stale client state should be rejected");

        assert!(
            matches!(err, ActivityError::InstanceStateMismatch { .. }),
            "expected InstanceStateMismatch, got {err:?}"
        );
    });
}

#[test]
fn test_transition_rejects_wrong_parent_definition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def_a = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        let def_b = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def_a.id).await.unwrap();
        service.publish_definition(def_b.id).await.unwrap();

        let instance = service.create_instance(def_a.id).await.unwrap();

        let err = service
            .transition_instance(
                def_b.id,
                instance.id,
                ActivityState::Draft,
                ActivityState::Published,
            )
            .await
            .expect_err("wrong parent definition should be rejected");

        assert!(
            matches!(err, ActivityError::InstanceNotFound(_)),
            "expected InstanceNotFound, got {err:?}"
        );
    });
}

#[test]
fn test_archived_cannot_transition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def.id).await.unwrap();
        let instance = service.create_instance(def.id).await.unwrap();
        let id = instance.id;

        // Drive to Archived: Draft -> Published -> Active -> Completed -> Archived
        service
            .transition_instance(def.id, id, ActivityState::Draft, ActivityState::Published)
            .await
            .unwrap();
        service
            .transition_instance(def.id, id, ActivityState::Published, ActivityState::Active)
            .await
            .unwrap();
        service
            .transition_instance(def.id, id, ActivityState::Active, ActivityState::Completed)
            .await
            .unwrap();
        service
            .transition_instance(
                def.id,
                id,
                ActivityState::Completed,
                ActivityState::Archived,
            )
            .await
            .unwrap();

        // Archived -> anything should fail.
        for target in [
            ActivityState::Draft,
            ActivityState::Published,
            ActivityState::Active,
            ActivityState::Cancelled,
        ] {
            let err = service
                .transition_instance(def.id, id, ActivityState::Archived, target)
                .await
                .expect_err(&format!("Archived -> {target:?} should be invalid"));
            assert!(
                matches!(err, ActivityError::InvalidStateTransition { .. }),
                "expected InvalidStateTransition for Archived -> {target:?}, got {err:?}"
            );
        }
    });
}

#[test]
fn test_cancelled_cannot_transition() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        let def = service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service.publish_definition(def.id).await.unwrap();
        let instance = service.create_instance(def.id).await.unwrap();
        let id = instance.id;

        // Cancel from Draft.
        service
            .transition_instance(def.id, id, ActivityState::Draft, ActivityState::Cancelled)
            .await
            .unwrap();

        // Cancelled -> anything should fail.
        for target in [
            ActivityState::Draft,
            ActivityState::Published,
            ActivityState::Active,
            ActivityState::Completed,
            ActivityState::Archived,
        ] {
            let err = service
                .transition_instance(def.id, id, ActivityState::Cancelled, target)
                .await
                .expect_err(&format!("Cancelled -> {target:?} should be invalid"));
            assert!(
                matches!(err, ActivityError::InvalidStateTransition { .. }),
                "expected InvalidStateTransition for Cancelled -> {target:?}, got {err:?}"
            );
        }
    });
}

#[test]
fn test_get_definition_not_found() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);

        let err = service
            .get_definition(ActivityId::new())
            .await
            .expect_err("should fail for nonexistent definition");

        assert!(
            matches!(err, ActivityError::DefinitionNotFound(_)),
            "expected DefinitionNotFound, got {err:?}"
        );
    });
}

#[test]
fn test_list_definitions_with_filter() {
    block_on(async {
        let repo = MockActivityRepository::default();
        let service = ActivityService::new(repo);
        let author = UserId::new();

        // Create two definitions.
        service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();
        service
            .create_definition(author, &sample_new_definition())
            .await
            .unwrap();

        // List all.
        let all = service
            .list_definitions(&ActivityFilter::default())
            .await
            .unwrap();
        assert_eq!(all.len(), 2);

        // List with state filter (both are Draft).
        let drafts = service
            .list_definitions(&ActivityFilter {
                state: Some(ActivityDefinitionState::Draft),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(drafts.len(), 2);

        // List with published filter (none are published yet).
        let published = service
            .list_definitions(&ActivityFilter {
                state: Some(ActivityDefinitionState::Published),
                ..Default::default()
            })
            .await
            .unwrap();
        assert!(published.is_empty());
    });
}
