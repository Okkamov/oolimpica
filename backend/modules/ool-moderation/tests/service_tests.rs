//! Integration tests for [`ModerationService`].
//!
//! Uses an in-memory mock repository backed by `Arc<Mutex<…>>` to verify
//! the service logic without a real database.

use std::sync::{Arc, Mutex};

use ool_db::DbError;
use ool_domain::moderation::{
    ContentReport, ModerationAction, ModerationTier, ReportId, ReportStatus,
};
use ool_domain::user::UserId;
use uuid::Uuid;

use ool_moderation::error::ModerationError;
use ool_moderation::repository::ModerationRepository;
use ool_moderation::service::ModerationService;
use ool_moderation::types::{ModerationDecision, NewReport, ReportFilter};

// ── Mock Repository ─────────────────────────────────────────────────────

/// In-memory store for content reports and moderation decisions.
#[derive(Clone, Default)]
struct MockRepo {
    reports: Arc<Mutex<Vec<ContentReport>>>,
    decisions: Arc<Mutex<Vec<ModerationDecision>>>,
}

impl ModerationRepository for MockRepo {
    fn create_report(
        &self,
        report: &ContentReport,
    ) -> impl std::future::Future<Output = Result<ContentReport, DbError>> + Send {
        let reports = self.reports.clone();
        let report = report.clone();
        async move {
            reports.lock().unwrap().push(report.clone());
            Ok(report)
        }
    }

    fn find_report_by_id(
        &self,
        id: ReportId,
    ) -> impl std::future::Future<Output = Result<Option<ContentReport>, DbError>> + Send {
        let reports = self.reports.clone();
        async move {
            let reports = reports.lock().unwrap();
            Ok(reports.iter().find(|r| r.id == id).cloned())
        }
    }

    fn list_reports(
        &self,
        filter: &ReportFilter,
    ) -> impl std::future::Future<Output = Result<Vec<ContentReport>, DbError>> + Send {
        let reports = self.reports.clone();
        let filter_status = filter.status;
        let filter_tier = filter.tier;
        let filter_target_type = filter.target_type.clone();
        let limit = filter.limit;
        let offset = filter.offset;
        async move {
            let reports = reports.lock().unwrap();
            let result: Vec<_> = reports
                .iter()
                .filter(|r| filter_status.map_or(true, |s| r.status == s))
                .filter(|r| filter_tier.map_or(true, |t| r.tier == t))
                .filter(|r| {
                    filter_target_type
                        .as_ref()
                        .map_or(true, |t| &r.target_type == t)
                })
                .skip(offset as usize)
                .take(limit as usize)
                .cloned()
                .collect();
            Ok(result)
        }
    }

    fn update_status(
        &self,
        id: ReportId,
        status: ReportStatus,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send {
        let reports = self.reports.clone();
        async move {
            let mut reports = reports.lock().unwrap();
            if let Some(report) = reports.iter_mut().find(|r| r.id == id) {
                report.status = status;
                Ok(())
            } else {
                Err(DbError::NotFound(format!("report {id}")))
            }
        }
    }

    fn store_decision(
        &self,
        decision: &ModerationDecision,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send {
        let decisions = self.decisions.clone();
        let decision = decision.clone();
        async move {
            decisions.lock().unwrap().push(decision);
            Ok(())
        }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// Build a service backed by a fresh mock repository.
fn make_service() -> ModerationService<MockRepo> {
    ModerationService::new(MockRepo::default())
}

/// Build a default [`NewReport`] for tests.
fn sample_new_report() -> NewReport {
    NewReport {
        target_type: "post".into(),
        target_id: Uuid::now_v7(),
        reason: "spam".into(),
        description: Some("This is clearly spam content.".into()),
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn submit_report() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let reporter = UserId::new();

        let report = service
            .submit_report(reporter, sample_new_report())
            .await
            .expect("submit_report should succeed");

        assert_eq!(report.status, ReportStatus::Open);
        assert_eq!(report.tier, ModerationTier::Community);
        assert_eq!(report.reporter_id, reporter);
        assert_eq!(report.target_type, "post");
        assert!(report.resolved_at.is_none());
    });
}

#[test]
fn take_action_on_open_report() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let reporter = UserId::new();
        let moderator = UserId::new();

        let report = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();

        service
            .take_action(
                moderator,
                report.id,
                ModerationAction::Warn,
                "First warning issued".into(),
            )
            .await
            .expect("take_action should succeed on an open report");

        let updated = service.get_report(report.id).await.unwrap();
        assert_eq!(updated.status, ReportStatus::Resolved);
    });
}

#[test]
fn cannot_act_on_resolved_report() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let reporter = UserId::new();
        let moderator = UserId::new();

        let report = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();

        // Resolve the report first.
        service
            .take_action(
                moderator,
                report.id,
                ModerationAction::RemoveContent,
                "Content removed".into(),
            )
            .await
            .unwrap();

        // Attempting a second action must fail.
        let err = service
            .take_action(
                moderator,
                report.id,
                ModerationAction::Warn,
                "Second action".into(),
            )
            .await
            .expect_err("should not be able to act on a resolved report");

        assert!(
            matches!(err, ModerationError::AlreadyResolved(_)),
            "expected AlreadyResolved, got: {err:?}",
        );
    });
}

#[test]
fn escalate_report() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let reporter = UserId::new();

        let report = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();

        service
            .escalate(report.id)
            .await
            .expect("escalate should succeed on an open report");

        let updated = service.get_report(report.id).await.unwrap();
        assert_eq!(updated.status, ReportStatus::Escalated);
    });
}

#[test]
fn dismiss_report() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let reporter = UserId::new();
        let moderator = UserId::new();

        let report = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();

        service
            .dismiss(moderator, report.id, "Not a violation".into())
            .await
            .expect("dismiss should succeed on an open report");

        let updated = service.get_report(report.id).await.unwrap();
        assert_eq!(updated.status, ReportStatus::Dismissed);
    });
}

#[test]
fn list_reports_with_filter() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let service = make_service();
        let reporter = UserId::new();
        let moderator = UserId::new();

        // Submit three reports.
        let r1 = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();
        let _r2 = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();
        let _r3 = service
            .submit_report(reporter, sample_new_report())
            .await
            .unwrap();

        // Resolve the first report.
        service
            .take_action(
                moderator,
                r1.id,
                ModerationAction::Warn,
                "warned".into(),
            )
            .await
            .unwrap();

        // Filter for open reports only.
        let open_reports = service
            .list_reports(&ReportFilter {
                status: Some(ReportStatus::Open),
                ..ReportFilter::default()
            })
            .await
            .unwrap();

        assert_eq!(open_reports.len(), 2, "expected 2 open reports");

        // Filter for resolved reports only.
        let resolved_reports = service
            .list_reports(&ReportFilter {
                status: Some(ReportStatus::Resolved),
                ..ReportFilter::default()
            })
            .await
            .unwrap();

        assert_eq!(resolved_reports.len(), 1, "expected 1 resolved report");
        assert_eq!(resolved_reports[0].id, r1.id);
    });
}
