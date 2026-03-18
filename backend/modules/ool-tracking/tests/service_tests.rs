//! Tests for the tracking service using a mock repository.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use ool_db::{DbError, TrackingRepository};
use ool_domain::{ActivityInstanceId, TrackingPoint, TrackingSession, TrackingSessionId, UserId};
use ool_tracking::service::{SectionBoundary, TrackingService, compute_section_elapsed};

// ── Mock Repository ─────────────────────────────────────────────────────

/// In-memory mock implementation of [`TrackingRepository`] for testing.
struct MockTrackingRepository {
    sessions: Arc<Mutex<HashMap<TrackingSessionId, TrackingSession>>>,
    points: Arc<Mutex<Vec<TrackingPoint>>>,
}

impl MockTrackingRepository {
    fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            points: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl TrackingRepository for MockTrackingRepository {
    fn create_session(
        &self,
        session: &TrackingSession,
    ) -> impl std::future::Future<Output = Result<TrackingSession, DbError>> + Send {
        let sessions = self.sessions.clone();
        let session = session.clone();
        async move {
            let mut map = sessions.lock().unwrap();
            map.insert(session.id, session.clone());
            Ok(session)
        }
    }

    fn insert_points(
        &self,
        new_points: &[TrackingPoint],
    ) -> impl std::future::Future<Output = Result<u64, DbError>> + Send {
        let points = self.points.clone();
        let new_points = new_points.to_vec();
        async move {
            let mut store = points.lock().unwrap();
            let count = new_points.len() as u64;
            store.extend(new_points);
            Ok(count)
        }
    }

    fn find_session_by_id(
        &self,
        id: TrackingSessionId,
    ) -> impl std::future::Future<Output = Result<Option<TrackingSession>, DbError>> + Send {
        let sessions = self.sessions.clone();
        async move {
            let map = sessions.lock().unwrap();
            Ok(map.get(&id).cloned())
        }
    }

    fn find_points_by_session(
        &self,
        id: TrackingSessionId,
    ) -> impl std::future::Future<Output = Result<Vec<TrackingPoint>, DbError>> + Send {
        let points = self.points.clone();
        async move {
            let store = points.lock().unwrap();
            Ok(store
                .iter()
                .filter(|point| point.session_id == id)
                .cloned()
                .collect())
        }
    }

    fn find_completed_sessions_by_activity_instance(
        &self,
        activity_instance_id: ActivityInstanceId,
    ) -> impl std::future::Future<Output = Result<Vec<TrackingSession>, DbError>> + Send {
        let sessions = self.sessions.clone();
        async move {
            let map = sessions.lock().unwrap();
            Ok(map
                .values()
                .filter(|session| {
                    session.activity_instance_id == activity_instance_id
                        && session.completed_at.is_some()
                })
                .cloned()
                .collect())
        }
    }

    fn complete_session(
        &self,
        id: TrackingSessionId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send {
        let sessions = self.sessions.clone();
        async move {
            let mut map = sessions.lock().unwrap();
            if let Some(session) = map.get_mut(&id) {
                session.completed_at = Some(Utc::now());
                Ok(())
            } else {
                Err(DbError::NotFound(format!("session {id} not found")))
            }
        }
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn start_session_creates_session() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let activity_id = ActivityInstanceId::new();
        let user_id = UserId::new();

        let session = service.start_session(activity_id, user_id).await.unwrap();

        assert_eq!(session.activity_instance_id, activity_id);
        assert_eq!(session.user_id, user_id);
        assert!(session.completed_at.is_none());
        assert_eq!(session.point_count, 0);
    });
}

#[test]
fn get_session_returns_created_session() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let session = service
            .start_session(ActivityInstanceId::new(), UserId::new())
            .await
            .unwrap();

        let retrieved = service.get_session(session.id).await.unwrap();
        assert_eq!(retrieved.id, session.id);
    });
}

#[test]
fn get_session_not_found() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let result = service.get_session(TrackingSessionId::new()).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("not found"), "should be not found: {msg}");
    });
}

#[test]
fn ingest_points_into_active_session() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let activity_id = ActivityInstanceId::new();
        let user_id = UserId::new();

        let session = service.start_session(activity_id, user_id).await.unwrap();
        let now = Utc::now();

        let points: Vec<TrackingPoint> = (0..3)
            .map(|i| TrackingPoint {
                session_id: session.id,
                activity_id,
                user_id,
                timestamp: now + chrono::Duration::seconds(i),
                latitude: 40.0 + i as f64 * 0.001,
                longitude: -74.0,
                altitude: None,
                speed: Some(5.0),
                heading: None,
                accuracy: None,
                heart_rate: None,
                cadence: None,
                power: None,
                extra: None,
            })
            .collect();

        let inserted = service.ingest_points(session.id, points).await.unwrap();
        assert_eq!(inserted, 3);
    });
}

