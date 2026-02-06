//! Repository trait for moderation persistence.

use ool_db::DbError;
use ool_domain::moderation::{ContentReport, ReportId, ReportStatus};

use crate::types::{ModerationDecision, ReportFilter};

/// Persistence layer for content reports and moderation decisions.
pub trait ModerationRepository: Send + Sync {
    /// Persist a new content report and return the stored entity.
    fn create_report(
        &self,
        report: &ContentReport,
    ) -> impl std::future::Future<Output = Result<ContentReport, DbError>> + Send;

    /// Look up a single report by its ID.
    fn find_report_by_id(
        &self,
        id: ReportId,
    ) -> impl std::future::Future<Output = Result<Option<ContentReport>, DbError>> + Send;

    /// List reports matching the given filter criteria.
    fn list_reports(
        &self,
        filter: &ReportFilter,
    ) -> impl std::future::Future<Output = Result<Vec<ContentReport>, DbError>> + Send;

    /// Update the status of an existing report.
    fn update_status(
        &self,
        id: ReportId,
        status: ReportStatus,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;

    /// Store a moderation decision (the audit trail of an action).
    fn store_decision(
        &self,
        decision: &ModerationDecision,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}
