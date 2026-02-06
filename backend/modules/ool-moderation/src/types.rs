//! Additional moderation types beyond those defined in `ool-domain`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use ool_domain::moderation::{ModerationAction, ModerationTier, ReportId, ReportStatus};
use ool_domain::user::UserId;

/// A decision made by a moderator on a content report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModerationDecision {
    /// The report this decision applies to.
    pub report_id: ReportId,
    /// The moderator who made the decision.
    pub moderator_id: UserId,
    /// The enforcement action taken.
    pub action: ModerationAction,
    /// Human-readable justification for the decision.
    pub reason: String,
    /// Timestamp when the decision was recorded.
    pub decided_at: DateTime<Utc>,
}

/// Filters for querying the moderation report queue.
#[derive(Debug, Clone)]
pub struct ReportFilter {
    /// Filter by report status.
    pub status: Option<ReportStatus>,
    /// Filter by moderation tier.
    pub tier: Option<ModerationTier>,
    /// Filter by target content type (e.g. `"post"`, `"comment"`).
    pub target_type: Option<String>,
    /// Maximum number of results to return.
    pub limit: u32,
    /// Number of results to skip (for pagination).
    pub offset: u32,
}

impl Default for ReportFilter {
    fn default() -> Self {
        Self {
            status: None,
            tier: None,
            target_type: None,
            limit: 50,
            offset: 0,
        }
    }
}

/// Data required to submit a new content report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewReport {
    /// The type of content being reported (e.g. `"post"`, `"comment"`, `"user"`).
    pub target_type: String,
    /// The unique identifier of the reported content.
    pub target_id: Uuid,
    /// The reason for the report.
    pub reason: String,
    /// Optional free-text description with additional context.
    pub description: Option<String>,
}
