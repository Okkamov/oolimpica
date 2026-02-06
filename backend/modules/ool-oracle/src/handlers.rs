//! HTTP handler DTOs for the oracle module.
//!
//! These types are used to serialize/deserialize request and response bodies
//! in the Axum handler layer. Business logic lives in [`crate::service`].

use ool_domain::activity::ActivityId;
use ool_domain::oracle::{OracleId, OracleRegistration};
use serde::{Deserialize, Serialize};

/// Request body for registering a new oracle.
#[derive(Debug, Clone, Deserialize)]
pub struct RegisterOracleRequest {
    /// Human-readable name for this oracle.
    pub name: String,
    /// The activity this oracle will provide data to.
    pub activity_id: ActivityId,
    /// JSON schema that messages from this oracle must conform to.
    pub message_schema: serde_json::Value,
}

/// Request body for submitting a new oracle message.
#[derive(Debug, Clone, Deserialize)]
pub struct SubmitMessageRequest {
    /// Version of the schema this message conforms to.
    pub schema_version: String,
    /// Discriminator for the kind of message.
    pub message_type: String,
    /// The message payload.
    pub data: serde_json::Value,
}

/// Response body for an oracle registration.
#[derive(Debug, Clone, Serialize)]
pub struct OracleResponse {
    /// The oracle's unique identifier.
    pub id: OracleId,
    /// Human-readable name.
    pub name: String,
    /// The activity this oracle is bound to.
    pub activity_id: ActivityId,
    /// Whether the oracle is currently active.
    pub is_active: bool,
    /// The schema messages must conform to.
    pub message_schema: serde_json::Value,
}

impl From<OracleRegistration> for OracleResponse {
    fn from(reg: OracleRegistration) -> Self {
        Self {
            id: reg.id,
            name: reg.name,
            activity_id: reg.activity_id,
            is_active: reg.is_active,
            message_schema: reg.message_schema,
        }
    }
}

/// Response body returned after a message is submitted.
#[derive(Debug, Clone, Serialize)]
pub struct MessageResponse {
    /// The unique message identifier.
    pub id: uuid::Uuid,
    /// The oracle that accepted the message.
    pub oracle_id: OracleId,
    /// ISO-8601 timestamp of message acceptance.
    pub timestamp: String,
}
