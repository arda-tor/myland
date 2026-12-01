//! HTTP client talking to the `MyLand` VPS `/api/v1/*` endpoints.
//!
//! Handles Bearer token injection, `Idempotency-Key` headers on writes,
//! automatic single-retry token refresh on `401 Unauthorized`, and RFC 7807
//! [`ProblemDetails`] decoding.

use std::fmt;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use myland_core::{
    AuthResponse, AuthTokens, CreateDocumentRequest, CreateHabitLogRequest, CreateHabitRequest,
    CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest, CreateTransactionRequest,
    DocumentRecord, EntityId, Habit, HabitLog, HealthResponse, LoginRequest, LogoutRequest, Note,
    ProblemDetails, RefreshRequest, SetupRequest, Subscription, SyncCursor, SyncDeltaResponse,
    Task, Transaction, UpdateDocumentRequest, UpdateHabitRequest, UpdateNoteRequest,
    UpdateSubscriptionRequest, UpdateTaskRequest, UpdateTransactionRequest, UserProfile,
};
use reqwest::{Method, StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{StoredSession, TokenStore};
use crate::error::LocalError;

/// Hexagonal port abstracting all remote VPS API operations.
#[async_trait]
pub trait RemoteApi: fmt::Debug + Send + Sync {
    /// Returns the currently configured VPS base URL.
    fn base_url(&self) -> Result<String, LocalError>;

    /// Updates the VPS base URL used for subsequent requests.
    fn set_base_url(&self, base_url: &str) -> Result<(), LocalError>;

    /// Checks server liveness via `GET /api/v1/health`.
    async fn health(&self) -> Result<HealthResponse, LocalError>;

    /// Bootstraps the single-user account via `POST /api/v1/auth/setup`.
    async fn setup(&self, req: &SetupRequest) -> Result<AuthResponse, LocalError>;

    /// Signs in via `POST /api/v1/auth/login`.
    async fn login(&self, req: &LoginRequest) -> Result<AuthResponse, LocalError>;

    /// Revokes the active refresh token via `POST /api/v1/auth/logout`.
    async fn logout(&self, req: &LogoutRequest) -> Result<(), LocalError>;

    /// Fetches the authenticated user profile via `GET /api/v1/auth/me`.
    async fn me(&self) -> Result<UserProfile, LocalError>;

    /// Fetches incremental deltas via `GET /api/v1/sync`.
    async fn sync_delta(&self, since: Option<SyncCursor>) -> Result<SyncDeltaResponse, LocalError>;

    /// Creates a task via `POST /api/v1/tasks`.
    async fn create_task(&self, req: &CreateTaskRequest) -> Result<Task, LocalError>;

    /// Updates a task via `PATCH /api/v1/tasks/{id}`.
    async fn update_task(&self, id: EntityId, req: &UpdateTaskRequest) -> Result<Task, LocalError>;

    /// Soft-deletes a task via `DELETE /api/v1/tasks/{id}`.
    async fn delete_task(&self, id: EntityId) -> Result<(), LocalError>;

    /// Creates a habit via `POST /api/v1/habits`.
    async fn create_habit(&self, req: &CreateHabitRequest) -> Result<Habit, LocalError>;

    /// Updates a habit via `PATCH /api/v1/habits/{id}`.
    async fn update_habit(
        &self,
        id: EntityId,
        req: &UpdateHabitRequest,
    ) -> Result<Habit, LocalError>;

    /// Soft-deletes a habit via `DELETE /api/v1/habits/{id}`.
    async fn delete_habit(&self, id: EntityId) -> Result<(), LocalError>;

    /// Logs a habit completion via `POST /api/v1/habits/{id}/logs`.
    async fn log_habit(
        &self,
        habit_id: EntityId,
        req: &CreateHabitLogRequest,
    ) -> Result<HabitLog, LocalError>;

    /// Creates a note via `POST /api/v1/notes`.
    async fn create_note(&self, req: &CreateNoteRequest) -> Result<Note, LocalError>;

    /// Updates a note via `PATCH /api/v1/notes/{id}`.
    async fn update_note(&self, id: EntityId, req: &UpdateNoteRequest) -> Result<Note, LocalError>;

    /// Soft-deletes a note via `DELETE /api/v1/notes/{id}`.
    async fn delete_note(&self, id: EntityId) -> Result<(), LocalError>;

    /// Creates a financial transaction via `POST /api/v1/finance/transactions`.
    async fn create_transaction(
        &self,
        req: &CreateTransactionRequest,
    ) -> Result<Transaction, LocalError>;

    /// Updates a financial transaction via `PATCH /api/v1/finance/transactions/{id}`.
    async fn update_transaction(
        &self,
        id: EntityId,
        req: &UpdateTransactionRequest,
    ) -> Result<Transaction, LocalError>;

    /// Soft-deletes a financial transaction via `DELETE /api/v1/finance/transactions/{id}`.
    async fn delete_transaction(&self, id: EntityId) -> Result<(), LocalError>;

    /// Creates a recurring subscription via `POST /api/v1/finance/subscriptions`.
    async fn create_subscription(
        &self,
        req: &CreateSubscriptionRequest,
    ) -> Result<Subscription, LocalError>;

    /// Updates a recurring subscription via `PATCH /api/v1/finance/subscriptions/{id}`.
    async fn update_subscription(
        &self,
        id: EntityId,
        req: &UpdateSubscriptionRequest,
    ) -> Result<Subscription, LocalError>;

    /// Soft-deletes a recurring subscription via `DELETE /api/v1/finance/subscriptions/{id}`.
    async fn delete_subscription(&self, id: EntityId) -> Result<(), LocalError>;

    /// Creates a document record via `POST /api/v1/documents`.
    async fn create_document(
        &self,
        req: &CreateDocumentRequest,
    ) -> Result<DocumentRecord, LocalError>;

    /// Updates a document record via `PATCH /api/v1/documents/{id}`.
    async fn update_document(
        &self,
        id: EntityId,
        req: &UpdateDocumentRequest,
    ) -> Result<DocumentRecord, LocalError>;

    /// Soft-deletes a document record via `DELETE /api/v1/documents/{id}`.
    async fn delete_document(&self, id: EntityId) -> Result<(), LocalError>;
}

/// Concrete `reqwest`-backed HTTP client for the `MyLand` VPS API.
#[derive(Debug)]
pub struct ReqwestApiClient {
    http: reqwest::Client,
    base_url: RwLock<String>,
    token_store: Arc<dyn TokenStore>,
}

impl ReqwestApiClient {
    /// Creates a new HTTP API client targeting `base_url` with sensible timeouts.
    pub fn new(
        base_url: impl Into<String>,
        token_store: Arc<dyn TokenStore>,
    ) -> Result<Self, LocalError> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|err| {
                LocalError::Network(format!("failed to construct http client: {err}"))
            })?;

        Ok(Self {
            http,
            base_url: RwLock::new(normalize_base_url(&base_url.into())),
            token_store,
        })
    }

    fn endpoint(&self, path: &str) -> Result<String, LocalError> {
        let base = self.base_url()?;
        Ok(format!("{base}{path}"))
    }

    async fn send_json_unauth<Req, Res>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Req>,
        idempotent: bool,
    ) -> Result<Res, LocalError>
    where
        Req: Serialize + Sync,
        Res: for<'de> Deserialize<'de>,
    {
        let url = self.endpoint(path)?;
        let mut req_builder = self.http.request(method, &url);
        if idempotent {
            req_builder = req_builder.header("Idempotency-Key", Uuid::new_v4().to_string());
        }
        if let Some(payload) = body {
            req_builder = req_builder.json(payload);
        }
        let resp = req_builder
            .send()
            .await
            .map_err(|err| LocalError::Network(err.to_string()))?;
        decode_json_response(resp).await
    }

    async fn send_json_auth<Req, Res>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Req>,
        idempotent: bool,
    ) -> Result<Res, LocalError>
    where
        Req: Serialize + Sync,
        Res: for<'de> Deserialize<'de>,
    {
        let idempotency_key = if idempotent {
            Some(Uuid::new_v4().to_string())
        } else {
            None
        };

        let first_attempt = self
            .execute_auth_request(method.clone(), path, body, idempotency_key.as_deref())
            .await?;

        if first_attempt.status() == StatusCode::UNAUTHORIZED && self.try_refresh_tokens().await? {
            let retry = self
                .execute_auth_request(method, path, body, idempotency_key.as_deref())
                .await?;
            return decode_json_response(retry).await;
        }

        decode_json_response(first_attempt).await
    }

    async fn send_empty_auth<Req>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Req>,
        idempotent: bool,
    ) -> Result<(), LocalError>
    where
        Req: Serialize + Sync,
    {
        let idempotency_key = if idempotent {
            Some(Uuid::new_v4().to_string())
        } else {
            None
        };

        let first_attempt = self
            .execute_auth_request(method.clone(), path, body, idempotency_key.as_deref())
            .await?;

        if first_attempt.status() == StatusCode::UNAUTHORIZED && self.try_refresh_tokens().await? {
            let retry = self
                .execute_auth_request(method, path, body, idempotency_key.as_deref())
                .await?;
            return decode_empty_response(retry).await;
        }

        decode_empty_response(first_attempt).await
    }

    async fn execute_auth_request<Req>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Req>,
        idempotency_key: Option<&str>,
    ) -> Result<reqwest::Response, LocalError>
    where
        Req: Serialize + Sync,
    {
        let session = self.token_store.load()?.ok_or(LocalError::Unauthorized)?;
        let url = self.endpoint(path)?;
        let mut req_builder = self
            .http
            .request(method, &url)
            .bearer_auth(&session.access_token);
        if let Some(key) = idempotency_key {
            req_builder = req_builder.header("Idempotency-Key", key);
        }
        if let Some(payload) = body {
            req_builder = req_builder.json(payload);
        }
        req_builder
            .send()
            .await
            .map_err(|err| LocalError::Network(err.to_string()))
    }

    /// Exchanges the stored refresh token for a fresh token pair when an access token expires.
    async fn try_refresh_tokens(&self) -> Result<bool, LocalError> {
        let Some(existing) = self.token_store.load()? else {
            return Ok(false);
        };
        if existing.refresh_token.trim().is_empty() {
            return Ok(false);
        }

        let url = self.endpoint("/api/v1/auth/refresh")?;
        let resp = self
            .http
            .post(&url)
            .json(&RefreshRequest {
                refresh_token: existing.refresh_token.clone(),
            })
            .send()
            .await
            .map_err(|err| LocalError::Network(err.to_string()))?;

        if !resp.status().is_success() {
            return Ok(false);
        }

        let bytes = resp
            .bytes()
            .await
            .map_err(|err| LocalError::Network(err.to_string()))?;
        let tokens = parse_refresh_tokens(&bytes)?;
        let expires_at = compute_expiry(tokens.expires_in_seconds);
        let updated = StoredSession {
            server_url: existing.server_url,
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            access_expires_at: expires_at,
        };
        self.token_store.save(&updated)?;
        Ok(true)
    }
}

