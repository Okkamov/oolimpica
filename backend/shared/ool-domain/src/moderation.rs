//! Moderation and content reporting domain types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::user::UserId;

/// Strongly-typed content report identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReportId(pub Uuid);

impl ReportId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }
}

impl Default for ReportId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ReportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Moderation tier (escalation level).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModerationTier {
    /// Community-level moderation (owners/moderators).
    Community,
    /// Platform-level moderation (platform moderators + AI).
    Platform,
    /// Technical support (engineers, compliance).
    TechSupport,
}

/// Status of a moderation report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Open,
    UnderReview,
    Resolved,
    Escalated,
    Dismissed,
}

/// A content report submitted by a user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentReport {
    pub id: ReportId,
    pub reporter_id: UserId,
    pub target_type: String,
    pub target_id: Uuid,
    pub reason: String,
    pub description: Option<String>,
    pub tier: ModerationTier,
    pub status: ReportStatus,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

/// An action taken by a moderator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModerationAction {
    Warn,
    MuteTemporary,
    MutePermanent,
    RemoveContent,
    SuspendUser,
    BanUser,
    Dismiss,
    Escalate,
}
