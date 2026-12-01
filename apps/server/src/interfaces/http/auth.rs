use crate::domain::error::DomainError;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use myland_core::EntityId;

/// Axum extractor enforcing a valid `Authorization: Bearer <jwt>` access token.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    /// Authenticated owner user ID.
    pub user_id: EntityId,
    /// Authenticated owner email.
    pub email: String,
}

impl AuthenticatedUser {
    fn extract_sync(parts: &Parts, state: &AppState) -> Result<Self, ApiError> {
        let header_value = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|val| val.to_str().ok())
            .ok_or_else(|| {
                ApiError(DomainError::Unauthorized(
                    "missing Authorization header".to_owned(),
                ))
            })?;

        let token = header_value
            .strip_prefix("Bearer ")
            .or_else(|| header_value.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                ApiError(DomainError::Unauthorized(
                    "Authorization header must use Bearer scheme".to_owned(),
                ))
            })?;

        let claims = state.auth.verify_access_token(token)?;
        Ok(Self {
            user_id: claims.user_id,
            email: claims.email,
        })
    }
}

impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = ApiError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(Self::extract_sync(parts, state))
    }
}