#[async_trait]
impl RemoteApi for ReqwestApiClient {
    fn base_url(&self) -> Result<String, LocalError> {
        let guard = self
            .base_url
            .read()
            .map_err(|err| LocalError::Storage(format!("base_url lock poisoned: {err}")))?;
        Ok(guard.clone())
    }

    fn set_base_url(&self, base_url: &str) -> Result<(), LocalError> {
        let mut guard = self
            .base_url
            .write()
            .map_err(|err| LocalError::Storage(format!("base_url lock poisoned: {err}")))?;
        *guard = normalize_base_url(base_url);
        Ok(())
    }

    async fn health(&self) -> Result<HealthResponse, LocalError> {
        self.send_json_unauth::<(), HealthResponse>(Method::GET, "/api/v1/health", None, false)
            .await
    }

    async fn setup(&self, req: &SetupRequest) -> Result<AuthResponse, LocalError> {
        self.send_json_unauth(Method::POST, "/api/v1/auth/setup", Some(req), true)
            .await
    }

    async fn login(&self, req: &LoginRequest) -> Result<AuthResponse, LocalError> {
        self.send_json_unauth(Method::POST, "/api/v1/auth/login", Some(req), false)
            .await
    }

    async fn logout(&self, req: &LogoutRequest) -> Result<(), LocalError> {
        self.send_empty_auth(Method::POST, "/api/v1/auth/logout", Some(req), false)
            .await
    }

