//! Multi-level group hierarchy domain types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::user::UserId;

/// Strongly-typed group identifier (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GroupId(pub Uuid);

impl GroupId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for GroupId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for GroupId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for GroupId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Soft depth cap for group nesting.
pub const GROUP_DEPTH_SOFT_CAP: u16 = 16;
/// Hard depth cap for group nesting (database enforced).
pub const GROUP_DEPTH_HARD_CAP: u16 = 255;

/// Type of entity that can be a child in a group hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupChildType {
    Individual,
    Community,
    Group,
}

/// A multi-level group container.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub id: GroupId,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: UserId,
    pub avatar_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Data required to create a new group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewGroup {
    pub name: String,
    pub description: Option<String>,
}

/// An edge in the group hierarchy (direct parent-child relationship).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupEdge {
    pub parent_id: GroupId,
    pub child_id: Uuid,
    pub child_type: GroupChildType,
    pub depth: u16,
    pub created_at: DateTime<Utc>,
}

/// A row in the closure table (ancestor-descendant pair).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupClosure {
    pub ancestor_id: GroupId,
    pub descendant_id: Uuid,
    pub depth: u16,
}
