//! Tests for auth service flows backed by a mock user repository.

use std::sync::{Arc, Mutex};

use chrono::Utc;
use ool_auth::error::AuthError;
use ool_auth::jwt::{JwtConfig, decode_token, encode_refresh_token};
use ool_auth::service::{AuthService, hash_password};
use ool_db::{DbError, UserRepository};
use ool_domain::user::{NewUser, User, UserId};
use uuid::Uuid;

#[derive(Clone, Default)]
struct MockUserRepo {
    users: Arc<Mutex<Vec<User>>>,
    password_hashes: Arc<Mutex<Vec<(String, String)>>>,
    refresh_sessions: Arc<Mutex<Vec<MockRefreshSession>>>,
}

#[derive(Clone)]
struct MockRefreshSession {
    id: Uuid,
    user_id: UserId,
    refresh_token_hash: String,
    expires_at: chrono::DateTime<Utc>,
    revoked: bool,
}

impl UserRepository for MockUserRepo {
    async fn create_user(&self, new_user: &NewUser) -> Result<User, DbError> {
        let user = User {
            id: UserId::new(),
            email: new_user.email.clone(),
            display_name: new_user.display_name.clone().unwrap_or_default(),
            bio: None,
            avatar_url: None,
            system_roles: Vec::new(),
            email_verified: false,
            totp_enabled: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        self.users.lock().unwrap().push(user.clone());
        self.password_hashes
            .lock()
            .unwrap()
            .push((user.email.clone(), new_user.password.clone()));

        Ok(user)
    }

    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, DbError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.id == id)
            .cloned())
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DbError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.email == email)
            .cloned())
    }

    async fn get_password_hash_by_email(&self, email: &str) -> Result<Option<String>, DbError> {
        Ok(self
            .password_hashes
            .lock()
            .unwrap()
            .iter()
            .find(|(stored_email, _)| stored_email == email)
            .map(|(_, hash)| hash.clone()))
    }

    async fn create_refresh_session(
        &self,
        session_id: Uuid,
        user_id: UserId,
        refresh_token_hash: &str,
        expires_at: chrono::DateTime<Utc>,
    ) -> Result<(), DbError> {
        self.refresh_sessions
            .lock()
            .unwrap()
            .push(MockRefreshSession {
                id: session_id,
                user_id,
                refresh_token_hash: refresh_token_hash.to_string(),
                expires_at,
                revoked: false,
            });
        Ok(())
    }

    async fn get_active_refresh_token_hash(
        &self,
        session_id: Uuid,
        user_id: UserId,
        now: chrono::DateTime<Utc>,
    ) -> Result<Option<String>, DbError> {
        Ok(self
            .refresh_sessions
            .lock()
            .unwrap()
            .iter()
            .find(|session| {
                session.id == session_id
                    && session.user_id == user_id
                    && !session.revoked
                    && session.expires_at > now
            })
            .map(|session| session.refresh_token_hash.clone()))
    }

    async fn revoke_refresh_session(&self, session_id: Uuid) -> Result<(), DbError> {
        let mut sessions = self.refresh_sessions.lock().unwrap();
        if let Some(existing) = sessions.iter_mut().find(|session| session.id == session_id) {
            existing.revoked = true;
        }
        Ok(())
    }

    async fn update_user(&self, user: &User) -> Result<(), DbError> {
        let mut users = self.users.lock().unwrap();
        if let Some(existing) = users.iter_mut().find(|u| u.id == user.id) {
            *existing = user.clone();
        }
        Ok(())
    }

    async fn set_email_verified(&self, id: UserId) -> Result<(), DbError> {
        let mut users = self.users.lock().unwrap();
        if let Some(existing) = users.iter_mut().find(|u| u.id == id) {
            existing.email_verified = true;
        }
        Ok(())
    }

    async fn set_totp_enabled(&self, id: UserId, enabled: bool) -> Result<(), DbError> {
        let mut users = self.users.lock().unwrap();
        if let Some(existing) = users.iter_mut().find(|u| u.id == id) {
            existing.totp_enabled = enabled;
        }
        Ok(())
    }
}

fn test_config() -> JwtConfig {
    JwtConfig {
        secret: "test-secret-key-minimum-32-bytes!".to_string(),
        access_ttl_secs: 900,
        refresh_ttl_secs: 604_800,
    }
}

