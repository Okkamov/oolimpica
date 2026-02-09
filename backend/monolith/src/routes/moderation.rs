//! Route handlers for the moderation module: content reports, actions,
//! escalation, and dismissal.

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde_json::{Value, json};
use uuid::Uuid;

use ool_domain::moderation::ReportId;
use ool_moderation::error::ModerationError;
use ool_moderation::handlers::{
    DismissReportRequest, ListReportsQuery, ListReportsResponse, ReportResponse,
    SubmitReportRequest, TakeActionRequest,
};
use ool_moderation::types::{NewReport, ReportFilter};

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

/// Map a [`ModerationError`] to the appropriate HTTP status code and JSON body.
fn moderation_error(e: ModerationError) -> ApiError {
    let (status, msg) = match &e {
        ModerationError::ReportNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        ModerationError::AlreadyResolved(_) => (StatusCode::CONFLICT, e.to_string()),
        ModerationError::Unauthorized(_) => (StatusCode::FORBIDDEN, e.to_string()),
        ModerationError::InvalidAction(_) => (StatusCode::BAD_REQUEST, e.to_string()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    (status, Json(json!({"error": msg})))
}

/// Build the `/moderation` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/reports", post(submit_report).get(list_reports))
        .route("/reports/{report_id}", get(get_report))
        .route("/reports/{report_id}/action", post(take_action))
        .route("/reports/{report_id}/escalate", post(escalate))
        .route("/reports/{report_id}/dismiss", post(dismiss))
}

// ── Handlers ────────────────────────────────────────────────────────────

/// `POST /moderation/reports` — submit a new content report.
///
/// Requires authentication. The reporter is taken from the JWT token.
async fn submit_report(
    auth: AuthUser,
    State(state): State<SharedState>,
    Json(body): Json<SubmitReportRequest>,
) -> Result<(StatusCode, Json<ReportResponse>), ApiError> {
    let new_report = NewReport {
        target_type: body.target_type,
        target_id: body.target_id,
        reason: body.reason,
        description: body.description,
    };

    let report = state
        .moderation
        .submit_report(auth.user_id, new_report)
        .await
        .map_err(moderation_error)?;

    Ok((StatusCode::CREATED, Json(ReportResponse::from(report))))
}

/// `GET /moderation/reports` — list reports with optional filters.
///
/// Requires authentication. Supports filtering by status, tier, and
/// target type, with pagination via limit/offset.
async fn list_reports(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Query(q): Query<ListReportsQuery>,
) -> Result<Json<ListReportsResponse>, ApiError> {
    let filter = ReportFilter {
        status: q.status,
        tier: q.tier,
        target_type: q.target_type,
        limit: q.limit.unwrap_or(50),
        offset: q.offset.unwrap_or(0),
    };

    let reports = state
        .moderation
        .list_reports(&filter)
        .await
        .map_err(moderation_error)?;

    Ok(Json(ListReportsResponse {
        reports: reports.into_iter().map(ReportResponse::from).collect(),
    }))
}

/// `GET /moderation/reports/{report_id}` — retrieve a single report.
///
/// Requires authentication. Returns 404 if the report does not exist.
async fn get_report(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(report_id): Path<Uuid>,
) -> Result<Json<ReportResponse>, ApiError> {
    let report = state
        .moderation
        .get_report(ReportId(report_id))
        .await
        .map_err(moderation_error)?;

    Ok(Json(ReportResponse::from(report)))
}

/// `POST /moderation/reports/{report_id}/action` — take a moderation action.
///
/// Requires authentication. The moderator is taken from the JWT token.
/// Valid actions include warn, mute, remove content, suspend, ban, etc.
async fn take_action(
    auth: AuthUser,
    State(state): State<SharedState>,
    Path(report_id): Path<Uuid>,
    Json(body): Json<TakeActionRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .moderation
        .take_action(auth.user_id, ReportId(report_id), body.action, body.reason)
        .await
        .map_err(moderation_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /moderation/reports/{report_id}/escalate` — escalate a report.
///
/// Requires authentication. Moves the report to the next moderation tier.
async fn escalate(
    _auth: AuthUser,
    State(state): State<SharedState>,
    Path(report_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .moderation
        .escalate(ReportId(report_id))
        .await
        .map_err(moderation_error)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /moderation/reports/{report_id}/dismiss` — dismiss a report.
///
/// Requires authentication. The moderator is taken from the JWT token.
async fn dismiss(
    auth: AuthUser,
    State(state): State<SharedState>,
    Path(report_id): Path<Uuid>,
    Json(body): Json<DismissReportRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .moderation
        .dismiss(auth.user_id, ReportId(report_id), body.reason)
        .await
        .map_err(moderation_error)?;

    Ok(StatusCode::NO_CONTENT)
}
