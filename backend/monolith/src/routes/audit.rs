//! Route handler for the audit module: query the append-only audit log.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use ool_audit::error::AuditError;
use ool_db::AuditFilter;
use ool_domain::user::UserId;

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

#[allow(dead_code)]
fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

/// Map an [`AuditError`] to the appropriate HTTP status code and JSON body.
fn audit_error(e: AuditError) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

// ── DTOs (inline, no module-level handler crate) ────────────────────────

/// Query parameters for searching the audit log.
#[derive(Debug, Deserialize)]
struct AuditQuery {
    /// Filter by the actor who performed the action.
    actor_id: Option<Uuid>,
    /// Filter by action name (e.g., "login", "delete_user").
    action: Option<String>,
    /// Filter by resource type (e.g., "user", "ticket").
    resource_type: Option<String>,
    /// Only return entries created on or after this timestamp.
    from: Option<DateTime<Utc>>,
    /// Only return entries created on or before this timestamp.
    to: Option<DateTime<Utc>>,
    /// Maximum number of entries to return.
    limit: Option<i64>,
    /// Number of entries to skip (for pagination).
    offset: Option<i64>,
}

/// Response body for a single audit log entry.
#[derive(Debug, Serialize)]
struct AuditEntryResponse {
    /// Entry identifier.
    id: Uuid,
    /// The actor who performed the action.
    actor_id: Uuid,
    /// The action that was performed.
    action: String,
    /// The type of resource affected.
    resource_type: String,
    /// The identifier of the affected resource.
    resource_id: String,
    /// Optional structured details about the action.
    details: Option<Value>,
    /// When the action was recorded.
    created_at: DateTime<Utc>,
}

/// Build the `/audit` router.
pub fn router() -> Router<SharedState> {
    Router::new().route("/logs", get(query_audit_log))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `GET /audit/logs` — query the audit log with optional filters.
///
/// Requires authentication. Supports filtering by actor, action,
/// resource type, and time range, with pagination via limit/offset.
async fn query_audit_log(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Vec<AuditEntryResponse>>, ApiError> {
    let filter = AuditFilter {
        actor_id: q.actor_id.map(UserId),
        action: q.action,
        resource_type: q.resource_type,
        from: q.from,
        to: q.to,
        limit: q.limit,
        offset: q.offset,
    };

    let entries = state.audit.query(&filter).await.map_err(audit_error)?;

    let response: Vec<AuditEntryResponse> = entries
        .into_iter()
        .map(|e| AuditEntryResponse {
            id: e.id,
            actor_id: e.actor_id.0,
            action: e.action,
            resource_type: e.resource_type,
            resource_id: e.resource_id,
            details: e.details,
            created_at: e.created_at,
        })
        .collect();

    Ok(Json(response))
}
