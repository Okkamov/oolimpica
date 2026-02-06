//! HTTP Data Transfer Objects for the moderation API.
//!
//! These DTOs decouple the wire format from internal domain types so the
//! HTTP contract can evolve independently.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use ool_domain::moderation::{
    ContentReport, ModerationAction, ModerationTier, ReportId, ReportStatus,
};
use ool_domain::user::UserId;

/// Request body for submitting a new content report.
#[derive(Debug, Deserialize)]
pub struct SubmitReportRequest {
    /// The type of content being reported.
    pub target_type: String,
    /// The identifier of the reported content.
    pub target_id: Uuid,
    /// The reason for reporting.
    pub reason: String,
    /// Optional additional context.
    pub description: Option<String>,
}

/// Request body for taking a moderation action on a report.
#[derive(Debug, Deserialize)]
pub struct TakeActionRequest {
    /// The enforcement action to take.
    pub action: ModerationAction,
    /// Justification for the action.
    pub reason: String,
}

/// Request body for dismissing a report.
#[derive(Debug, Deserialize)]
pub struct DismissReportRequest {
    /// Justification for the dismissal.
    pub reason: String,
}

/// Query parameters for listing reports.
#[derive(Debug, Deserialize)]
pub struct ListReportsQuery {
    /// Filter by report status.
    pub status: Option<ReportStatus>,
    /// Filter by moderation tier.
    pub tier: Option<ModerationTier>,
    /// Filter by target content type.
    pub target_type: Option<String>,
    /// Maximum number of results (defaults to 50).
    pub limit: Option<u32>,
    /// Pagination offset (defaults to 0).
    pub offset: Option<u32>,
}

/// Response body representing a single content report.
#[derive(Debug, Serialize)]
pub struct ReportResponse {
    /// Report identifier.
    pub id: ReportId,
    /// Who submitted the report.
    pub reporter_id: UserId,
    /// Type of reported content.
    pub target_type: String,
    /// Identifier of the reported content.
    pub target_id: Uuid,
    /// Report reason.
    pub reason: String,
    /// Optional description.
    pub description: Option<String>,
    /// Current moderation tier.
    pub tier: ModerationTier,
    /// Current report status.
    pub status: ReportStatus,
    /// When the report was created.
    pub created_at: DateTime<Utc>,
    /// When the report was resolved (if applicable).
    pub resolved_at: Option<DateTime<Utc>>,
}

impl From<ContentReport> for ReportResponse {
    fn from(r: ContentReport) -> Self {
        Self {
            id: r.id,
            reporter_id: r.reporter_id,
            target_type: r.target_type,
            target_id: r.target_id,
            reason: r.reason,
            description: r.description,
            tier: r.tier,
            status: r.status,
            created_at: r.created_at,
            resolved_at: r.resolved_at,
        }
    }
}

/// Response body for a paginated list of reports.
#[derive(Debug, Serialize)]
pub struct ListReportsResponse {
    /// The matching reports.
    pub reports: Vec<ReportResponse>,
}
