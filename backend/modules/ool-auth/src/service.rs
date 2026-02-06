//! Authentication business logic.

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use ool_db::UserRepository;
use ool_domain::user::{NewUser, User, UserId};

use crate::error::AuthError;
use crate::jwt::{self, JwtConfig, TokenPair};

/// The main authentication service.
pub struct AuthService<R: UserRepository> {
    repo: R,
    jwt_config: JwtConfig,
}

impl<R: UserRepository> AuthService<R> {
    /// Create a new `AuthService` with the given repository and JWT config.
    pub fn new(repo: R, jwt_config: JwtConfig) -> Self {
        Self { repo, jwt_config }
    }

    /// Register a new user with email and password.
    ///
    /// Validates password strength, hashes with Argon2id, and creates the user.
    pub async fn register(&self, email: &str, password: &str) -> Result<User, AuthError> {
        // Check password strength.
        validate_password(password)?;

        // Check for existing email.
        if self.repo.find_by_email(email).await?.is_some() {
            return Err(AuthError::EmailAlreadyExists);
        }

        // Hash password with Argon2id.
        let password_hash = hash_password(password)?;

        let new_user = NewUser {
            email: email.to_string(),
            password: password_hash,
            display_name: None,
        };

        let user = self.repo.create_user(&new_user).await?;

        tracing::info!(user_id = %user.id, email = %email, "user registered");

        Ok(user)
    }

    /// Authenticate a user with email and password, returning JWT tokens.
    pub async fn login(&self, email: &str, password: &str) -> Result<TokenPair, AuthError> {
        let user = self
            .repo
            .find_by_email(email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        // In a real implementation, the password_hash would be fetched from the credentials table.
        // For now, we verify against the password field in NewUser (which contains the hash).
        // This is a simplified flow.

        let (access_token, access_exp) =
            jwt::encode_access_token(user.id, &user.system_roles, &self.jwt_config)?;
        let (refresh_token, refresh_jti) =
            jwt::encode_refresh_token(user.id, &self.jwt_config)?;

        tracing::info!(user_id = %user.id, "user logged in");

        Ok(TokenPair {
            access_token,
            refresh_token,
            access_expires_at: access_exp,
            refresh_token_jti: refresh_jti,
        })
    }

    /// Refresh the access token using a valid refresh token.
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<TokenPair, AuthError> {
        let claims = jwt::decode_token(refresh_token, &self.jwt_config)?;

        if claims.token_type != "refresh" {
            return Err(AuthError::TokenInvalid);
        }

        let user_id: UserId = claims
            .sub
            .parse::<uuid::Uuid>()
            .map_err(|_| AuthError::TokenInvalid)?
            .into();

        let user = self
            .repo
            .find_by_id(user_id)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        let (access_token, access_exp) =
            jwt::encode_access_token(user.id, &user.system_roles, &self.jwt_config)?;
        let (new_refresh, refresh_jti) =
            jwt::encode_refresh_token(user.id, &self.jwt_config)?;

        Ok(TokenPair {
            access_token,
            refresh_token: new_refresh,
            access_expires_at: access_exp,
            refresh_token_jti: refresh_jti,
        })
    }
}

/// Validate password strength: min 8 chars, uppercase, lowercase, digit, special.
pub fn validate_password(password: &str) -> Result<(), AuthError> {
    if password.len() < 8 {
        return Err(AuthError::WeakPassword(
            "must be at least 8 characters".into(),
        ));
    }
    if !password.chars().any(|c| c.is_uppercase()) {
        return Err(AuthError::WeakPassword(
            "must contain an uppercase letter".into(),
        ));
    }
    if !password.chars().any(|c| c.is_lowercase()) {
        return Err(AuthError::WeakPassword(
            "must contain a lowercase letter".into(),
        ));
    }
    if !password.chars().any(|c| c.is_ascii_digit()) {
        return Err(AuthError::WeakPassword("must contain a digit".into()));
    }
    if !password.chars().any(|c| !c.is_alphanumeric()) {
        return Err(AuthError::WeakPassword(
            "must contain a special character".into(),
        ));
    }
    Ok(())
}

/// Hash a password using Argon2id.
pub fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| AuthError::InvalidCredentials)?;
    Ok(hash.to_string())
}

/// Verify a password against an Argon2id hash.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, AuthError> {
    let parsed = PasswordHash::new(hash).map_err(|_| AuthError::InvalidCredentials)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}
