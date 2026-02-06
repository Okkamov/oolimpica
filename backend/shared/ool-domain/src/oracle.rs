//! Oracle domain types — structured data providers for activities.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::activity::ActivityId;
use crate::user::UserId;

/// Strongly-typed oracle registration identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OracleId(pub Uuid);

impl OracleId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for OracleId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for OracleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for OracleId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// An oracle registration — binds a user/service to an activity as a data provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleRegistration {
    pub id: OracleId,
    pub user_id: UserId,
    pub activity_id: ActivityId,
    pub name: String,
    pub message_schema: serde_json::Value,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

/// A structured message submitted by an oracle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleMessage {
    pub id: Uuid,
    pub oracle_id: OracleId,
    pub activity_id: ActivityId,
    pub schema_version: String,
    pub message_type: String,
    pub timestamp: DateTime<Utc>,
    pub data: serde_json::Value,
}

/// Data required to submit a new oracle message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewOracleMessage {
    pub schema_version: String,
    pub message_type: String,
    pub data: serde_json::Value,
}
