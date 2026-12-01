use chrono::{DateTime, Utc};
use myland_core::{EntityId, UserProfile};
use std::fmt;

/// Owner user account stored in the server database.
#[derive(Clone, PartialEq, Eq)]
pub struct User {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Normalized lowercase email address.
    pub email: String,
    /// Display name.
    pub display_name: String,
    /// Argon2id PHC password hash string.
    pub password_hash: String,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Converts to a safe public `UserProfile` without password hash.
    pub fn to_profile(&self) -> UserProfile {
        UserProfile {
            id: self.id,
            email: self.email.clone(),
            display_name: self.display_name.clone(),
            created_at: self.created_at,
        }
    }
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("User")
            .field("id", &self.id)
            .field("email", &self.email)
            .field("display_name", &self.display_name)
            .field("password_hash", &"[REDACTED]")
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

/// Persisted rotating refresh token hash record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshTokenRecord {
    /// Unique token record ID.
    pub id: EntityId,
    /// Owner user ID.
    pub user_id: EntityId,
    /// Hex-encoded `SHA-256` hash of the opaque refresh token.
    pub token_hash: String,
    /// Expiration timestamp (UTC).
    pub expires_at: DateTime<Utc>,
    /// Revocation timestamp if rotated or logged out.
    pub revoked_at: Option<DateTime<Utc>>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
}

/// Cached response for `Idempotency-Key` replay protection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdempotencyRecord {
    /// Client-supplied idempotency key.
    pub key: String,
    /// Authenticated user ID.
    pub user_id: EntityId,
    /// HTTP method (`POST`, `PUT`, etc.).
    pub method: String,
    /// Request URI path.
    pub path: String,
    /// Stored HTTP status code.
    pub status_code: u16,
    /// Stored JSON response payload.
    pub response_body: String,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
}

/// Verified JWT access token claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessTokenClaims {
    /// Authenticated user ID (`sub`).
    pub user_id: EntityId,
    /// User email address.
    pub email: String,
    /// Expiration Unix timestamp (seconds).
    pub exp: i64,
    /// Issued-at Unix timestamp (seconds).
    pub iat: i64,
}

/// Metadata produced when storing a document binary in a `BlobStore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedBlob {
    /// Byte length of the stored file.
    pub size_bytes: i64,
    /// Lowercase hex `SHA-256` digest.
    pub sha256: String,
}
