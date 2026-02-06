//! Domain event definitions and event bus abstraction.
//!
//! All data entering the system is modeled as append-only event streams.
//! Authoritative state is derived by replaying the event log deterministically.
//!
//! This crate defines:
//! - `DomainEvent` enum (all events across all modules)
//! - `EventEnvelope` (metadata wrapper around events)
//! - `EventBus` trait (publish/subscribe abstraction)

use chrono::{DateTime, Utc};
use ool_domain::{
    ActivityId, ActivityInstanceId, ActivityState, CommunityId, GroupId, ModerationAction,
    OracleId, ReportId, TrackingSessionId, UserId,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An envelope that wraps every domain event with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    /// Unique event ID (UUIDv7, time-ordered).
    pub id: Uuid,
    /// When the event occurred.
    pub timestamp: DateTime<Utc>,
    /// Causation ID — the event or command that caused this event.
    pub causation_id: Option<Uuid>,
    /// Correlation ID — groups related events in a business flow.
    pub correlation_id: Option<Uuid>,
    /// The domain event payload.
    pub event: DomainEvent,
}

impl EventEnvelope {
    /// Create a new event envelope with auto-generated ID and timestamp.
    pub fn new(event: DomainEvent) -> Self {
        Self {
            id: Uuid::now_v7(),
            timestamp: Utc::now(),
            causation_id: None,
            correlation_id: None,
            event,
        }
    }

    /// Create with causation and correlation context.
    pub fn with_context(
        event: DomainEvent,
        causation_id: Uuid,
        correlation_id: Uuid,
    ) -> Self {
        Self {
            id: Uuid::now_v7(),
            timestamp: Utc::now(),
            causation_id: Some(causation_id),
            correlation_id: Some(correlation_id),
            event,
        }
    }
}

/// All domain events across the Oolimpica platform.
///
/// Events are the authoritative record of state changes. Each variant
/// carries the minimum data needed to reconstruct the state change.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DomainEvent {
    // ── Auth events ──────────────────────────────────────────────
    /// A new user has registered.
    UserRegistered {
        user_id: UserId,
        email: String,
    },
    /// A user's email was verified.
    EmailVerified {
        user_id: UserId,
    },
    /// A user logged in successfully.
    UserLoggedIn {
        user_id: UserId,
        device_id: String,
    },
    /// A login attempt failed.
    LoginFailed {
        email: String,
        reason: String,
    },
    /// TOTP was enabled for a user.
    TotpEnabled {
        user_id: UserId,
    },

    // ── Activity events ──────────────────────────────────────────
    /// An activity definition was created.
    ActivityCreated {
        activity_id: ActivityId,
        author_id: UserId,
        name: String,
    },
    /// An activity definition was published.
    ActivityPublished {
        activity_id: ActivityId,
    },
    /// An activity instance state changed.
    ActivityStateChanged {
        instance_id: ActivityInstanceId,
        from_state: ActivityState,
        to_state: ActivityState,
    },
    /// A participant joined an activity instance.
    ParticipantJoined {
        instance_id: ActivityInstanceId,
        user_id: UserId,
        role: String,
    },
    /// A participant left an activity instance.
    ParticipantLeft {
        instance_id: ActivityInstanceId,
        user_id: UserId,
    },

    // ── Tracking events ──────────────────────────────────────────
    /// A tracking session was started.
    TrackingSessionStarted {
        session_id: TrackingSessionId,
        instance_id: ActivityInstanceId,
        user_id: UserId,
    },
    /// A batch of tracking points was ingested.
    TrackingPointsIngested {
        session_id: TrackingSessionId,
        count: u64,
    },
    /// A tracking session was completed.
    TrackingSessionCompleted {
        session_id: TrackingSessionId,
    },

    // ── Scoring events ───────────────────────────────────────────
    /// A score was updated for a participant.
    ScoreUpdated {
        instance_id: ActivityInstanceId,
        user_id: UserId,
        new_score: f64,
    },

    // ── Oracle events ────────────────────────────────────────────
    /// An oracle submitted a message.
    OracleMessageReceived {
        oracle_id: OracleId,
        activity_id: ActivityId,
        message_type: String,
    },

    // ── Social events ────────────────────────────────────────────
    /// A community was created.
    CommunityCreated {
        community_id: CommunityId,
        owner_id: UserId,
        name: String,
    },
    /// A group was created.
    GroupCreated {
        group_id: GroupId,
        owner_id: UserId,
        name: String,
    },
    /// A member was added to a community or group.
    MemberAdded {
        entity_id: Uuid,
        user_id: UserId,
    },
    /// A member was removed from a community or group.
    MemberRemoved {
        entity_id: Uuid,
        user_id: UserId,
    },

    // ── Moderation events ────────────────────────────────────────
    /// Content was reported.
    ContentReported {
        report_id: ReportId,
        reporter_id: UserId,
        target_id: Uuid,
    },
    /// A moderation action was taken.
    ModerationActionTaken {
        report_id: ReportId,
        moderator_id: UserId,
        action: ModerationAction,
    },

    // ── Audit events ─────────────────────────────────────────────
    /// A privileged action was performed (catch-all for audit trail).
    AuditEntry {
        actor_id: UserId,
        action: String,
        resource_type: String,
        resource_id: String,
        details: Option<serde_json::Value>,
    },
}

/// Trait abstracting the event bus for publish/subscribe.
///
/// Phase 1: implemented with `tokio::broadcast`.
/// Phase 2+: implemented with NATS JetStream.
pub trait EventBus: Send + Sync + 'static {
    /// Publish an event to the bus.
    fn publish(
        &self,
        envelope: EventEnvelope,
    ) -> impl std::future::Future<Output = Result<(), EventBusError>> + Send;

    /// Subscribe to events matching a given filter.
    fn subscribe(
        &self,
        filter: EventFilter,
    ) -> impl std::future::Future<Output = Result<EventReceiver, EventBusError>> + Send;
}

/// Filter criteria for event subscriptions.
#[derive(Debug, Clone, Default)]
pub struct EventFilter {
    /// Only receive events of these types.
    pub event_types: Vec<String>,
    /// Only receive events for a specific entity.
    pub entity_id: Option<Uuid>,
}

/// A receiver handle for subscribed events.
#[derive(Debug)]
pub struct EventReceiver {
    _inner: (),
}

/// Errors from the event bus.
#[derive(Debug, thiserror::Error)]
pub enum EventBusError {
    #[error("failed to publish event: {0}")]
    PublishFailed(String),

    #[error("failed to subscribe: {0}")]
    SubscribeFailed(String),

    #[error("serialization error: {0}")]
    Serialization(String),
}
