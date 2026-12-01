//! `MyLandLocalEngine`: coordinates the VPS API client, local SQLite WAL/FTS5 cache,
//! session token store, and strict `Online` vs `OfflineReadOnly` write protection.

use std::sync::{Arc, RwLock};

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use myland_core::{
    AuthResponse, CreateDocumentRequest, CreateHabitLogRequest, CreateHabitRequest,
    CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest, CreateTransactionRequest,
    DashboardSummary, DocumentRecord, DomainValidate, EntityId, Habit, HabitLog, LoginRequest,
    LogoutRequest, Note, SearchHit, SetupRequest, Subscription, SyncCursor, Task, Transaction,
    UpdateDocumentRequest, UpdateHabitRequest, UpdateNoteRequest, UpdateSubscriptionRequest,
    UpdateTaskRequest, UpdateTransactionRequest, UserProfile,
};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::auth::{StoredSession, TokenStore};
use crate::cache::SqliteCache;
use crate::client::RemoteApi;
use crate::error::LocalError;

/// Connectivity mode enforced by [`MyLandLocalEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectivityState {
    /// Connected to the VPS; reads use cache and writes commit to VPS then cache.
    Online,
    /// VPS unreachable; reads and FTS5 search work from SQLite cache, writes are blocked.
    OfflineReadOnly,
}

/// Snapshot of connectivity, sync cursor, and authentication state for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStatus {
    /// Current connectivity mode (`online` or `offline_read_only`).
    pub connectivity: ConnectivityState,
    /// Last server watermark received from `/api/v1/sync`.
    pub last_cursor: Option<SyncCursor>,
    /// Local UTC timestamp of the last successful sync.
    pub last_synced_at: Option<DateTime<Utc>>,
    /// Configured VPS server URL.
    pub server_url: String,
    /// Whether a session token is currently stored locally.
    pub authenticated: bool,
}

/// Core desktop engine implementing offline read-only cache with online-only VPS writes.
#[derive(Debug)]
pub struct MyLandLocalEngine {
    cache: Arc<SqliteCache>,
    token_store: Arc<dyn TokenStore>,
    remote: Arc<dyn RemoteApi>,
    connectivity: RwLock<ConnectivityState>,
}

impl MyLandLocalEngine {
    /// Constructs a new local engine from its hexagonal ports.
    pub fn new(
        cache: Arc<SqliteCache>,
        token_store: Arc<dyn TokenStore>,
        remote: Arc<dyn RemoteApi>,
    ) -> Self {
        Self {
            cache,
            token_store,
            remote,
            connectivity: RwLock::new(ConnectivityState::Online),
        }
    }

    /// Returns the current [`ConnectivityState`].
    pub fn connectivity(&self) -> ConnectivityState {
        self.connectivity
            .read()
            .map_or(ConnectivityState::OfflineReadOnly, |guard| *guard)
    }

    fn set_connectivity(&self, state: ConnectivityState) {
        if let Ok(mut guard) = self.connectivity.write() {
            *guard = state;
        }
    }

    /// Returns a complete [`SyncStatus`] snapshot for display in the desktop shell.
    pub fn sync_status(&self) -> Result<SyncStatus, LocalError> {
        let authenticated = self.token_store.load()?.is_some();
        Ok(SyncStatus {
            connectivity: self.connectivity(),
            last_cursor: self.cache.sync_cursor()?,
            last_synced_at: self.cache.last_synced_at()?,
            server_url: self.remote.base_url()?,
            authenticated,
        })
    }

    /// Updates the configured VPS server URL.
    pub fn set_server_url(&self, server_url: &str) -> Result<SyncStatus, LocalError> {
        let trimmed = server_url.trim();
        if trimmed.is_empty() {
            return Err(LocalError::Validation(
                "server_url must not be empty".to_owned(),
            ));
        }
        self.remote.set_base_url(trimmed)?;
        if let Some(mut session) = self.token_store.load()? {
            trimmed
                .trim_end_matches('/')
                .clone_into(&mut session.server_url);
            self.token_store.save(&session)?;
        }
        self.sync_status()
    }

    // -----------------------------------------------------------------------
    // Authentication
    // -----------------------------------------------------------------------