    async fn me(&self) -> Result<UserProfile, LocalError> {
        self.send_json_auth::<(), UserProfile>(Method::GET, "/api/v1/auth/me", None, false)
            .await
    }

    async fn sync_delta(&self, since: Option<SyncCursor>) -> Result<SyncDeltaResponse, LocalError> {
        let path = match since {
            Some(cursor) => {
                let encoded = encode_query_timestamp(&cursor.as_datetime().to_rfc3339());
                format!("/api/v1/sync?since={encoded}")
            }
            None => "/api/v1/sync".to_owned(),
        };
        self.send_json_auth::<(), SyncDeltaResponse>(Method::GET, &path, None, false)
            .await
    }

    async fn create_task(&self, req: &CreateTaskRequest) -> Result<Task, LocalError> {
        self.send_json_auth(Method::POST, "/api/v1/tasks", Some(req), true)
            .await
    }

    async fn update_task(&self, id: EntityId, req: &UpdateTaskRequest) -> Result<Task, LocalError> {
        self.send_json_auth(
            Method::PATCH,
            &format!("/api/v1/tasks/{id}"),
            Some(req),
            true,
        )
        .await
    }

    async fn delete_task(&self, id: EntityId) -> Result<(), LocalError> {
        self.send_empty_auth::<()>(Method::DELETE, &format!("/api/v1/tasks/{id}"), None, true)
            .await
    }

