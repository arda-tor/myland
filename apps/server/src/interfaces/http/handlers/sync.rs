use crate::interfaces::http::auth::AuthenticatedUser;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::Json;
use axum::extract::{Query, State};
use chrono::{DateTime, Utc};
use myland_core::{DashboardSummary, ProblemDetails, SyncDeltaResponse};
use serde::Deserialize;
use utoipa::IntoParams;

/// Query parameters for incremental delta synchronization.
#[derive(Debug, Deserialize, IntoParams)]
pub struct SyncQuery {
    /// RFC 3339 UTC watermark from a previous sync response.
    pub since: Option<DateTime<Utc>>,
}

/// Incremental delta synchronization across all 7 domain entity tables.
#[utoipa::path(
    get,
    path = "/api/v1/sync",
    tag = "sync",
    params(SyncQuery),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Incremental delta payload", body = SyncDeltaResponse),
        (status = 401, description = "Unauthorized", body = ProblemDetails)
    )
)]
pub async fn sync_delta(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Query(query): Query<SyncQuery>,
) -> Result<Json<SyncDeltaResponse>, ApiError> {
    let delta = state.sync.get_delta(query.since).await?;
    Ok(Json(delta))
}

/// Cross-module dashboard summary and upcoming reminders.
#[utoipa::path(
    get,
    path = "/api/v1/dashboard/summary",
    tag = "dashboard",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Dashboard summary", body = DashboardSummary),
        (status = 401, description = "Unauthorized", body = ProblemDetails)
    )
)]
pub async fn dashboard_summary(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<DashboardSummary>, ApiError> {
    let summary = state.dashboard.get_summary().await?;
    Ok(Json(summary))
}
