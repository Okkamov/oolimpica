//! Integration tests for AuditService using an in-memory mock repository.

use std::sync::Arc;

use ool_audit::service::AuditService;
use ool_db::{AuditEntry, AuditFilter, AuditRepository, DbError};
use ool_domain::user::UserId;
use tokio::sync::Mutex;

// ── Mock Repository ─────────────────────────────────────────────────────────

/// In-memory append-only store that implements `AuditRepository`.
#[derive(Clone, Default)]
struct MockAuditRepo {
    entries: Arc<Mutex<Vec<AuditEntry>>>,
}

impl AuditRepository for MockAuditRepo {
    async fn append(&self, entry: &AuditEntry) -> Result<(), DbError> {
        self.entries.lock().await.push(entry.clone());
        Ok(())
    }

    async fn query(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, DbError> {
        let entries = self.entries.lock().await;
        let result = entries
            .iter()
            .filter(|e| {
                if let Some(ref actor) = filter.actor_id {
                    if e.actor_id != *actor {
                        return false;
                    }
                }
                if let Some(ref action) = filter.action {
                    if e.action != *action {
                        return false;
                    }
                }
                if let Some(ref rt) = filter.resource_type {
                    if e.resource_type != *rt {
                        return false;
                    }
                }
                if let Some(from) = filter.from {
                    if e.created_at < from {
                        return false;
                    }
                }
                if let Some(to) = filter.to {
                    if e.created_at > to {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();
        Ok(result)
    }
}

// ── Tests ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_log_action_creates_audit_entry() {
    let repo = MockAuditRepo::default();
    let svc = AuditService::new(repo.clone());

    let actor = UserId::new();
    svc.log_action(actor, "login", "session", "sess-1", None, None, None)
        .await
        .expect("log_action should succeed");

    let entries = repo.entries.lock().await;
    assert_eq!(entries.len(), 1, "exactly one entry should be appended");
}

#[tokio::test]
async fn test_log_action_captures_all_fields() {
    let repo = MockAuditRepo::default();
    let svc = AuditService::new(repo.clone());

    let actor = UserId::new();
    let details = serde_json::json!({"reason": "suspicious activity"});

    svc.log_action(
        actor,
        "ban_user",
        "user",
        "user-42",
        Some("192.168.1.1"),
        Some("device-abc"),
        Some(details.clone()),
    )
    .await
    .expect("log_action should succeed");

    let entries = repo.entries.lock().await;
    let entry = &entries[0];

    assert_eq!(entry.actor_id, actor);
    assert_eq!(entry.action, "ban_user");
    assert_eq!(entry.resource_type, "user");
    assert_eq!(entry.resource_id, "user-42");
    assert_eq!(entry.ip_address.as_deref(), Some("192.168.1.1"));
    assert_eq!(entry.device_id.as_deref(), Some("device-abc"));
    assert_eq!(entry.details, Some(details));
}

#[tokio::test]
async fn test_query_by_actor_returns_matching_entries() {
    let repo = MockAuditRepo::default();
    let svc = AuditService::new(repo.clone());

    let alice = UserId::new();
    let bob = UserId::new();

    svc.log_action(alice, "login", "session", "s1", None, None, None)
        .await
        .unwrap();
    svc.log_action(bob, "login", "session", "s2", None, None, None)
        .await
        .unwrap();
    svc.log_action(alice, "logout", "session", "s1", None, None, None)
        .await
        .unwrap();

    let filter = AuditFilter {
        actor_id: Some(alice),
        ..Default::default()
    };
    let results = svc.query(&filter).await.expect("query should succeed");

    assert_eq!(results.len(), 2, "only Alice's entries should be returned");
    assert!(results.iter().all(|e| e.actor_id == alice));
}

#[tokio::test]
async fn test_query_by_action_returns_matching_entries() {
    let repo = MockAuditRepo::default();
    let svc = AuditService::new(repo.clone());

    let actor = UserId::new();

    svc.log_action(actor, "login", "session", "s1", None, None, None)
        .await
        .unwrap();
    svc.log_action(actor, "update_profile", "user", "u1", None, None, None)
        .await
        .unwrap();
    svc.log_action(actor, "login", "session", "s2", None, None, None)
        .await
        .unwrap();

    let filter = AuditFilter {
        action: Some("login".to_string()),
        ..Default::default()
    };
    let results = svc.query(&filter).await.expect("query should succeed");

    assert_eq!(results.len(), 2, "only 'login' entries should be returned");
    assert!(results.iter().all(|e| e.action == "login"));
}

#[tokio::test]
async fn test_audit_entry_has_timestamp() {
    let repo = MockAuditRepo::default();
    let svc = AuditService::new(repo.clone());

    let before = chrono::Utc::now();

    let actor = UserId::new();
    svc.log_action(actor, "login", "session", "s1", None, None, None)
        .await
        .unwrap();

    let after = chrono::Utc::now();

    let entries = repo.entries.lock().await;
    let ts = entries[0].created_at;

    assert!(
        ts >= before && ts <= after,
        "created_at should be between the before/after timestamps"
    );
}
