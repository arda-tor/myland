use crate::domain::entities::{AccessTokenClaims, User};
use crate::domain::error::DomainError;
use crate::domain::ports::{PasswordHasher, TokenProvider};
use argon2::password_hash::SaltString;
use argon2::password_hash::rand_core::OsRng as ArgonOsRng;
use argon2::{Argon2, PasswordHash, PasswordHasher as _, PasswordVerifier as _};
use chrono::Utc;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use myland_core::EntityId;
use rand::RngCore;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::str::FromStr;

/// Password hasher using Argon2id with cryptographically random per-password salts.
#[derive(Debug, Clone, Default)]
pub struct Argon2Hasher;

impl Argon2Hasher {
    /// Creates a new `Argon2Hasher`.
    pub const fn new() -> Self {
        Self
    }
}

impl PasswordHasher for Argon2Hasher {
    fn hash_password(&self, password: &str) -> Result<String, DomainError> {
        let salt = SaltString::generate(&mut ArgonOsRng);
        let argon2 = Argon2::default();
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| DomainError::Internal(format!("password hashing failed: {e}")))
    }

    fn verify_password(&self, password: &str, hash: &str) -> Result<bool, DomainError> {
        let parsed = PasswordHash::new(hash)
            .map_err(|e| DomainError::Internal(format!("invalid stored password hash: {e}")))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtClaims {
    sub: String,
    email: String,
    iat: i64,
    exp: i64,
}

/// HS256 JWT access token & SHA-256 hashed rotating refresh token provider.
#[derive(Clone)]
pub struct JwtTokenProvider {
    secret: SecretString,
    access_ttl_seconds: i64,
    refresh_ttl_seconds: i64,
}

impl JwtTokenProvider {
    /// Creates a new `JwtTokenProvider` with explicit access and refresh TTLs.
    pub fn new(
        secret: SecretString,
        access_ttl_seconds: i64,
        refresh_ttl_seconds: i64,
    ) -> Result<Self, DomainError> {
        if secret.expose_secret().len() < 32 {
            return Err(DomainError::Internal(
                "JWT secret must be at least 32 characters".to_owned(),
            ));
        }
        Ok(Self {
            secret,
            access_ttl_seconds,
            refresh_ttl_seconds,
        })
    }
}

impl fmt::Debug for JwtTokenProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JwtTokenProvider")
            .field("secret", &"[REDACTED]")
            .field("access_ttl_seconds", &self.access_ttl_seconds)
            .field("refresh_ttl_seconds", &self.refresh_ttl_seconds)
            .finish()
    }
}

impl TokenProvider for JwtTokenProvider {
    fn issue_access_token(&self, user: &User) -> Result<(String, i64), DomainError> {
        let now = Utc::now().timestamp();
        let exp = now + self.access_ttl_seconds;
        let claims = JwtClaims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            iat: now,
            exp,
        };
        let key = EncodingKey::from_secret(self.secret.expose_secret().as_bytes());
        let token = encode(&Header::new(Algorithm::HS256), &claims, &key)
            .map_err(|e| DomainError::Internal(format!("JWT signing failed: {e}")))?;
        Ok((token, self.access_ttl_seconds))
    }

    fn verify_access_token(&self, token: &str) -> Result<AccessTokenClaims, DomainError> {
        let key = DecodingKey::from_secret(self.secret.expose_secret().as_bytes());
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 5;

        let data = decode::<JwtClaims>(token, &key, &validation).map_err(|err| {
            if matches!(err.kind(), ErrorKind::ExpiredSignature) {
                DomainError::TokenExpired
            } else {
                DomainError::Unauthorized("invalid access token".to_owned())
            }
        })?;

        let user_id = EntityId::from_str(&data.claims.sub)
            .map_err(|_| DomainError::Unauthorized("malformed token subject".to_owned()))?;

        Ok(AccessTokenClaims {
            user_id,
            email: data.claims.email,
            exp: data.claims.exp,
            iat: data.claims.iat,
        })
    }

    fn generate_refresh_token(&self) -> String {
        let mut bytes = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut bytes);
        hex::encode(bytes)
    }

    fn hash_refresh_token(&self, token: &str) -> String {
        let digest = Sha256::digest(token.as_bytes());
        hex::encode(digest)
    }

    fn refresh_token_ttl_seconds(&self) -> i64 {
        self.refresh_ttl_seconds
    }
}