    async fn create_habit(&self, req: &CreateHabitRequest) -> Result<Habit, LocalError> {
        self.send_json_auth(Method::POST, "/api/v1/habits", Some(req), true)
            .await
    }

    async fn update_habit(
        &self,
        id: EntityId,
        req: &UpdateHabitRequest,
    ) -> Result<Habit, LocalError> {
        self.send_json_auth(
            Method::PATCH,
            &format!("/api/v1/habits/{id}"),
            Some(req),
            true,
        )
        .await
    }

    async fn delete_habit(&self, id: EntityId) -> Result<(), LocalError> {
        self.send_empty_auth::<()>(Method::DELETE, &format!("/api/v1/habits/{id}"), None, true)
            .await
    }

    async fn log_habit(
        &self,
        habit_id: EntityId,
        req: &CreateHabitLogRequest,
    ) -> Result<HabitLog, LocalError> {
        self.send_json_auth(
            Method::POST,
            &format!("/api/v1/habits/{habit_id}/logs"),
            Some(req),
            true,
        )
        .await
    }

    async fn create_note(&self, req: &CreateNoteRequest) -> Result<Note, LocalError> {
        self.send_json_auth(Method::POST, "/api/v1/notes", Some(req), true)
            .await
    }

    async fn update_note(&self, id: EntityId, req: &UpdateNoteRequest) -> Result<Note, LocalError> {
        self.send_json_auth(
            Method::PATCH,
            &format!("/api/v1/notes/{id}"),
            Some(req),
            true,
        )
        .await
    }

    async fn delete_note(&self, id: EntityId) -> Result<(), LocalError> {
        self.send_empty_auth::<()>(Method::DELETE, &format!("/api/v1/notes/{id}"), None, true)
            .await
    }

    async fn create_transaction(
        &self,
        req: &CreateTransactionRequest,
    ) -> Result<Transaction, LocalError> {
        self.send_json_auth(
            Method::POST,
            "/api/v1/finance/transactions",
            Some(req),
            true,
        )
        .await
    }

    async fn update_transaction(
        &self,
        id: EntityId,
        req: &UpdateTransactionRequest,
    ) -> Result<Transaction, LocalError> {
        self.send_json_auth(
            Method::PATCH,
            &format!("/api/v1/finance/transactions/{id}"),
            Some(req),
            true,
        )
        .await
    }

    async fn delete_transaction(&self, id: EntityId) -> Result<(), LocalError> {
        self.send_empty_auth::<()>(
            Method::DELETE,
            &format!("/api/v1/finance/transactions/{id}"),
            None,
            true,
        )
        .await
    }

    async fn create_subscription(
        &self,
        req: &CreateSubscriptionRequest,
    ) -> Result<Subscription, LocalError> {
        self.send_json_auth(
            Method::POST,
            "/api/v1/finance/subscriptions",
            Some(req),
            true,
        )
        .await
    }

