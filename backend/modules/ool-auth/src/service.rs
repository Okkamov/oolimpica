//! Authentication business logic.

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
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
        let email = normalize_email(email);

        // Check password strength.
        validate_password(password)?;

        // Check for existing email.
        if self.repo.find_by_email(&email).await?.is_some() {
            return Err(AuthError::EmailAlreadyExists);
        }

        // Hash password with Argon2id.
        let password_hash = hash_password(password)?;

        let new_user = NewUser {
            email: email.clone(),
            password: password_hash,
            display_name: None,
        };

        let user = self.repo.create_user(&new_user).await?;

        tracing::info!(user_id = %user.id, email = %email, "user registered");

        Ok(user)
    }

    /// Authenticate a user with email and password, returning JWT tokens.
    pub async fn login(&self, email: &str, password: &str) -> Result<TokenPair, AuthError> {
        let email = normalize_email(email);
        let user = self
            .repo
            .find_by_email(&email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;
        let password_hash = self
            .repo
            .get_password_hash_by_email(&email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        if !verify_password(password, &password_hash)? {
            return Err(AuthError::InvalidCredentials);
        }

        let (access_token, access_exp) =
            jwt::encode_access_token(user.id, &user.system_roles, &self.jwt_config)?;
        let (refresh_token, refresh_jti, refresh_exp) =
            jwt::encode_refresh_token(user.id, &self.jwt_config)?;
        let refresh_token_hash = hash_password(&refresh_token)?;
        let refresh_expires_at =
            chrono::DateTime::from_timestamp(refresh_exp, 0).ok_or(AuthError::TokenInvalid)?;

        self.repo
            .create_refresh_session(
                refresh_jti,
                user.id,
                &refresh_token_hash,
                refresh_expires_at,
            )
            .await?;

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
        let refresh_jti = claims
            .jti
            .parse::<uuid::Uuid>()
            .map_err(|_| AuthError::TokenInvalid)?;
        let stored_hash = self
            .repo
            .get_active_refresh_token_hash(refresh_jti, user_id, chrono::Utc::now())
            .await?
            .ok_or(AuthError::TokenInvalid)?;

        if !verify_password(refresh_token, &stored_hash)? {
            return Err(AuthError::TokenInvalid);
        }

        self.repo.revoke_refresh_session(refresh_jti).await?;

        let user = self
            .repo
            .find_by_id(user_id)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        let (access_token, access_exp) =
            jwt::encode_access_token(user.id, &user.system_roles, &self.jwt_config)?;
        let (new_refresh, new_refresh_jti, new_refresh_exp) =
            jwt::encode_refresh_token(user.id, &self.jwt_config)?;
        let new_refresh_hash = hash_password(&new_refresh)?;
        let new_refresh_expires_at =
            chrono::DateTime::from_timestamp(new_refresh_exp, 0).ok_or(AuthError::TokenInvalid)?;

        self.repo
            .create_refresh_session(
                new_refresh_jti,
                user.id,
                &new_refresh_hash,
                new_refresh_expires_at,
            )
            .await?;

        Ok(TokenPair {
            access_token,
            refresh_token: new_refresh,
            access_expires_at: access_exp,
            refresh_token_jti: new_refresh_jti,
        })
    }

    /// Fetch a full user profile by ID.
    pub async fn get_user(&self, user_id: UserId) -> Result<User, AuthError> {
        self.repo
            .find_by_id(user_id)
            .await?
            .ok_or(AuthError::UserNotFound)
    }

    /// Update mutable profile fields for an existing user.
    pub async fn update_user_profile(
        &self,
        user_id: UserId,
        display_name: Option<String>,
        bio: Option<String>,
        avatar_url: Option<String>,
    ) -> Result<User, AuthError> {
        let mut user = self.get_user(user_id).await?;

        if let Some(display_name) = display_name {
            user.display_name = display_name;
        }
        if let Some(bio) = bio {
            user.bio = Some(bio);
        }
        if let Some(avatar_url) = avatar_url {
            user.avatar_url = Some(avatar_url);
        }

        self.repo.update_user(&user).await?;
        self.get_user(user_id).await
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

fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}
