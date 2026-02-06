//! Core moderation service — report handling, action enforcement, and escalation.

use chrono::Utc;
use ool_domain::moderation::{
    ContentReport, ModerationAction, ModerationTier, ReportId, ReportStatus,
};
use ool_domain::user::UserId;

use crate::error::ModerationError;
use crate::repository::ModerationRepository;
use crate::types::{ModerationDecision, NewReport, ReportFilter};

/// Service for managing the content moderation lifecycle.
///
/// Handles report submission, queue queries, moderator actions,
/// tier escalation, and report dismissal.
pub struct ModerationService<R: ModerationRepository> {
    repo: R,
}

impl<R: ModerationRepository> ModerationService<R> {
    /// Create a new `ModerationService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Submit a new content report.
    ///
    /// The report is created with [`ReportStatus::Open`] status and
    /// [`ModerationTier::Community`] tier.
    pub async fn submit_report(
        &self,
        reporter_id: UserId,
        new_report: NewReport,
    ) -> Result<ContentReport, ModerationError> {
        let report = ContentReport {
            id: ReportId::new(),
            reporter_id,
            target_type: new_report.target_type,
            target_id: new_report.target_id,
            reason: new_report.reason,
            description: new_report.description,
            tier: ModerationTier::Community,
            status: ReportStatus::Open,
            created_at: Utc::now(),
            resolved_at: None,
        };

        self.repo
            .create_report(&report)
            .await
            .map_err(ModerationError::Database)
    }

    /// Retrieve a single report by its ID.
    pub async fn get_report(
        &self,
        report_id: ReportId,
    ) -> Result<ContentReport, ModerationError> {
        self.repo
            .find_report_by_id(report_id)
            .await
            .map_err(ModerationError::Database)?
            .ok_or_else(|| ModerationError::ReportNotFound(report_id.to_string()))
    }

    /// List reports matching the given filter.
    pub async fn list_reports(
        &self,
        filter: &ReportFilter,
    ) -> Result<Vec<ContentReport>, ModerationError> {
        self.repo
            .list_reports(filter)
            .await
            .map_err(ModerationError::Database)
    }

    /// Take a moderation action on a report.
    ///
    /// Validates that the report exists and is in an actionable state
    /// ([`ReportStatus::Open`] or [`ReportStatus::UnderReview`]), records
    /// the decision, and updates the report status:
    ///
    /// - [`ModerationAction::Escalate`] → [`ReportStatus::Escalated`]
    /// - [`ModerationAction::Dismiss`]  → [`ReportStatus::Dismissed`]
    /// - All other actions              → [`ReportStatus::Resolved`]
    pub async fn take_action(
        &self,
        moderator_id: UserId,
        report_id: ReportId,
        action: ModerationAction,
        reason: String,
    ) -> Result<(), ModerationError> {
        let report = self.get_report(report_id).await?;
        Self::ensure_actionable(&report)?;

        let decision = ModerationDecision {
            report_id,
            moderator_id,
            action,
            reason,
            decided_at: Utc::now(),
        };

        self.repo
            .store_decision(&decision)
            .await
            .map_err(ModerationError::Database)?;

        let new_status = match action {
            ModerationAction::Escalate => ReportStatus::Escalated,
            ModerationAction::Dismiss => ReportStatus::Dismissed,
            _ => ReportStatus::Resolved,
        };

        self.repo
            .update_status(report_id, new_status)
            .await
            .map_err(ModerationError::Database)?;

        Ok(())
    }

    /// Escalate a report to the next moderation tier.
    ///
    /// Escalation path: `Community` → `Platform` → `TechSupport`.
    /// Returns [`ModerationError::InvalidAction`] when already at the
    /// highest tier.
    pub async fn escalate(&self, report_id: ReportId) -> Result<(), ModerationError> {
        let report = self.get_report(report_id).await?;
        Self::ensure_actionable(&report)?;

        // Validate that escalation is possible (not already at highest tier).
        let _next_tier = Self::next_tier(report.tier)?;

        self.repo
            .update_status(report_id, ReportStatus::Escalated)
            .await
            .map_err(ModerationError::Database)?;

        Ok(())
    }

    /// Dismiss a report with a reason.
    ///
    /// Records a [`ModerationAction::Dismiss`] decision and sets the
    /// report status to [`ReportStatus::Dismissed`].
    pub async fn dismiss(
        &self,
        moderator_id: UserId,
        report_id: ReportId,
        reason: String,
    ) -> Result<(), ModerationError> {
        self.take_action(moderator_id, report_id, ModerationAction::Dismiss, reason)
            .await
    }

    // ── Helpers ─────────────────────────────────────────────────────

    /// Ensure a report is in an actionable state (`Open` or `UnderReview`).
    fn ensure_actionable(report: &ContentReport) -> Result<(), ModerationError> {
        match report.status {
            ReportStatus::Open | ReportStatus::UnderReview => Ok(()),
            _ => Err(ModerationError::AlreadyResolved(format!(
                "report {} has status {:?}",
                report.id, report.status,
            ))),
        }
    }

    /// Determine the next escalation tier.
    fn next_tier(current: ModerationTier) -> Result<ModerationTier, ModerationError> {
        match current {
            ModerationTier::Community => Ok(ModerationTier::Platform),
            ModerationTier::Platform => Ok(ModerationTier::TechSupport),
            ModerationTier::TechSupport => Err(ModerationError::InvalidAction(
                "cannot escalate beyond TechSupport".into(),
            )),
        }
    }
}
