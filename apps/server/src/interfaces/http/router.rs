use crate::interfaces::http::handlers::{auth, documents, finance, notes, sync, system, tasks};
use crate::interfaces::http::idempotency::idempotency_middleware;
use crate::interfaces::http::state::AppState;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, HeaderValue, Method, header};
use axum::middleware;
use axum::routing::{delete, get, post, put};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

/// Total HTTP body limit (26 MiB = 25 MiB document payload + multipart framing overhead).
const MAX_HTTP_BODY_BYTES: usize = 26 * 1024 * 1024;

/// Constructs the complete Axum 0.8 HTTP router with middleware layers.
pub fn build_router(state: AppState) -> Router {
    let cors = build_cors_layer(&state.cors_origins);
    let x_request_id = HeaderName::from_static("x-request-id");

    Router::new()
        // System & OpenAPI
        .route("/api/v1/health", get(system::health))
        .route("/api/v1/openapi.json", get(system::openapi_json))
        // Auth
        .route("/api/v1/auth/setup", post(auth::setup))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/refresh", post(auth::refresh))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/me", get(auth::me))
        // Sync & Dashboard
        .route("/api/v1/sync", get(sync::sync_delta))
        .route("/api/v1/dashboard/summary", get(sync::dashboard_summary))
        // Tasks & Habits
        .route("/api/v1/tasks", get(tasks::list_tasks).post(tasks::create_task))
        .route(
            "/api/v1/tasks/{id}",
            get(tasks::get_task)
                .patch(tasks::update_task)
                .put(tasks::update_task)
                .delete(tasks::delete_task),
        )
        .route("/api/v1/habits", get(tasks::list_habits).post(tasks::create_habit))
        .route(
            "/api/v1/habits/{id}",
            get(tasks::get_habit)
                .patch(tasks::update_habit)
                .put(tasks::update_habit)
                .delete(tasks::delete_habit),
        )
        .route(
            "/api/v1/habits/{id}/logs",
            get(tasks::list_habit_logs).post(tasks::log_habit),
        )
        .route(
            "/api/v1/habits/{id}/logs/{log_id}",
            delete(tasks::delete_habit_log),
        )
        // Notes
        .route("/api/v1/notes", get(notes::list_notes).post(notes::create_note))
        .route(
            "/api/v1/notes/{id}",
            get(notes::get_note)
                .patch(notes::update_note)
                .put(notes::update_note)
                .delete(notes::delete_note),
        )
        // Finance
        .route(
            "/api/v1/finance/transactions",
            get(finance::list_transactions).post(finance::create_transaction),
        )
        .route(
            "/api/v1/finance/transactions/{id}",
            get(finance::get_transaction)
                .patch(finance::update_transaction)
                .put(finance::update_transaction)
                .delete(finance::delete_transaction),
        )
        .route(
            "/api/v1/finance/subscriptions",
            get(finance::list_subscriptions).post(finance::create_subscription),
        )
        .route(
            "/api/v1/finance/subscriptions/{id}",
            get(finance::get_subscription)
                .patch(finance::update_subscription)
                .put(finance::update_subscription)
                .delete(finance::delete_subscription),
        )
        // Documents
        .route(
            "/api/v1/documents",
            get(documents::list_documents).post(documents::create_document),
        )
        .route(
            "/api/v1/documents/{id}",
            get(documents::get_document)
                .patch(documents::update_document)
                .put(documents::update_document)
                .delete(documents::delete_document),
        )
        .route(
            "/api/v1/documents/{id}/file",
            put(documents::upload_document_file)
                .post(documents::upload_document_file)
                .get(documents::download_document_file),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            idempotency_middleware,
        ))
        .layer(DefaultBodyLimit::max(MAX_HTTP_BODY_BYTES))
        .layer(RequestBodyLimitLayer::new(MAX_HTTP_BODY_BYTES))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .with_state(state)
}

fn build_cors_layer(origins: &[String]) -> CorsLayer {
    let parsed: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();

    let allow_origin = if parsed.is_empty() {
        AllowOrigin::any()
    } else {
        AllowOrigin::list(parsed)
    };

    CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("idempotency-key"),
            HeaderName::from_static("x-request-id"),
        ])
        .expose_headers([
            HeaderName::from_static("x-request-id"),
            HeaderName::from_static("idempotency-replayed"),
        ])
}