#[test]
fn ingest_points_into_completed_session_fails() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let session = service
            .start_session(ActivityInstanceId::new(), UserId::new())
            .await
            .unwrap();

        // Complete the session first.
        service.complete_session(session.id).await.unwrap();

        let point = TrackingPoint {
            session_id: session.id,
            activity_id: session.activity_instance_id,
            user_id: session.user_id,
            timestamp: Utc::now(),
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
        };

        let result = service.ingest_points(session.id, vec![point]).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("already completed"),
            "should say already completed: {msg}"
        );
    });
}

#[test]
fn ingest_points_into_nonexistent_session_fails() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let fake_session_id = TrackingSessionId::new();
        let point = TrackingPoint {
            session_id: fake_session_id,
            activity_id: ActivityInstanceId::new(),
            user_id: UserId::new(),
            timestamp: Utc::now(),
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
        };

        let result = service.ingest_points(fake_session_id, vec![point]).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("not found"), "should be not found: {msg}");
    });
}

#[test]
fn complete_session_marks_completed() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let session = service
            .start_session(ActivityInstanceId::new(), UserId::new())
            .await
            .unwrap();

        assert!(session.completed_at.is_none());

        let completed = service.complete_session(session.id).await.unwrap();
        assert!(completed.completed_at.is_some());
    });
}

#[test]
fn complete_session_twice_fails() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let session = service
            .start_session(ActivityInstanceId::new(), UserId::new())
            .await
            .unwrap();

        service.complete_session(session.id).await.unwrap();

        let result = service.complete_session(session.id).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("already completed"),
            "should say already completed: {msg}"
        );
    });
}

#[test]
fn complete_nonexistent_session_fails() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let result = service.complete_session(TrackingSessionId::new()).await;
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("not found"), "should be not found: {msg}");
    });
}

#[test]
fn full_session_lifecycle() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockTrackingRepository::new();
        let service = TrackingService::new(repo);

        let activity_id = ActivityInstanceId::new();
        let user_id = UserId::new();

        // 1. Start session
        let session = service.start_session(activity_id, user_id).await.unwrap();
        assert!(session.completed_at.is_none());

        // 2. Ingest points
        let now = Utc::now();
        let points: Vec<TrackingPoint> = (0..5)
            .map(|i| TrackingPoint {
                session_id: session.id,
                activity_id,
                user_id,
                timestamp: now + chrono::Duration::seconds(i * 10),
                latitude: 40.0 + i as f64 * 0.01,
                longitude: -74.0 + i as f64 * 0.01,
                altitude: Some(100.0),
                speed: Some(3.0),
                heading: Some(45.0),
                accuracy: Some(5.0),
                heart_rate: Some(140),
                cadence: Some(80),
                power: Some(200),
                extra: None,
            })
            .collect();

        let inserted = service.ingest_points(session.id, points).await.unwrap();
        assert_eq!(inserted, 5);

        // 3. Complete session
        let completed = service.complete_session(session.id).await.unwrap();
        assert!(completed.completed_at.is_some());

        // 4. Verify no more ingestion
        let late_point = TrackingPoint {
            session_id: session.id,
            activity_id,
            user_id,
            timestamp: Utc::now(),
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
        };
        assert!(
            service
                .ingest_points(session.id, vec![late_point])
                .await
                .is_err()
        );
    });
}

#[test]
fn compute_section_elapsed_between_checkpoint_hits() {
    let session_id = TrackingSessionId::new();
    let activity_id = ActivityInstanceId::new();
    let user_id = UserId::new();
    let base = Utc::now();
    let points = vec![
        TrackingPoint {
            session_id,
            activity_id,
            user_id,
            timestamp: base,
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
            timestamp: base + chrono::Duration::seconds(30),
            latitude: 40.0005,
            longitude: -74.0005,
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

    let start = SectionBoundary {
        id: "start".into(),
        name: "Start".into(),
        latitude: 40.0,
        longitude: -74.0,
        radius_meters: 20.0,
        waypoint_index: 0,
        distance_meters: 0.0,
    };
    let end = SectionBoundary {
        id: "end".into(),
        name: "End".into(),
        latitude: 40.0005,
        longitude: -74.0005,
        radius_meters: 20.0,
        waypoint_index: 1,
        distance_meters: 50.0,
    };

    let elapsed = compute_section_elapsed(&points, &start, &end);
    assert_eq!(elapsed, Some(30.0));
}
