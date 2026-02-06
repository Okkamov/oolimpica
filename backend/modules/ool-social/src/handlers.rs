//! HTTP handler DTOs for the social module.
//!
//! These types define the request/response shapes for community and group
//! REST endpoints. Handler implementations will be wired when the monolith
//! `main.rs` is assembled.

use serde::{Deserialize, Serialize};

// ── Community DTOs ──────────────────────────────────────────────────────

/// Request body for `POST /communities`.
#[derive(Debug, Deserialize)]
pub struct CreateCommunityRequest {
    /// Display name for the community.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
}

/// Response body for community endpoints.
#[derive(Debug, Serialize)]
pub struct CommunityResponse {
    /// Community ID.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Owner user ID.
    pub owner_id: String,
    /// Avatar URL.
    pub avatar_url: Option<String>,
    /// Current member count.
    pub member_count: u32,
    /// ISO-8601 creation timestamp.
    pub created_at: String,
    /// ISO-8601 last-updated timestamp.
    pub updated_at: String,
}

/// Request body for `POST /communities/:id/members`.
#[derive(Debug, Deserialize)]
pub struct AddMemberRequest {
    /// The user ID to add.
    pub user_id: String,
}

// ── Group DTOs ──────────────────────────────────────────────────────────

/// Request body for `POST /groups`.
#[derive(Debug, Deserialize)]
pub struct CreateGroupRequest {
    /// Display name for the group.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
}

/// Response body for group endpoints.
#[derive(Debug, Serialize)]
pub struct GroupResponse {
    /// Group ID.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Owner user ID.
    pub owner_id: String,
    /// Avatar URL.
    pub avatar_url: Option<String>,
    /// ISO-8601 creation timestamp.
    pub created_at: String,
    /// ISO-8601 last-updated timestamp.
    pub updated_at: String,
}

/// Request body for `POST /groups/:id/children`.
#[derive(Debug, Deserialize)]
pub struct AddChildRequest {
    /// The child entity UUID.
    pub child_id: String,
    /// The type of child: `"individual"`, `"community"`, or `"group"`.
    pub child_type: String,
}

/// Response containing a list of ancestor group IDs.
#[derive(Debug, Serialize)]
pub struct AncestorsResponse {
    /// Ordered list of ancestor group IDs (nearest first).
    pub ancestors: Vec<String>,
}

/// Response containing a list of descendant entity UUIDs.
#[derive(Debug, Serialize)]
pub struct DescendantsResponse {
    /// List of descendant entity UUIDs.
    pub descendants: Vec<String>,
}
