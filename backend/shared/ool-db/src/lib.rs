//! Database abstractions, repository traits, and connection pooling.
//!
//! This crate provides:
//! - Repository trait definitions for every module
//! - A `DbPool` wrapper around `sqlx::PgPool`
//! - Database error types
//! - Migration utilities
//!
//! Implementations of repository traits live in their respective module crates.

use chrono::{DateTime, Utc};
use ool_domain::*;

pub mod error;
pub mod pool;

pub use error::DbError;
pub use pool::DbPool;

// ── Repository Traits ────────────────────────────────────────────────────

/// Repository for user/auth data.
pub trait UserRepository: Send + Sync {
    fn create_user(
        &self,
        new_user: &NewUser,
    ) -> impl std::future::Future<Output = Result<User, DbError>> + Send;
    fn find_by_id(
        &self,
        id: UserId,
    ) -> impl std::future::Future<Output = Result<Option<User>, DbError>> + Send;
    fn find_by_email(
        &self,
        email: &str,
    ) -> impl std::future::Future<Output = Result<Option<User>, DbError>> + Send;
    fn get_password_hash_by_email(
        &self,
        email: &str,
    ) -> impl std::future::Future<Output = Result<Option<String>, DbError>> + Send;
    fn create_refresh_session(
        &self,
        session_id: uuid::Uuid,
        user_id: UserId,
        refresh_token_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn get_active_refresh_token_hash(
        &self,
        session_id: uuid::Uuid,
        user_id: UserId,
        now: DateTime<Utc>,
    ) -> impl std::future::Future<Output = Result<Option<String>, DbError>> + Send;
    fn revoke_refresh_session(
        &self,
        session_id: uuid::Uuid,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn update_user(
        &self,
        user: &User,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn set_email_verified(
        &self,
        id: UserId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn set_totp_enabled(
        &self,
        id: UserId,
        enabled: bool,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}

/// Repository for activity definitions and instances.
pub trait ActivityRepository: Send + Sync {
    fn create_definition(
        &self,
        author_id: UserId,
        new: &NewActivityDefinition,
    ) -> impl std::future::Future<Output = Result<ActivityDefinition, DbError>> + Send;
    fn find_definition_by_id(
        &self,
        id: ActivityId,
    ) -> impl std::future::Future<Output = Result<Option<ActivityDefinition>, DbError>> + Send;
    fn list_definitions(
        &self,
        filter: &ActivityFilter,
    ) -> impl std::future::Future<Output = Result<Vec<ActivityDefinition>, DbError>> + Send;
    fn update_definition_state(
        &self,
        id: ActivityId,
        state: ActivityDefinitionState,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn create_instance(
        &self,
        definition_id: ActivityId,
    ) -> impl std::future::Future<Output = Result<ActivityInstance, DbError>> + Send;
    fn find_instance_by_id(
        &self,
        id: ActivityInstanceId,
    ) -> impl std::future::Future<Output = Result<Option<ActivityInstance>, DbError>> + Send;
    fn update_instance_state(
        &self,
        id: ActivityInstanceId,
        state: ActivityState,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}

/// Filter for listing activities.
#[derive(Debug, Clone, Default)]
pub struct ActivityFilter {
    pub sport_id: Option<SportId>,
    pub activity_type: Option<ActivityType>,
    pub state: Option<ActivityDefinitionState>,
    pub author_id: Option<UserId>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Repository for tracking data.
pub trait TrackingRepository: Send + Sync {
    fn create_session(
        &self,
        session: &TrackingSession,
    ) -> impl std::future::Future<Output = Result<TrackingSession, DbError>> + Send;
    fn insert_points(
        &self,
        points: &[TrackingPoint],
    ) -> impl std::future::Future<Output = Result<u64, DbError>> + Send;
    fn find_session_by_id(
        &self,
        id: TrackingSessionId,
    ) -> impl std::future::Future<Output = Result<Option<TrackingSession>, DbError>> + Send;
    fn find_points_by_session(
        &self,
        id: TrackingSessionId,
    ) -> impl std::future::Future<Output = Result<Vec<TrackingPoint>, DbError>> + Send;
    fn find_completed_sessions_by_activity_instance(
        &self,
        activity_instance_id: ActivityInstanceId,
    ) -> impl std::future::Future<Output = Result<Vec<TrackingSession>, DbError>> + Send;
    fn complete_session(
        &self,
        id: TrackingSessionId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}

/// Repository for oracle registrations and messages.
pub trait OracleRepository: Send + Sync {
    fn register_oracle(
        &self,
        registration: &OracleRegistration,
    ) -> impl std::future::Future<Output = Result<OracleRegistration, DbError>> + Send;
    fn find_oracle_by_id(
        &self,
        id: OracleId,
    ) -> impl std::future::Future<Output = Result<Option<OracleRegistration>, DbError>> + Send;
    fn find_oracle_for_activity(
        &self,
        user_id: UserId,
        activity_id: ActivityId,
    ) -> impl std::future::Future<Output = Result<Option<OracleRegistration>, DbError>> + Send;
    fn store_message(
        &self,
        message: &OracleMessage,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}

/// Repository for community data.
pub trait CommunityRepository: Send + Sync {
    fn create_community(
        &self,
        owner_id: UserId,
        new: &NewCommunity,
    ) -> impl std::future::Future<Output = Result<Community, DbError>> + Send;
    fn find_by_id(
        &self,
        id: CommunityId,
    ) -> impl std::future::Future<Output = Result<Option<Community>, DbError>> + Send;
    fn add_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn remove_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}

/// Repository for group hierarchy.
pub trait GroupRepository: Send + Sync {
    fn create_group(
        &self,
        owner_id: UserId,
        new: &NewGroup,
    ) -> impl std::future::Future<Output = Result<Group, DbError>> + Send;
    fn find_by_id(
        &self,
        id: GroupId,
    ) -> impl std::future::Future<Output = Result<Option<Group>, DbError>> + Send;
    fn add_child(
        &self,
        parent_id: GroupId,
        child_id: uuid::Uuid,
        child_type: GroupChildType,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn remove_child(
        &self,
        parent_id: GroupId,
        child_id: uuid::Uuid,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn get_ancestors(
        &self,
        id: uuid::Uuid,
    ) -> impl std::future::Future<Output = Result<Vec<GroupId>, DbError>> + Send;
    fn get_descendants(
        &self,
        id: GroupId,
    ) -> impl std::future::Future<Output = Result<Vec<uuid::Uuid>, DbError>> + Send;
    fn check_cycle(
        &self,
        parent_id: GroupId,
        child_id: uuid::Uuid,
    ) -> impl std::future::Future<Output = Result<bool, DbError>> + Send;
}

/// Repository for audit log entries (append-only).
pub trait AuditRepository: Send + Sync {
    fn append(
        &self,
        entry: &AuditEntry,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn query(
        &self,
        filter: &AuditFilter,
    ) -> impl std::future::Future<Output = Result<Vec<AuditEntry>, DbError>> + Send;
}

/// An audit log entry.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AuditEntry {
    pub id: uuid::Uuid,
    pub actor_id: UserId,
    pub action: String,
    pub resource_type: String,
    pub resource_id: String,
    pub ip_address: Option<String>,
    pub device_id: Option<String>,
    pub details: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// Filter for querying audit log.
#[derive(Debug, Clone, Default)]
pub struct AuditFilter {
    pub actor_id: Option<UserId>,
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Repository for scoring data.
pub trait ScoreRepository: Send + Sync {
    fn upsert_score(
        &self,
        score: &Score,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
    fn get_leaderboard(
        &self,
        instance_id: ActivityInstanceId,
        rank_order: activity::RankOrder,
        limit: u32,
    ) -> impl std::future::Future<Output = Result<Vec<LeaderboardEntry>, DbError>> + Send;
}
