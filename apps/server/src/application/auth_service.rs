use crate::domain::entities::{AccessTokenClaims, RefreshTokenRecord, User};
use crate::domain::error::DomainError;
use crate::domain::ports::{PasswordHasher, RefreshTokenRepository, TokenProvider, UserRepository};
use chrono::{Duration, Utc};
use myland_core::{
    AuthResponse, AuthTokens, DomainValidate, EntityId, LoginRequest, LogoutRequest,
    RefreshRequest, SetupRequest, UserProfile,
};
use std::sync::Arc;

/// Application service orchestrating single-user setup, login, JWT validation, and rotating refresh tokens.
#[derive(Debug, Clone)]
pub struct AuthService {
    users: Arc<dyn UserRepository>,
    refresh_tokens: Arc<dyn RefreshTokenRepository>,
    hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn TokenProvider>,
}

impl AuthService {
    /// Creates a new `AuthService`.
    pub fn new(
        users: Arc<dyn UserRepository>,
        refresh_tokens: Arc<dyn RefreshTokenRepository>,
        hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn TokenProvider>,
    ) -> Self {
        Self {
            users,
            refresh_tokens,
            hasher,
            tokens,
        }
    }

    /// Initializes the single owner account. Rejects with `SetupAlreadyCompleted` if a user exists.
    pub async fn setup(&self, req: SetupRequest) -> Result<AuthResponse, DomainError> {
        req.validate_domain()?;

        if self.users.count_users().await? > 0 {
            return Err(DomainError::SetupAlreadyCompleted);
        }

        let now = Utc::now();
        let password_hash = self.hasher.hash_password(&req.password)?;
        let user = User {
            id: EntityId::new(),
            email: req.email.trim().to_ascii_lowercase(),
            display_name: req.display_name.trim().to_owned(),
            password_hash,
            created_at: now,
            updated_at: now,
        };

        self.users.create_single_user(&user).await?;
        let tokens = self.issue_token_pair(&user).await?;
        Ok(AuthResponse {
            tokens,
            user: user.to_profile(),
        })
    }

    /// Authenticates the owner with email + password and issues a fresh token pair.
    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, DomainError> {
        req.validate_domain()?;
        let normalized_email = req.email.trim().to_ascii_lowercase();

        let user = self
            .users
            .find_by_email(&normalized_email)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;

        let valid = self
            .hasher
            .verify_password(&req.password, &user.password_hash)?;
        if !valid {
            return Err(DomainError::InvalidCredentials);
        }

        let tokens = self.issue_token_pair(&user).await?;
        Ok(AuthResponse {
            tokens,
            user: user.to_profile(),
        })
    }

    /// Rotates a refresh token, revoking the old one and issuing a new access + refresh pair.
    /// If an already-revoked token is presented, revokes all active tokens for that user.
    pub async fn refresh(&self, req: RefreshRequest) -> Result<AuthTokens, DomainError> {
        req.validate_domain()?;
        let token_hash = self.tokens.hash_refresh_token(req.refresh_token.trim());
        let now = Utc::now();

        let record = self
            .refresh_tokens
            .find_by_hash(&token_hash)
            .await?
            .ok_or_else(|| DomainError::Unauthorized("unknown refresh token".to_owned()))?;

        if record.revoked_at.is_some() {
            // Possible refresh token theft/replay — revoke all active sessions for safety.
            self.refresh_tokens
                .revoke_all_for_user(record.user_id, now)
                .await?;
            return Err(DomainError::TokenRevoked);
        }

        if record.expires_at <= now {
            self.refresh_tokens.revoke(record.id, now).await?;
            return Err(DomainError::TokenExpired);
        }

        self.refresh_tokens.revoke(record.id, now).await?;

        let user = self
            .users
            .find_by_id(record.user_id)
            .await?
            .ok_or_else(|| DomainError::Unauthorized("user not found".to_owned()))?;

        self.issue_token_pair(&user).await
    }

    /// Revokes the provided refresh token on logout.
    pub async fn logout(&self, req: LogoutRequest) -> Result<(), DomainError> {
        req.validate_domain()?;
        let token_hash = self.tokens.hash_refresh_token(req.refresh_token.trim());
        if let Some(record) = self.refresh_tokens.find_by_hash(&token_hash).await?
            && record.revoked_at.is_none()
        {
            self.refresh_tokens.revoke(record.id, Utc::now()).await?;
        }
        Ok(())
    }

    /// Verifies a bearer JWT access token.
    pub fn verify_access_token(&self, token: &str) -> Result<AccessTokenClaims, DomainError> {
        self.tokens.verify_access_token(token)
    }

    /// Loads the profile for the authenticated user.
    pub async fn me(&self, user_id: EntityId) -> Result<UserProfile, DomainError> {
        let user = self
            .users
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("user not found".to_owned()))?;
        Ok(user.to_profile())
    }

    async fn issue_token_pair(&self, user: &User) -> Result<AuthTokens, DomainError> {
        let (access_token, expires_in_seconds) = self.tokens.issue_access_token(user)?;
        let refresh_token = self.tokens.generate_refresh_token();
        let token_hash = self.tokens.hash_refresh_token(&refresh_token);
        let now = Utc::now();
        let expires_at = now + Duration::seconds(self.tokens.refresh_token_ttl_seconds());

        let record = RefreshTokenRecord {
            id: EntityId::new(),
            user_id: user.id,
            token_hash,
            expires_at,
            revoked_at: None,
            created_at: now,
        };
        self.refresh_tokens.store(&record).await?;

        Ok(AuthTokens {
            access_token,
            refresh_token,
            token_type: "Bearer".to_owned(),
            expires_in_seconds,
        })
    }
}
