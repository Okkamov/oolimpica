//! Tests for password hashing and validation.

use ool_auth::service::{hash_password, validate_password, verify_password};

#[test]
fn test_argon2id_hash_is_verifiable() {
    let hash = hash_password("StrongP@ss1").unwrap();
    assert!(verify_password("StrongP@ss1", &hash).unwrap());
}

#[test]
fn test_argon2id_hash_is_not_plaintext() {
    let hash = hash_password("StrongP@ss1").unwrap();
    assert_ne!(hash, "StrongP@ss1");
    assert!(hash.starts_with("$argon2"));
}

#[test]
fn test_different_passwords_produce_different_hashes() {
    let hash1 = hash_password("StrongP@ss1").unwrap();
    let hash2 = hash_password("StrongP@ss2").unwrap();
    assert_ne!(hash1, hash2);
}

#[test]
fn test_wrong_password_does_not_verify() {
    let hash = hash_password("StrongP@ss1").unwrap();
    assert!(!verify_password("WrongP@ss1", &hash).unwrap());
}

#[test]
fn test_weak_password_too_short() {
    let result = validate_password("Sh@1");
    assert!(result.is_err());
}

#[test]
fn test_weak_password_no_uppercase() {
    let result = validate_password("strongp@ss1");
    assert!(result.is_err());
}

#[test]
fn test_weak_password_no_digit() {
    let result = validate_password("StrongP@ss");
    assert!(result.is_err());
}

#[test]
fn test_weak_password_no_special_char() {
    let result = validate_password("StrongPass1");
    assert!(result.is_err());
}

#[test]
fn test_strong_password_passes_validation() {
    let result = validate_password("StrongP@ss1");
    assert!(result.is_ok());
}
