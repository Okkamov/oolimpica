//! Tests for UserId type behavior.

use ool_domain::user::UserId;
use uuid::Uuid;

#[test]
fn test_user_id_new_is_not_nil() {
    let id = UserId::new();
    assert_ne!(id, UserId::nil());
}

#[test]
fn test_user_id_nil_is_zero() {
    let id = UserId::nil();
    assert_eq!(id.0, Uuid::nil());
}

#[test]
fn test_user_id_display_format() {
    let uuid = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    let id = UserId(uuid);
    assert_eq!(id.to_string(), "550e8400-e29b-41d4-a716-446655440000");
}

#[test]
fn test_user_id_from_uuid() {
    let uuid = Uuid::new_v4();
    let id: UserId = uuid.into();
    assert_eq!(id.into_inner(), uuid);
}

#[test]
fn test_user_id_serialization_roundtrip() {
    let id = UserId::new();
    let json = serde_json::to_string(&id).unwrap();
    let deserialized: UserId = serde_json::from_str(&json).unwrap();
    assert_eq!(id, deserialized);
}

#[test]
fn test_two_new_user_ids_are_different() {
    let id1 = UserId::new();
    let id2 = UserId::new();
    assert_ne!(id1, id2);
}
