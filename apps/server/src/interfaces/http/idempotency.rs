use crate::domain::entities::IdempotencyRecord;
use crate::interfaces::http::state::AppState;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::Utc;

const IDEMPOTENCY_HEADER: &str = "idempotency-key";
const MAX_CACHED_BODY_BYTES: usize = 1024 * 1024;

/// Middleware supporting `Idempotency-Key` replay protection on authenticated `POST` requests.
pub async fn idempotency_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    if req.method() != Method::POST {
        return next.run(req).await;
    }

    let Some(key) = req
        .headers()
        .get(IDEMPOTENCY_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .map(str::to_owned)
    else {
        return next.run(req).await;
    };

    let Some(user_id) = extract_bearer_user_id(&state, &req) else {
        return next.run(req).await;
    };

    let method = req.method().as_str().to_owned();
    let path = req.uri().path().to_owned();

    if let Ok(Some(cached)) = state.idempotency.find(user_id, &key, &method, &path).await {
        let status = StatusCode::from_u16(cached.status_code).unwrap_or(StatusCode::OK);
        let mut resp = (status, cached.response_body).into_response();
        resp.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        resp.headers_mut().insert(
            header::HeaderName::from_static("idempotency-replayed"),
            HeaderValue::from_static("true"),
        );
        return resp;
    }

    let response = next.run(req).await;
    let status = response.status();
    if !status.is_success() {
        return response;
    }

    let (parts, body) = response.into_parts();
    let Ok(bytes) = to_bytes(body, MAX_CACHED_BODY_BYTES).await else {
        return Response::from_parts(parts, Body::empty());
    };

    if let Ok(body_str) = String::from_utf8(bytes.to_vec()) {
        let record = IdempotencyRecord {
            key,
            user_id,
            method,
            path,
            status_code: status.as_u16(),
            response_body: body_str,
            created_at: Utc::now(),
        };
        let _ = state.idempotency.save(&record).await;
    }

    Response::from_parts(parts, Body::from(bytes))
}

fn extract_bearer_user_id(state: &AppState, req: &Request) -> Option<myland_core::EntityId> {
    let header_value = req.headers().get(header::AUTHORIZATION)?.to_str().ok()?;
    let token = header_value
        .strip_prefix("Bearer ")
        .or_else(|| header_value.strip_prefix("bearer "))?
        .trim();
    state
        .auth
        .verify_access_token(token)
        .ok()
        .map(|claims| claims.user_id)
}
