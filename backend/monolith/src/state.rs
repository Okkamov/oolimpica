//! Application state shared across all axum handlers via `State<SharedState>`.
//!
//! Contains all module services parameterized with their concrete PostgreSQL
//! repository implementations. Wrapped in `Arc` for cheap cloning per request.

use std::sync::Arc;

use ool_auth::PgUserRepository;
use ool_auth::jwt::JwtConfig;
use ool_auth::service::AuthService;

use ool_activity::pg_repository::PgActivityRepository;
use ool_activity::service::ActivityService;

use ool_tracking::pg_repository::PgTrackingRepository;
use ool_tracking::service::TrackingService;

use ool_scoring::pg_repository::PgScoreRepository;
use ool_scoring::service::ScoringService;

use ool_oracle::pg_repository::PgOracleRepository;
use ool_oracle::service::OracleService;

use ool_social::pg_repository::{PgCommunityRepository, PgGroupRepository};
use ool_social::{CommunityService, GroupService};

use ool_feed::pg_repository::PgFeedRepository;
use ool_feed::service::FeedService;

use ool_forum::pg_repository::PgForumRepository;
use ool_forum::service::ForumService;

use ool_messaging::pg_repository::PgMessagingRepository;
use ool_messaging::service::MessagingService;

use ool_media::pg_repository::PgMediaRepository;
use ool_media::service::MediaService;

use ool_maps::pg_repository::PgMapsRepository;
use ool_maps::service::MapsService;

use ool_moderation::pg_repository::PgModerationRepository;
use ool_moderation::service::ModerationService;

use ool_notification::pg_repository::PgNotificationRepository;
use ool_notification::service::NotificationService;

use ool_support::pg_repository::PgSupportRepository;
use ool_support::service::SupportService;

use ool_audit::pg_repository::PgAuditRepository;
use ool_audit::service::AuditService;

use ool_db::DbPool;

/// Type alias for the shared application state.
pub type SharedState = Arc<AppState>;

/// Central application state holding all module services.
///
/// Constructed once at startup and shared across all request handlers
/// via `axum::extract::State<SharedState>`.
pub struct AppState {
    /// Authentication service (register, login, refresh).
    pub auth: AuthService<PgUserRepository>,
    /// JWT configuration for token verification in extractors.
    pub jwt_config: JwtConfig,
    /// Activity definition and instance management.
    pub activity: ActivityService<PgActivityRepository>,
    /// GPS tracking sessions and point ingestion.
    pub tracking: TrackingService<PgTrackingRepository>,
    /// Score computation and leaderboards.
    pub scoring: ScoringService<PgScoreRepository>,
    /// Oracle registration and message submission.
    pub oracle: OracleService<PgOracleRepository>,
    /// Community CRUD and membership.
    pub community: CommunityService<PgCommunityRepository>,
    /// Group hierarchy management.
    pub group: GroupService<PgGroupRepository>,
    /// Activity feed.
    pub feed: FeedService<PgFeedRepository>,
    /// Forum threads and posts.
    pub forum: ForumService<PgForumRepository>,
    /// Direct and group messaging.
    pub messaging: MessagingService<PgMessagingRepository>,
    /// Media asset lifecycle.
    pub media: MediaService<PgMediaRepository>,
    /// Routes, POIs, geofencing.
    pub maps: MapsService<PgMapsRepository>,
    /// Content moderation and reports.
    pub moderation: ModerationService<PgModerationRepository>,
    /// Push/email/in-app notifications.
    pub notification: NotificationService<PgNotificationRepository>,
    /// Support ticket system.
    pub support: SupportService<PgSupportRepository>,
    /// Append-only audit log.
    pub audit: AuditService<PgAuditRepository>,
}

impl AppState {
    /// Build the full application state from a database pool and JWT config.
    pub fn new(pool: DbPool, jwt_config: JwtConfig) -> Self {
        // Some repositories take sqlx::PgPool, others take DbPool.
        // DbPool derefs to PgPool; clone inner for those needing raw PgPool.
        let pg = pool.inner().clone();

        Self {
            auth: AuthService::new(PgUserRepository::new(pg.clone()), jwt_config.clone()),
            jwt_config,
            activity: ActivityService::new(PgActivityRepository::new(pool.clone())),
            tracking: TrackingService::new(PgTrackingRepository::new(pool.clone())),
            scoring: ScoringService::new(PgScoreRepository::new(pool.clone())),
            oracle: OracleService::new(PgOracleRepository::new(pool.clone())),
            community: CommunityService::new(PgCommunityRepository::new(pg.clone())),
            group: GroupService::new(PgGroupRepository::new(pg.clone())),
            feed: FeedService::new(PgFeedRepository::new(pg.clone())),
            forum: ForumService::new(PgForumRepository::new(pg.clone())),
            messaging: MessagingService::new(PgMessagingRepository::new(pool.clone())),
            media: MediaService::new(PgMediaRepository::new(pool.clone())),
            maps: MapsService::new(PgMapsRepository::new(pool.clone())),
            moderation: ModerationService::new(PgModerationRepository::new(pool.clone())),
            notification: NotificationService::new(PgNotificationRepository::new(pool.clone())),
            support: SupportService::new(PgSupportRepository::new(pool.clone())),
            audit: AuditService::new(PgAuditRepository::new(pg)),
        }
    }
}
