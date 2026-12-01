use thiserror::Error;

/// Pure domain and application error taxonomy for `myland-server`.
#[derive(Debug, Error)]
pub enum DomainError {
    /// Error propagated from `myland-core`.
    #[error(transparent)]
    Core(#[from] myland_core::DomainError),

    /// Requested entity does not exist or has been deleted.
    #[error("not found: {0}")]
    NotFound(String),

    /// Operation conflicts with current state.
    #[error("conflict: {0}")]
    Conflict(String),

    /// Initial single-user setup has already been completed.
    #[error("initial setup has already been completed")]
    SetupAlreadyCompleted,

    /// Missing or malformed authentication credentials.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// Email or password did not match.
    #[error("invalid email or password")]
    InvalidCredentials,

    /// Access or refresh token has expired.
    #[error("token has expired")]
    TokenExpired,

    /// Refresh token was already revoked (possible reuse).
    #[error("token has been revoked")]
    TokenRevoked,

    /// Caller lacks permission for this action.
    #[error("forbidden: {0}")]
    Forbidden(String),

    /// Uploaded file exceeded maximum allowed byte size.
    #[error("payload exceeds maximum size of {max_bytes} bytes")]
    PayloadTooLarge {
        /// Configured upload limit in bytes.
        max_bytes: u64,
    },

    /// Rejected unsafe or invalid filename/path.
    #[error("invalid file path: {0}")]
    InvalidFilePath(String),

    /// Blob storage failure.
    #[error("storage error: {0}")]
    Storage(String),

    /// Persistence repository failure.
    #[error("repository error: {0}")]
    Repository(String),

    /// Unexpected internal error.
    #[error("internal error: {0}")]
    Internal(String),
}
