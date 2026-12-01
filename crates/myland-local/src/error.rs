//! Error types for the local desktop cache, HTTP client, and sync engine.

use myland_core::{DomainError, ProblemDetails};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Unified error type returned by `myland-local` operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LocalError {
    /// A write operation was attempted while offline or the VPS could not be reached.
    #[error("offline read-only mode: write operations require an active server connection")]
    OfflineReadOnly,

    /// Authentication credentials are missing, expired, or rejected by the server.
    #[error("unauthorized: please sign in again")]
    Unauthorized,

    /// Network transport or connectivity failure communicating with the VPS.
    #[error("network error: {0}")]
    Network(String),

    /// Local SQLite cache or token persistence failure.
    #[error("local storage error: {0}")]
    Storage(String),

    /// Input failed client-side or domain validation before sending to the VPS.
    #[error("validation error: {0}")]
    Validation(String),

    /// Requested entity does not exist.
    #[error("resource not found")]
    NotFound,

    /// Structured RFC 7807 error returned by the VPS server.
    #[error("server problem ({}): {}", .0.status, .0.title)]
    ServerProblem(Box<ProblemDetails>),
}

impl LocalError {
    /// Returns a stable machine-readable error code for IPC and UI handling.
    pub fn code(&self) -> &str {
        match self {
            Self::OfflineReadOnly => "offline_read_only",
            Self::Unauthorized => "unauthorized",
            Self::Network(_) => "network_error",
            Self::Storage(_) => "storage_error",
            Self::Validation(_) => "validation_error",
            Self::NotFound => "not_found",
            Self::ServerProblem(problem) => problem.code.as_deref().unwrap_or("server_problem"),
        }
    }

    /// Converts this error into a serializable payload suitable for Tauri IPC commands.
    pub fn to_ipc_error(&self) -> LocalErrorPayload {
        LocalErrorPayload {
            code: self.code().to_owned(),
            message: self.to_string(),
            offline_read_only: matches!(self, Self::OfflineReadOnly),
            status: match self {
                Self::ServerProblem(problem) => Some(problem.status),
                Self::Unauthorized => Some(401),
                Self::NotFound => Some(404),
                Self::Validation(_) => Some(400),
                _ => None,
            },
        }
    }
}

impl From<DomainError> for LocalError {
    fn from(value: DomainError) -> Self {
        match value {
            DomainError::Validation(msg) | DomainError::InvalidValue(msg) => Self::Validation(msg),
            DomainError::CurrencyMismatch { expected, actual } => Self::Validation(format!(
                "currency mismatch: expected {expected}, got {actual}"
            )),
            DomainError::Overflow => Self::Validation("monetary arithmetic overflow".to_owned()),
        }
    }
}

/// JSON-serializable error payload returned across IPC boundaries (e.g., Tauri commands).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalErrorPayload {
    /// Machine-readable error code.
    pub code: String,
    /// Human-readable error message.
    pub message: String,
    /// Whether the failure occurred due to offline read-only write protection.
    pub offline_read_only: bool,
    /// Optional HTTP status code if originating from the VPS.
    pub status: Option<u16>,
}
