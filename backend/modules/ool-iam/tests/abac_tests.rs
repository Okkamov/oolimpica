//! Integration tests for the ABAC policy engine.

use ool_domain::user::{SystemRole, UserId};
use ool_iam::policy::{can, Action, PolicyContext, Resource, ResourceType, Subject};
use ool_iam::service::IamService;
use uuid::Uuid;

/// Helper: build a default policy context.
fn default_ctx() -> PolicyContext {
    PolicyContext::default()
}

/// Helper: build a subject with given roles and memberships.
fn make_subject(
    user_id: UserId,
    roles: Vec<SystemRole>,
    community_memberships: Vec<Uuid>,
    group_ownerships: Vec<Uuid>,
) -> Subject {
    Subject {
        user_id,
        system_roles: roles,
        community_memberships,
        group_ownerships,
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn test_individual_can_create_activity() {
    let subject = make_subject(UserId::new(), vec![SystemRole::Individual], vec![], vec![]);
    let resource = Resource {
        resource_type: ResourceType::Activity,
        owner_id: None,
        community_id: None,
        group_id: None,
    };
    assert!(can(&subject, Action::Create, &resource, &default_ctx()));
}

#[test]
fn test_individual_cannot_delete_other_users_activity() {
    let subject_id = UserId::new();
    let owner_id = UserId::new(); // different user
    let subject = make_subject(subject_id, vec![SystemRole::Individual], vec![], vec![]);
    let resource = Resource {
        resource_type: ResourceType::Activity,
        owner_id: Some(owner_id),
        community_id: None,
        group_id: None,
    };
    assert!(!can(&subject, Action::Delete, &resource, &default_ctx()));
}

#[test]
fn test_owner_can_manage_own_community() {
    let user_id = UserId::new();
    let community_id = Uuid::now_v7();
    let subject = make_subject(
        user_id,
        vec![SystemRole::Owner],
        vec![community_id],
        vec![],
    );
    let resource = Resource {
        resource_type: ResourceType::Community,
        owner_id: Some(user_id),
        community_id: Some(community_id),
        group_id: None,
    };
    assert!(can(&subject, Action::Manage, &resource, &default_ctx()));
}

#[test]
fn test_owner_cannot_manage_other_community() {
    let user_id = UserId::new();
    let own_community = Uuid::now_v7();
    let other_community = Uuid::now_v7();
    let subject = make_subject(
        user_id,
        vec![SystemRole::Owner],
        vec![own_community],
        vec![],
    );
    let resource = Resource {
        resource_type: ResourceType::Community,
        owner_id: None,
        community_id: Some(other_community),
        group_id: None,
    };
    assert!(!can(&subject, Action::Manage, &resource, &default_ctx()));
}

#[test]
fn test_moderator_can_moderate_in_scope() {
    let user_id = UserId::new();
    let community_id = Uuid::now_v7();
    let subject = make_subject(
        user_id,
        vec![SystemRole::Moderator],
        vec![community_id],
        vec![],
    );
    let resource = Resource {
        resource_type: ResourceType::ForumPost,
        owner_id: None,
        community_id: Some(community_id),
        group_id: None,
    };
    assert!(can(&subject, Action::Moderate, &resource, &default_ctx()));
}

#[test]
fn test_moderator_cannot_exceed_scope() {
    let user_id = UserId::new();
    let own_community = Uuid::now_v7();
    let other_community = Uuid::now_v7();
    let subject = make_subject(
        user_id,
        vec![SystemRole::Moderator],
        vec![own_community],
        vec![],
    );
    let resource = Resource {
        resource_type: ResourceType::ForumPost,
        owner_id: None,
        community_id: Some(other_community),
        group_id: None,
    };
    assert!(!can(
        &subject,
        Action::Moderate,
        &resource,
        &default_ctx()
    ));
}

#[test]
fn test_tech_support_can_access_any_resource() {
    let subject = make_subject(
        UserId::new(),
        vec![SystemRole::TechSupport],
        vec![],
        vec![],
    );

    let resource_types = [
        ResourceType::Activity,
        ResourceType::Community,
        ResourceType::Group,
        ResourceType::User,
        ResourceType::Publication,
        ResourceType::ForumPost,
        ResourceType::Message,
    ];
    let actions = [
        Action::Create,
        Action::Read,
        Action::Update,
        Action::Delete,
        Action::Manage,
        Action::Moderate,
    ];

    for rt in &resource_types {
        for action in &actions {
            let resource = Resource {
                resource_type: *rt,
                owner_id: None,
                community_id: None,
                group_id: None,
            };
            assert!(
                can(&subject, *action, &resource, &default_ctx()),
                "TechSupport should be able to {:?} on {:?}",
                action,
                rt
            );
        }
    }
}

#[test]
fn test_default_deny_for_unknown_scenarios() {
    // A subject with no roles should be denied everything except Read.
    let subject = make_subject(UserId::new(), vec![], vec![], vec![]);
    let resource = Resource {
        resource_type: ResourceType::Publication,
        owner_id: None,
        community_id: None,
        group_id: None,
    };

    assert!(!can(&subject, Action::Create, &resource, &default_ctx()));
    assert!(!can(&subject, Action::Manage, &resource, &default_ctx()));
    assert!(!can(
        &subject,
        Action::Moderate,
        &resource,
        &default_ctx()
    ));
    assert!(!can(&subject, Action::Delete, &resource, &default_ctx()));
}

// ── Service-level test ──────────────────────────────────────────────────

#[test]
fn test_service_returns_access_denied_error() {
    let svc = IamService::new();
    let subject = make_subject(UserId::new(), vec![SystemRole::Individual], vec![], vec![]);
    let other_owner = UserId::new();
    let resource = Resource {
        resource_type: ResourceType::Activity,
        owner_id: Some(other_owner),
        community_id: None,
        group_id: None,
    };
    let result = svc.check_permission(&subject, Action::Delete, &resource, &default_ctx());
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        matches!(err, ool_iam::error::IamError::AccessDenied(_)),
        "expected AccessDenied, got: {err:?}"
    );
}
