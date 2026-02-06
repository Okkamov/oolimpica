//! Error types for the social module.

use ool_db::DbError;

/// Errors produced by the social module (community and group operations).
#[derive(Debug, thiserror::Error)]
pub enum SocialError {
    /// The requested community was not found.
    #[error("community not found")]
    CommunityNotFound,

    /// The requested group was not found.
    #[error("group not found")]
    GroupNotFound,

    /// The user is already a member of the community.
    #[error("user is already a member")]
    AlreadyMember,

    /// The user is not a member of the community.
    #[error("user is not a member")]
    NotMember,

    /// Adding the child would create a cycle in the group hierarchy.
    #[error("cycle detected in group hierarchy")]
    CycleDetected,

    /// The group nesting depth would exceed the soft cap.
    #[error("group nesting depth exceeded (max {max})")]
    DepthExceeded {
        /// The maximum allowed depth.
        max: u16,
    },

    /// The caller is not authorized to perform this action.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// A database error occurred.
    #[error(transparent)]
    Database(#[from] DbError),
}
