//! Tests for the oracle service layer using a mock repository.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ool_db::DbError;
use ool_db::OracleRepository;
use ool_domain::activity::ActivityId;
use ool_domain::oracle::{NewOracleMessage, OracleId, OracleMessage, OracleRegistration};
use ool_domain::user::UserId;
use ool_oracle::error::OracleError;
use ool_oracle::service::OracleService;
use serde_json::json;

// ── Mock Repository ──────────────────────────────────────────────────────

/// In-memory mock implementation of [`OracleRepository`].
struct MockOracleRepo {
    oracles: Arc<Mutex<HashMap<OracleId, OracleRegistration>>>,
    messages: Arc<Mutex<Vec<OracleMessage>>>,
}

impl MockOracleRepo {
    fn new() -> Self {
        Self {
            oracles: Arc::new(Mutex::new(HashMap::new())),
            messages: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl OracleRepository for MockOracleRepo {
    fn register_oracle(
        &self,
        registration: &OracleRegistration,
    ) -> impl std::future::Future<Output = Result<OracleRegistration, DbError>> + Send {
        let oracles = Arc::clone(&self.oracles);
        let reg = registration.clone();
        async move {
            let mut store = oracles.lock().unwrap();
            store.insert(reg.id, reg.clone());
            Ok(reg)
        }
    }

    fn find_oracle_by_id(
        &self,
        id: OracleId,
    ) -> impl std::future::Future<Output = Result<Option<OracleRegistration>, DbError>> + Send {
        let oracles = Arc::clone(&self.oracles);
        async move {
            let store = oracles.lock().unwrap();
            Ok(store.get(&id).cloned())
        }
    }

    fn find_oracle_for_activity(
        &self,
        user_id: UserId,
        activity_id: ActivityId,
    ) -> impl std::future::Future<Output = Result<Option<OracleRegistration>, DbError>> + Send {
        let oracles = Arc::clone(&self.oracles);
        async move {
            let store = oracles.lock().unwrap();
            let found = store
                .values()
                .find(|o| o.user_id == user_id && o.activity_id == activity_id)
                .cloned();
            Ok(found)
        }
    }

    fn store_message(
        &self,
        message: &OracleMessage,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send {
        let messages = Arc::clone(&self.messages);
        let msg = message.clone();
        async move {
            let mut store = messages.lock().unwrap();
            store.push(msg);
            Ok(())
        }
    }
}

// ── Helpers ──────────────────────────────────────────────────────────────

/// Build a `tokio::runtime::Runtime` for async tests.
fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

fn sample_schema() -> serde_json::Value {
    json!({
        "required": ["event", "value"],
        "properties": {
            "event": { "type": "string" },
            "value": { "type": "number" }
        }
    })
}

// ── Tests ────────────────────────────────────────────────────────────────

#[test]
fn test_register_oracle() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let user_id = UserId::new();
        let activity_id = ActivityId::new();

        let result = svc
            .register(user_id, activity_id, "Test Oracle".into(), sample_schema())
            .await;

        assert!(result.is_ok(), "registration should succeed: {result:?}");

        let oracle = result.unwrap();
        assert_eq!(oracle.user_id, user_id);
        assert_eq!(oracle.activity_id, activity_id);
        assert_eq!(oracle.name, "Test Oracle");
        assert!(oracle.is_active);
    });
}

#[test]
fn test_register_duplicate_fails() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let user_id = UserId::new();
        let activity_id = ActivityId::new();

        let first = svc
            .register(user_id, activity_id, "Oracle 1".into(), sample_schema())
            .await;
        assert!(first.is_ok());

        let second = svc
            .register(user_id, activity_id, "Oracle 2".into(), sample_schema())
            .await;
        assert!(second.is_err());
        assert!(
            matches!(&second.unwrap_err(), OracleError::AlreadyRegistered(_)),
            "expected AlreadyRegistered error"
        );
    });
}

#[test]
fn test_submit_message_to_active_oracle() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let user_id = UserId::new();
        let activity_id = ActivityId::new();

        let oracle = svc
            .register(
                user_id,
                activity_id,
                "Active Oracle".into(),
                sample_schema(),
            )
            .await
            .unwrap();

        let new_msg = NewOracleMessage {
            schema_version: "1.0".into(),
            message_type: "update".into(),
            data: json!({"event": "goal", "value": 1}),
        };

        let result = svc.submit_message(oracle.id, new_msg).await;
        assert!(
            result.is_ok(),
            "message submission should succeed: {result:?}"
        );

        let msg = result.unwrap();
        assert_eq!(msg.oracle_id, oracle.id);
        assert_eq!(msg.activity_id, activity_id);
        assert_eq!(msg.schema_version, "1.0");
        assert_eq!(msg.message_type, "update");
    });
}

#[test]
fn test_submit_message_to_inactive_oracle_fails() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let user_id = UserId::new();
        let activity_id = ActivityId::new();

        let oracle = svc
            .register(user_id, activity_id, "Oracle".into(), sample_schema())
            .await
            .unwrap();

        // Deactivate the oracle.
        svc.deactivate(oracle.id).await.unwrap();

        let new_msg = NewOracleMessage {
            schema_version: "1.0".into(),
            message_type: "update".into(),
            data: json!({"event": "goal", "value": 1}),
        };

        let result = svc.submit_message(oracle.id, new_msg).await;
        assert!(result.is_err());
        assert!(
            matches!(&result.unwrap_err(), OracleError::NotActive(_)),
            "expected NotActive error"
        );
    });
}

#[test]
fn test_submit_message_with_invalid_schema_fails() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let user_id = UserId::new();
        let activity_id = ActivityId::new();

        let oracle = svc
            .register(user_id, activity_id, "Oracle".into(), sample_schema())
            .await
            .unwrap();

        // Missing required "value" field.
        let new_msg = NewOracleMessage {
            schema_version: "1.0".into(),
            message_type: "update".into(),
            data: json!({"event": "goal"}),
        };

        let result = svc.submit_message(oracle.id, new_msg).await;
        assert!(result.is_err());
        assert!(
            matches!(&result.unwrap_err(), OracleError::SchemaValidationFailed(msg) if msg.contains("value")),
            "expected SchemaValidationFailed mentioning 'value'"
        );
    });
}

#[test]
fn test_deactivate_oracle() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let user_id = UserId::new();
        let activity_id = ActivityId::new();

        let oracle = svc
            .register(user_id, activity_id, "Oracle".into(), sample_schema())
            .await
            .unwrap();

        assert!(oracle.is_active);

        let deactivated = svc.deactivate(oracle.id).await.unwrap();
        assert!(!deactivated.is_active);

        // Verify through get_oracle as well.
        let fetched = svc.get_oracle(oracle.id).await.unwrap().unwrap();
        assert!(!fetched.is_active);
    });
}

#[test]
fn test_deactivate_nonexistent_oracle_fails() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let result = svc.deactivate(OracleId::new()).await;
        assert!(result.is_err());
        assert!(
            matches!(&result.unwrap_err(), OracleError::NotFound(_)),
            "expected NotFound error"
        );
    });
}

#[test]
fn test_get_oracle_returns_none_for_missing() {
    rt().block_on(async {
        let repo = MockOracleRepo::new();
        let svc = OracleService::new(repo);

        let result = svc.get_oracle(OracleId::new()).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    });
}
