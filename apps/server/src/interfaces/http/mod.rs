//! HTTP interface layer (Axum 0.8 router, extractors, handlers, middleware, `OpenAPI`).

pub mod auth;
pub mod error;
pub mod handlers;
pub mod idempotency;
pub mod openapi;
pub mod router;
pub mod state;

pub use router::build_router;
pub use state::AppState;
