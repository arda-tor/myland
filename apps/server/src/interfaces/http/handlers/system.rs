use crate::interfaces::http::openapi::ApiDoc;
use axum::Json;
use chrono::Utc;
use myland_core::HealthResponse;
use utoipa::OpenApi;

/// Service liveness and version check.
#[utoipa::path(
    get,
    path = "/api/v1/health",
    tag = "system",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse)
    )
)]
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        timestamp: Utc::now(),
    })
}

/// Returns the live `OpenAPI` 3.1 specification as JSON.
pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