    /// Creates the initial single-user owner account on the VPS and persists tokens locally.
    pub async fn setup(&self, req: &SetupRequest) -> Result<AuthResponse, LocalError> {
        req.validate_domain()?;
        let response = match self.remote.setup(req).await {
            Ok(resp) => resp,
            Err(LocalError::Network(msg)) => {
                self.set_connectivity(ConnectivityState::OfflineReadOnly);
                warn!(error = %msg, "setup failed because VPS is unreachable");
                return Err(LocalError::OfflineReadOnly);
            }
            Err(err) => return Err(err),
        };
        self.persist_auth_response(&response)?;
        self.set_connectivity(ConnectivityState::Online);
        Ok(response)
    }

    /// Signs in against the VPS, stores tokens locally, and marks connectivity online.
    pub async fn login(&self, req: &LoginRequest) -> Result<AuthResponse, LocalError> {
        req.validate_domain()?;
        let response = match self.remote.login(req).await {
            Ok(resp) => resp,
            Err(LocalError::Network(msg)) => {
                self.set_connectivity(ConnectivityState::OfflineReadOnly);
                warn!(error = %msg, "login failed because VPS is unreachable");
                return Err(LocalError::OfflineReadOnly);
            }
            Err(err) => return Err(err),
        };
        self.persist_auth_response(&response)?;
        self.set_connectivity(ConnectivityState::Online);
        Ok(response)
    }

    /// Signs out, best-effort revoking the refresh token on the VPS and clearing local tokens.
    pub async fn logout(&self, clear_local_cache: bool) -> Result<(), LocalError> {
        if let Some(session) = self.token_store.load()? {
            let _ = self
                .remote
                .logout(&LogoutRequest {
                    refresh_token: session.refresh_token,
                })
                .await;
        }
        self.token_store.clear()?;
        if clear_local_cache {
            self.cache.clear_all()?;
        }
        Ok(())
    }

    /// Returns the authenticated user's profile from the VPS when online.
    pub async fn me(&self) -> Result<UserProfile, LocalError> {
        match self.remote.me().await {
            Ok(profile) => {
                self.set_connectivity(ConnectivityState::Online);
                Ok(profile)
            }
            Err(LocalError::Network(msg)) => {
                self.set_connectivity(ConnectivityState::OfflineReadOnly);
                warn!(error = %msg, "profile fetch failed; switched to offline read-only");
                Err(LocalError::OfflineReadOnly)
            }
            Err(err) => Err(err),
        }
    }

    fn persist_auth_response(&self, resp: &AuthResponse) -> Result<(), LocalError> {
        let expires_at = if resp.tokens.expires_in_seconds > 0 {
            Some(Utc::now() + ChronoDuration::seconds(resp.tokens.expires_in_seconds))
        } else {
            None
        };
        let session = StoredSession {
            server_url: self.remote.base_url()?,
            access_token: resp.tokens.access_token.clone(),
            refresh_token: resp.tokens.refresh_token.clone(),
            access_expires_at: expires_at,
        };
        self.token_store.save(&session)
    }

    // -----------------------------------------------------------------------
    // Bootstrap & Delta Sync
    // -----------------------------------------------------------------------

    /// Initializes desktop connectivity and pulls the latest delta from the VPS.
    ///
    /// If the VPS is unreachable, cleanly transitions to [`ConnectivityState::OfflineReadOnly`]
    /// without clearing or losing any cached SQLite data.
    pub async fn bootstrap(&self) -> Result<SyncStatus, LocalError> {
        if let Some(session) = self.token_store.load()?
            && !session.server_url.trim().is_empty()
        {
            self.remote.set_base_url(&session.server_url)?;
        }
        self.sync_now().await
    }

    /// Pulls `/api/v1/sync?since={cursor}` and atomically applies deltas to SQLite + FTS5.
    ///
    /// On network failure, transitions to [`ConnectivityState::OfflineReadOnly`] and
    /// returns the updated [`SyncStatus`] while preserving all locally cached data.
    pub async fn sync_now(&self) -> Result<SyncStatus, LocalError> {
        let cursor = self.cache.sync_cursor()?;
        match self.remote.sync_delta(cursor).await {
            Ok(delta) => {
                self.cache.apply_sync_delta(&delta)?;
                self.set_connectivity(ConnectivityState::Online);
                info!(
                    cursor = %delta.server_cursor,
                    tasks = delta.tasks.changed.len(),
                    notes = delta.notes.changed.len(),
                    "delta sync applied cleanly"
                );
                self.sync_status()
            }
            Err(LocalError::Network(msg)) => {
                self.set_connectivity(ConnectivityState::OfflineReadOnly);
                warn!(error = %msg, "VPS unreachable during sync; entering offline read-only mode");
                self.sync_status()
            }
            Err(err) => Err(err),
        }
    }

