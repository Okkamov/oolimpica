//! ABAC policy types and evaluation engine.
//!
//! The core predicate is [`can`]: given a subject, action, resource, and
//! context, it returns `true` if the action is allowed.

use ool_domain::user::{SystemRole, UserId};
use uuid::Uuid;

// ── Subject ─────────────────────────────────────────────────────────────

/// The subject (principal) making the request.
#[derive(Debug, Clone)]
pub struct Subject {
    pub user_id: UserId,
    pub system_roles: Vec<SystemRole>,
    /// Community IDs the subject is a member of (or owns).
    pub community_memberships: Vec<Uuid>,
    /// Group IDs the subject owns.
    pub group_ownerships: Vec<Uuid>,
}

// ── Action ──────────────────────────────────────────────────────────────

/// The action being performed on a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Create,
    Read,
    Update,
    Delete,
    Manage,
    Moderate,
}

// ── Resource ────────────────────────────────────────────────────────────

/// The resource being accessed.
#[derive(Debug, Clone)]
pub struct Resource {
    pub resource_type: ResourceType,
    pub owner_id: Option<UserId>,
    pub community_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
}

/// Enumeration of resource types in the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    Activity,
    Community,
    Group,
    User,
    Publication,
    ForumPost,
    Message,
}

// ── Context ─────────────────────────────────────────────────────────────

/// Additional context for policy evaluation (e.g. request metadata).
#[derive(Debug, Clone, Default)]
pub struct PolicyContext {
    pub ip_address: Option<String>,
    pub device_id: Option<String>,
}

// ── Evaluation ──────────────────────────────────────────────────────────

/// Evaluate whether `subject` is allowed to perform `action` on `resource`
/// given the supplied `ctx`.
///
/// The function implements a *default-deny* strategy: unless a rule
/// explicitly grants access, the request is denied.
pub fn can(subject: &Subject, action: Action, resource: &Resource, _ctx: &PolicyContext) -> bool {
    // Rule 1: TechSupport can do anything.
    if subject.system_roles.contains(&SystemRole::TechSupport) {
        return true;
    }

    // Rule 2: Moderator can Moderate resources within their delegated scope.
    if action == Action::Moderate && subject.system_roles.contains(&SystemRole::Moderator) {
        return is_within_moderator_scope(subject, resource);
    }

    // Rule 3: Owner can Manage their own Community.
    if action == Action::Manage && resource.resource_type == ResourceType::Community {
        if let Some(community_id) = resource.community_id {
            return subject.system_roles.contains(&SystemRole::Owner)
                && subject.community_memberships.contains(&community_id);
        }
        return false;
    }

    // Rule 4: Individual can Create an Activity.
    if action == Action::Create && resource.resource_type == ResourceType::Activity {
        return subject.system_roles.contains(&SystemRole::Individual);
    }

    // Rule 5: Individual can Read resources.
    if action == Action::Read {
        return true;
    }

    // Rule 6: Individual can Update or Delete their own resources.
    if matches!(action, Action::Update | Action::Delete) {
        if let Some(owner_id) = resource.owner_id {
            return owner_id == subject.user_id;
        }
        return false;
    }

    // Default deny.
    false
}

/// Check whether the moderator's scope covers the given resource.
///
/// A moderator's scope is defined by their community memberships: they can
/// moderate resources that belong to a community they are a member of.
fn is_within_moderator_scope(subject: &Subject, resource: &Resource) -> bool {
    if let Some(community_id) = resource.community_id {
        return subject.community_memberships.contains(&community_id);
    }
    false
}
