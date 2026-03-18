//! Tests for JWT token encoding and decoding.

use ool_auth::jwt::{JwtConfig, decode_token, encode_access_token, encode_refresh_token};
use ool_domain::user::{SystemRole, UserId};

fn test_config() -> JwtConfig {
    JwtConfig {
        secret: "test-secret-key-minimum-32-bytes!".to_string(),
        access_ttl_secs: 900,
        refresh_ttl_secs: 604_800,
    }
}

#[test]
fn test_jwt_encode_contains_user_id_and_roles() {
    let config = test_config();
    let user_id = UserId::new();
    let roles = vec![SystemRole::Individual];

    let (token, _exp) = encode_access_token(user_id, &roles, &config).unwrap();
    let claims = decode_token(&token, &config).unwrap();

    assert_eq!(claims.sub, user_id.to_string());
    assert_eq!(claims.roles, vec![SystemRole::Individual]);
    assert_eq!(claims.token_type, "access");
}

#[test]
fn test_jwt_decode_extracts_claims() {
    let config = test_config();
    let user_id = UserId::new();

    let (token, _) = encode_access_token(user_id, &[], &config).unwrap();
    let claims = decode_token(&token, &config).unwrap();

    assert_eq!(claims.sub, user_id.to_string());
    assert!(!claims.jti.is_empty());
    assert!(claims.exp > claims.iat);
}

#[test]
fn test_expired_jwt_returns_error() {
    let config = JwtConfig {
        secret: "test-secret-key-minimum-32-bytes!".to_string(),
        access_ttl_secs: -120, // Past default leeway of 60s
        refresh_ttl_secs: -120,
    };
    let user_id = UserId::new();

    let (token, _) = encode_access_token(user_id, &[], &config).unwrap();
    let result = decode_token(&token, &config);

    assert!(result.is_err());
}

#[test]
fn test_tampered_jwt_returns_error() {
    let config = test_config();
    let user_id = UserId::new();

    let (mut token, _) = encode_access_token(user_id, &[], &config).unwrap();
    // Tamper with the token
    token.push('x');

    let result = decode_token(&token, &config);
    assert!(result.is_err());
}

#[test]
fn test_jwt_signed_with_wrong_key_is_rejected() {
    let config1 = test_config();
    let config2 = JwtConfig {
        secret: "different-secret-key-also-32bytes!".to_string(),
        ..test_config()
    };
    let user_id = UserId::new();

    let (token, _) = encode_access_token(user_id, &[], &config1).unwrap();
    let result = decode_token(&token, &config2);

    assert!(result.is_err());
}

#[test]
fn test_refresh_token_has_jti() {
    let config = test_config();
    let user_id = UserId::new();

    let (token, jti, _exp) = encode_refresh_token(user_id, &config).unwrap();
    let claims = decode_token(&token, &config).unwrap();

    assert_eq!(claims.jti, jti.to_string());
    assert_eq!(claims.token_type, "refresh");
}