    // -----------------------------------------------------------------------
    // Read Operations (100% offline-capable via local SQLite WAL + FTS5)
    // -----------------------------------------------------------------------

    /// Lists all cached tasks (works online and offline).
    pub fn list_tasks(&self) -> Result<Vec<Task>, LocalError> {
        self.cache.list_tasks()
    }

    /// Lists all cached habits (works online and offline).
    pub fn list_habits(&self) -> Result<Vec<Habit>, LocalError> {
        self.cache.list_habits()
    }

    /// Lists cached habit logs, optionally filtered by `habit_id` (works online and offline).
    pub fn list_habit_logs(&self, habit_id: Option<EntityId>) -> Result<Vec<HabitLog>, LocalError> {
        self.cache.list_habit_logs(habit_id)
    }

    /// Lists all cached notes (works online and offline).
    pub fn list_notes(&self) -> Result<Vec<Note>, LocalError> {
        self.cache.list_notes()
    }

    /// Lists all cached financial transactions (works online and offline).
    pub fn list_transactions(&self) -> Result<Vec<Transaction>, LocalError> {
        self.cache.list_transactions()
    }

    /// Lists all cached subscriptions (works online and offline).
    pub fn list_subscriptions(&self) -> Result<Vec<Subscription>, LocalError> {
        self.cache.list_subscriptions()
    }

    /// Lists all cached document records (works online and offline).
    pub fn list_documents(&self) -> Result<Vec<DocumentRecord>, LocalError> {
        self.cache.list_documents()
    }

