//! Tests for the activity lifecycle state machine.

use ool_domain::activity::ActivityState;

#[test]
fn test_activity_state_draft_can_transition_to_published() {
    assert!(ActivityState::Draft.can_transition_to(ActivityState::Published));
    assert!(
        ActivityState::Draft
            .transition(ActivityState::Published)
            .is_ok()
    );
}

#[test]
fn test_activity_state_published_can_transition_to_active() {
    assert!(ActivityState::Published.can_transition_to(ActivityState::Active));
}

#[test]
fn test_activity_state_active_can_transition_to_completed() {
    assert!(ActivityState::Active.can_transition_to(ActivityState::Completed));
}

#[test]
fn test_activity_state_active_can_transition_to_paused() {
    assert!(ActivityState::Active.can_transition_to(ActivityState::Paused));
}

#[test]
fn test_activity_state_paused_can_resume_to_active() {
    assert!(ActivityState::Paused.can_transition_to(ActivityState::Active));
}

#[test]
fn test_activity_state_completed_can_transition_to_archived() {
    assert!(ActivityState::Completed.can_transition_to(ActivityState::Archived));
}

#[test]
fn test_activity_state_draft_cannot_transition_to_active_directly() {
    assert!(!ActivityState::Draft.can_transition_to(ActivityState::Active));
    assert!(
        ActivityState::Draft
            .transition(ActivityState::Active)
            .is_err()
    );
}

#[test]
fn test_activity_state_archived_cannot_transition_to_published() {
    assert!(!ActivityState::Archived.can_transition_to(ActivityState::Published));
}

#[test]
fn test_activity_state_completed_cannot_transition_to_active() {
    assert!(!ActivityState::Completed.can_transition_to(ActivityState::Active));
}

#[test]
fn test_activity_state_any_non_archived_can_cancel() {
    for state in [
        ActivityState::Draft,
        ActivityState::Published,
        ActivityState::Active,
        ActivityState::Paused,
        ActivityState::Completed,
    ] {
        assert!(
            state.can_transition_to(ActivityState::Cancelled),
            "{state:?} should be cancellable"
        );
    }
}

#[test]
fn test_activity_state_archived_cannot_cancel() {
    assert!(!ActivityState::Archived.can_transition_to(ActivityState::Cancelled));
}

#[test]
fn test_activity_state_cancelled_cannot_transition_anywhere() {
    for target in [
        ActivityState::Draft,
        ActivityState::Published,
        ActivityState::Active,
        ActivityState::Completed,
        ActivityState::Archived,
    ] {
        assert!(
            !ActivityState::Cancelled.can_transition_to(target),
            "Cancelled should not transition to {target:?}"
        );
    }
}