    async fn update_subscription(
        &self,
        id: EntityId,
        req: &UpdateSubscriptionRequest,
    ) -> Result<Subscription, LocalError> {
        self.send_json_auth(
            Method::PATCH,
            &format!("/api/v1/finance/subscriptions/{id}"),
            Some(req),
            true,
        )
        .await
    }

    async fn delete_subscription(&self, id: EntityId) -> Result<(), LocalError> {
        self.send_empty_auth::<()>(
            Method::DELETE,
            &format!("/api/v1/finance/subscriptions/{id}"),
            None,
            true,
        )
        .await
    }

    async fn create_document(
        &self,
        req: &CreateDocumentRequest,
    ) -> Result<DocumentRecord, LocalError> {
        self.send_json_auth(Method::POST, "/api/v1/documents", Some(req), true)
            .await
    }

    async fn update_document(
        &self,
        id: EntityId,
        req: &UpdateDocumentRequest,
    ) -> Result<DocumentRecord, LocalError> {
        self.send_json_auth(
            Method::PATCH,
            &format!("/api/v1/documents/{id}"),
            Some(req),
            true,
        )
        .await
    }

    async fn delete_document(&self, id: EntityId) -> Result<(), LocalError> {
        self.send_empty_auth::<()>(
            Method::DELETE,
            &format!("/api/v1/documents/{id}"),
            None,
            true,
        )
        .await
    }
}

fn normalize_base_url(raw: &str) -> String {
    raw.trim().trim_end_matches('/').to_owned()
}

fn encode_query_timestamp(ts: &str) -> String {
    ts.replace('+', "%2B").replace(':', "%3A")
}

fn compute_expiry(expires_in_seconds: i64) -> Option<DateTime<Utc>> {
    if expires_in_seconds > 0 {
        Some(Utc::now() + ChronoDuration::seconds(expires_in_seconds))
    } else {
        None
    }
}

fn parse_refresh_tokens(bytes: &[u8]) -> Result<AuthTokens, LocalError> {
    if let Ok(tokens) = serde_json::from_slice::<AuthTokens>(bytes) {
        return Ok(tokens);
    }
    if let Ok(auth) = serde_json::from_slice::<AuthResponse>(bytes) {
        return Ok(auth.tokens);
    }
    Err(LocalError::Network(
        "unexpected payload returned by /api/v1/auth/refresh".to_owned(),
    ))
}

async fn decode_json_response<T: for<'de> Deserialize<'de>>(
    resp: reqwest::Response,
) -> Result<T, LocalError> {
    let status = resp.status();
    let bytes = resp
        .bytes()
        .await
        .map_err(|err| LocalError::Network(err.to_string()))?;

    if status.is_success() {
        return serde_json::from_slice::<T>(&bytes).map_err(|err| {
            LocalError::Network(format!("failed to decode server JSON response: {err}"))
        });
    }

    Err(map_error_status(status, &bytes))
}

async fn decode_empty_response(resp: reqwest::Response) -> Result<(), LocalError> {
    let status = resp.status();
    if status.is_success() {
        return Ok(());
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|err| LocalError::Network(err.to_string()))?;
    Err(map_error_status(status, &bytes))
}

fn map_error_status(status: StatusCode, body: &[u8]) -> LocalError {
    if status == StatusCode::UNAUTHORIZED {
        return LocalError::Unauthorized;
    }
    if status == StatusCode::NOT_FOUND {
        return LocalError::NotFound;
    }
    if let Ok(problem) = serde_json::from_slice::<ProblemDetails>(body) {
        return LocalError::ServerProblem(Box::new(problem));
    }
    let fallback_detail = String::from_utf8_lossy(body).trim().to_owned();
    let detail = if fallback_detail.is_empty() {
        status
            .canonical_reason()
            .unwrap_or("request failed")
            .to_owned()
    } else {
        fallback_detail
    };
    LocalError::ServerProblem(Box::new(ProblemDetails::new(
        status.as_u16(),
        status.canonical_reason().unwrap_or("HTTP Error"),
        detail,
        "http_error",
    )))
}