    /// Executes FTS5 universal search across cached modules (works online and offline).
    pub fn universal_search(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchHit>, LocalError> {
        self.cache.universal_search(query, limit)
    }

    /// Computes cross-module dashboard metrics from local SQLite cache (works online and offline).
    pub fn dashboard_summary(&self) -> Result<DashboardSummary, LocalError> {
        self.cache.dashboard_summary()
    }

    // -----------------------------------------------------------------------
    // Write Operations (STRICTLY online-only; VPS-first, then cache upsert)
    // -----------------------------------------------------------------------

    fn ensure_online(&self) -> Result<(), LocalError> {
        if self.connectivity() != ConnectivityState::Online {
            return Err(LocalError::OfflineReadOnly);
        }
        Ok(())
    }

    fn handle_write_error(&self, err: LocalError) -> LocalError {
        if let LocalError::Network(msg) = err {
            self.set_connectivity(ConnectivityState::OfflineReadOnly);
            warn!(error = %msg, "VPS unreachable on write; switched to offline read-only");
            return LocalError::OfflineReadOnly;
        }
        err
    }

    /// Creates a task on the VPS and immediately caches the canonical server response.
    pub async fn create_task(&self, req: &CreateTaskRequest) -> Result<Task, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let task = self
            .remote
            .create_task(req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_task(&task)?;
        Ok(task)
    }

    /// Updates a task on the VPS and immediately caches the canonical server response.
    pub async fn update_task(
        &self,
        id: EntityId,
        req: &UpdateTaskRequest,
    ) -> Result<Task, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let task = self
            .remote
            .update_task(id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_task(&task)?;
        Ok(task)
    }

    /// Deletes a task on the VPS and removes it from the local cache.
    pub async fn delete_task(&self, id: EntityId) -> Result<(), LocalError> {
        self.ensure_online()?;
        self.remote
            .delete_task(id)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.delete_task(id)?;
        Ok(())
    }

    /// Creates a habit on the VPS and immediately caches the canonical server response.
    pub async fn create_habit(&self, req: &CreateHabitRequest) -> Result<Habit, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let habit = self
            .remote
            .create_habit(req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_habit(&habit)?;
        Ok(habit)
    }

    /// Updates a habit on the VPS and immediately caches the canonical server response.
    pub async fn update_habit(
        &self,
        id: EntityId,
        req: &UpdateHabitRequest,
    ) -> Result<Habit, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let habit = self
            .remote
            .update_habit(id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_habit(&habit)?;
        Ok(habit)
    }

    /// Deletes a habit on the VPS and removes it from the local cache.
    pub async fn delete_habit(&self, id: EntityId) -> Result<(), LocalError> {
        self.ensure_online()?;
        self.remote
            .delete_habit(id)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.delete_habit(id)?;
        Ok(())
    }

    /// Logs a habit check-in on the VPS and immediately caches the canonical server response.
    pub async fn log_habit(
        &self,
        habit_id: EntityId,
        req: &CreateHabitLogRequest,
    ) -> Result<HabitLog, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let log = self
            .remote
            .log_habit(habit_id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_habit_log(&log)?;
        Ok(log)
    }

    /// Creates a note on the VPS and immediately caches the canonical server response.
    pub async fn create_note(&self, req: &CreateNoteRequest) -> Result<Note, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let note = self
            .remote
            .create_note(req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_note(&note)?;
        Ok(note)
    }

    /// Updates a note on the VPS and immediately caches the canonical server response.
    pub async fn update_note(
        &self,
        id: EntityId,
        req: &UpdateNoteRequest,
    ) -> Result<Note, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let note = self
            .remote
            .update_note(id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_note(&note)?;
        Ok(note)
    }

    /// Deletes a note on the VPS and removes it from the local cache.
    pub async fn delete_note(&self, id: EntityId) -> Result<(), LocalError> {
        self.ensure_online()?;
        self.remote
            .delete_note(id)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.delete_note(id)?;
        Ok(())
    }

    /// Creates a financial transaction on the VPS and immediately caches the response.
    pub async fn create_transaction(
        &self,
        req: &CreateTransactionRequest,
    ) -> Result<Transaction, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let tx = self
            .remote
            .create_transaction(req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_transaction(&tx)?;
        Ok(tx)
    }

    /// Updates a financial transaction on the VPS and immediately caches the response.
    pub async fn update_transaction(
        &self,
        id: EntityId,
        req: &UpdateTransactionRequest,
    ) -> Result<Transaction, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let tx = self
            .remote
            .update_transaction(id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_transaction(&tx)?;
        Ok(tx)
    }

    /// Deletes a financial transaction on the VPS and removes it from the local cache.
    pub async fn delete_transaction(&self, id: EntityId) -> Result<(), LocalError> {
        self.ensure_online()?;
        self.remote
            .delete_transaction(id)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.delete_transaction(id)?;
        Ok(())
    }

    /// Creates a recurring subscription on the VPS and immediately caches the response.
    pub async fn create_subscription(
        &self,
        req: &CreateSubscriptionRequest,
    ) -> Result<Subscription, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let sub = self
            .remote
            .create_subscription(req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_subscription(&sub)?;
        Ok(sub)
    }

    /// Updates a recurring subscription on the VPS and immediately caches the response.
    pub async fn update_subscription(
        &self,
        id: EntityId,
        req: &UpdateSubscriptionRequest,
    ) -> Result<Subscription, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let sub = self
            .remote
            .update_subscription(id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_subscription(&sub)?;
        Ok(sub)
    }

    /// Deletes a recurring subscription on the VPS and removes it from the local cache.
    pub async fn delete_subscription(&self, id: EntityId) -> Result<(), LocalError> {
        self.ensure_online()?;
        self.remote
            .delete_subscription(id)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.delete_subscription(id)?;
        Ok(())
    }

    /// Creates a document record on the VPS and immediately caches the response.
    pub async fn create_document(
        &self,
        req: &CreateDocumentRequest,
    ) -> Result<DocumentRecord, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let doc = self
            .remote
            .create_document(req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_document(&doc)?;
        Ok(doc)
    }

    /// Updates a document record on the VPS and immediately caches the response.
    pub async fn update_document(
        &self,
        id: EntityId,
        req: &UpdateDocumentRequest,
    ) -> Result<DocumentRecord, LocalError> {
        req.validate_domain()?;
        self.ensure_online()?;
        let doc = self
            .remote
            .update_document(id, req)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.upsert_document(&doc)?;
        Ok(doc)
    }

    /// Deletes a document record on the VPS and removes it from the local cache.
    pub async fn delete_document(&self, id: EntityId) -> Result<(), LocalError> {
        self.ensure_online()?;
        self.remote
            .delete_document(id)
            .await
            .map_err(|err| self.handle_write_error(err))?;
        self.cache.delete_document(id)?;
        Ok(())
    }
}
