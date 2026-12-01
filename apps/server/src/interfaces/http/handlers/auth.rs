use crate::interfaces::http::auth::AuthenticatedUser;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use myland_core::{
    AuthResponse, AuthTokens, LoginRequest, LogoutRequest, ProblemDetails, RefreshRequest,
    SetupRequest, UserProfile,
};

/// One-time single-user bootstrap setup.
#[utoipa::path(
    post,
    path = "/api/v1/auth/setup",
    tag = "auth",
    request_body = SetupRequest,
    responses(
        (status = 201, description = "Owner account created", body = AuthResponse),
        (status = 409, description = "Setup already completed", body = ProblemDetails),
        (status = 422, description = "Validation error", body = ProblemDetails)
    )
)]
pub async fn setup(
    State(state): State<AppState>,
    Json(req): Json<SetupRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), ApiError> {
    let response = state.auth.setup(req).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

/// Sign in with email and password.
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Authenticated", body = AuthResponse),
        (status = 401, description = "Invalid credentials", body = ProblemDetails)
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let response = state.auth.login(req).await?;
    Ok(Json(response))
}

/// Rotate a refresh token and issue a fresh token pair.
#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "auth",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Rotated token pair", body = AuthTokens),
        (status = 401, description = "Invalid, expired, or revoked token", body = ProblemDetails)
    )
)]
pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<AuthTokens>, ApiError> {
    let tokens = state.auth.refresh(req).await?;
    Ok(Json(tokens))
}

/// Revoke a refresh token on logout.
#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "auth",
    request_body = LogoutRequest,
    responses(
        (status = 204, description = "Logged out")
    )
)]
pub async fn logout(
    State(state): State<AppState>,
    Json(req): Json<LogoutRequest>,
) -> Result<StatusCode, ApiError> {
    state.auth.logout(req).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Fetch the authenticated user's profile.
#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "auth",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Authenticated profile", body = UserProfile),
        (status = 401, description = "Unauthorized", body = ProblemDetails)
    )
)]
pub async fn me(
    user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<UserProfile>, ApiError> {
    let profile = state.auth.me(user.user_id).await?;
    Ok(Json(profile))
}