fn sample_user(email: &str) -> User {
    User {
        id: UserId::new(),
        email: email.to_string(),
        display_name: "Test User".to_string(),
        bio: None,
        avatar_url: None,
        system_roles: Vec::new(),
        email_verified: false,
        totp_enabled: false,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[tokio::test]
async fn login_rejects_wrong_password() {
    let repo = MockUserRepo::default();
    let password_hash = hash_password("StrongP@ss1").unwrap();
    repo.users
        .lock()
        .unwrap()
        .push(sample_user("user@example.com"));
    repo.password_hashes
        .lock()
        .unwrap()
        .push(("user@example.com".to_string(), password_hash));

    let service = AuthService::new(repo, test_config());
    let result = service.login("user@example.com", "WrongP@ss1").await;

    assert!(matches!(result, Err(AuthError::InvalidCredentials)));
}

#[tokio::test]
async fn login_accepts_correct_password() {
    let repo = MockUserRepo::default();
    let password_hash = hash_password("StrongP@ss1").unwrap();
    repo.users
        .lock()
        .unwrap()
        .push(sample_user("user@example.com"));
    repo.password_hashes
        .lock()
        .unwrap()
        .push(("user@example.com".to_string(), password_hash));

    let service = AuthService::new(repo, test_config());
    let result = service.login("user@example.com", "StrongP@ss1").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn login_normalizes_email_before_lookup() {
    let repo = MockUserRepo::default();
    let password_hash = hash_password("StrongP@ss1").unwrap();
    repo.users
        .lock()
        .unwrap()
        .push(sample_user("user@example.com"));
    repo.password_hashes
        .lock()
        .unwrap()
        .push(("user@example.com".to_string(), password_hash));

    let service = AuthService::new(repo, test_config());
    let result = service.login("  USER@EXAMPLE.COM  ", "StrongP@ss1").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn register_normalizes_email_before_persisting() {
    let repo = MockUserRepo::default();
    let service = AuthService::new(repo.clone(), test_config());

    let user = service
        .register("  USER@EXAMPLE.COM  ", "StrongP@ss1")
        .await
        .unwrap();

    assert_eq!(user.email, "user@example.com");
    let stored = repo.users.lock().unwrap();
    assert!(stored.iter().any(|entry| entry.email == "user@example.com"));
}

#[tokio::test]
async fn refresh_rejects_token_without_persisted_session() {
    let repo = MockUserRepo::default();
    let user = sample_user("user@example.com");
    repo.users.lock().unwrap().push(user.clone());

    let service = AuthService::new(repo, test_config());
    let (refresh_token, _, _) = encode_refresh_token(user.id, &test_config()).unwrap();
    let result = service.refresh_token(&refresh_token).await;

    assert!(matches!(result, Err(AuthError::TokenInvalid)));
}

#[tokio::test]
async fn refresh_rotates_session_when_token_is_persisted() {
    let repo = MockUserRepo::default();
    let user = sample_user("user@example.com");
    repo.users.lock().unwrap().push(user.clone());

    let (refresh_token, refresh_jti, refresh_exp) =
        encode_refresh_token(user.id, &test_config()).unwrap();
    let refresh_hash = hash_password(&refresh_token).unwrap();
    repo.create_refresh_session(
        refresh_jti,
        user.id,
        &refresh_hash,
        chrono::DateTime::from_timestamp(refresh_exp, 0).unwrap(),
    )
    .await
    .unwrap();

    let service = AuthService::new(repo.clone(), test_config());
    let result = service.refresh_token(&refresh_token).await.unwrap();
    let claims = decode_token(&result.refresh_token, &test_config()).unwrap();
    let new_jti = claims.jti.parse::<Uuid>().unwrap();
    let sessions = repo.refresh_sessions.lock().unwrap();

    assert_ne!(result.refresh_token_jti, refresh_jti);
    assert_eq!(result.refresh_token_jti, new_jti);
    assert!(
        sessions
            .iter()
            .any(|session| session.id == refresh_jti && session.revoked)
    );
    assert!(
        sessions
            .iter()
            .any(|session| session.id == result.refresh_token_jti && !session.revoked)
    );
}
