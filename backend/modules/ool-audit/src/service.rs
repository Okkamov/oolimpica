//! Core audit service — append-only logging of privileged actions.

use ool_db::{AuditEntry, AuditFilter, AuditRepository};
use ool_domain::user::UserId;

use crate::error::AuditError;

/// Service for recording and querying audit log entries.
///
/// All entries are append-only: once written they cannot be modified or deleted.
pub struct AuditService<R: AuditRepository> {
    repo: R,
}

impl<R: AuditRepository> AuditService<R> {
    /// Create a new `AuditService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Append an audit entry. This is the primary API.
    #[allow(clippy::too_many_arguments)]
    pub async fn log_action(
        &self,
        actor_id: UserId,
        action: &str,
        resource_type: &str,
        resource_id: &str,
        ip_address: Option<&str>,
        device_id: Option<&str>,
        details: Option<serde_json::Value>,
    ) -> Result<(), AuditError> {
        let entry = AuditEntry {
            id: uuid::Uuid::now_v7(),
            actor_id,
            action: action.to_string(),
            resource_type: resource_type.to_string(),
            resource_id: resource_id.to_string(),
            ip_address: ip_address.map(String::from),
            device_id: device_id.map(String::from),
            details,
            created_at: chrono::Utc::now(),
        };
        self.repo
            .append(&entry)
            .await
            .map_err(|e| AuditError::AppendFailed(e.to_string()))
    }

    /// Query audit entries with filters.
    pub async fn query(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, AuditError> {
        self.repo
            .query(filter)
            .await
            .map_err(|e| AuditError::QueryFailed(e.to_string()))
    }
}
