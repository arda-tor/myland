use crate::domain::error::DomainError;
use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use myland_core::ProblemDetails;

/// HTTP error wrapper converting `DomainError` into RFC 7807 `application/problem+json`.
#[derive(Debug)]
pub struct ApiError(pub DomainError);

impl From<DomainError> for ApiError {
    fn from(value: DomainError) -> Self {
        Self(value)
    }
}

impl From<myland_core::DomainError> for ApiError {
    fn from(value: myland_core::DomainError) -> Self {
        Self(DomainError::Core(value))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, problem) = match self.0 {
            DomainError::Core(err) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ProblemDetails::unprocessable_entity(err.to_string()),
            ),
            DomainError::NotFound(detail) => {
                (StatusCode::NOT_FOUND, ProblemDetails::not_found(detail))
            }
            DomainError::Conflict(detail) => {
                (StatusCode::CONFLICT, ProblemDetails::conflict(detail))
            }
            DomainError::SetupAlreadyCompleted => (
                StatusCode::CONFLICT,
                ProblemDetails::new(
                    409,
                    "Conflict",
                    "initial setup has already been completed",
                    "setup_already_completed",
                ),
            ),
            DomainError::Unauthorized(detail) => (
                StatusCode::UNAUTHORIZED,
                ProblemDetails::unauthorized(detail),
            ),
            DomainError::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                ProblemDetails::new(
                    401,
                    "Unauthorized",
                    "invalid email or password",
                    "invalid_credentials",
                ),
            ),
            DomainError::TokenExpired => (
                StatusCode::UNAUTHORIZED,
                ProblemDetails::new(401, "Unauthorized", "token has expired", "token_expired"),
            ),
            DomainError::TokenRevoked => (
                StatusCode::UNAUTHORIZED,
                ProblemDetails::new(
                    401,
                    "Unauthorized",
                    "token has been revoked",
                    "token_revoked",
                ),
            ),
            DomainError::Forbidden(detail) => {
                (StatusCode::FORBIDDEN, ProblemDetails::forbidden(detail))
            }
            DomainError::PayloadTooLarge { max_bytes } => (
                StatusCode::PAYLOAD_TOO_LARGE,
                ProblemDetails::payload_too_large(format!(
                    "payload exceeds maximum size of {max_bytes} bytes"
                )),
            ),
            DomainError::InvalidFilePath(detail) => {
                (StatusCode::BAD_REQUEST, ProblemDetails::bad_request(detail))
            }
            DomainError::Storage(err) => {
                tracing::error!(error = %err, "storage failure");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ProblemDetails::internal_server_error("document storage error"),
                )
            }
            DomainError::Repository(err) => {
                tracing::error!(error = %err, "repository failure");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ProblemDetails::internal_server_error("persistence error"),
                )
            }
            DomainError::Internal(err) => {
                tracing::error!(error = %err, "internal failure");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ProblemDetails::internal_server_error("unexpected internal error"),
                )
            }
        };

        let mut response = (status, Json(problem)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}
