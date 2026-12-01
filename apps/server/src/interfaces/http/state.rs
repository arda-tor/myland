use crate::application::{
    AuthService, DashboardService, DocumentService, FinanceService, NoteService, SyncService,
    TaskService,
};
use crate::domain::error::DomainError;
use crate::domain::ports::IdempotencyRepository;
use crate::infrastructure::memory::InMemoryStore;
use crate::infrastructure::security::{Argon2Hasher, JwtTokenProvider};
use secrecy::SecretString;
use std::sync::Arc;

/// Shared Axum application state holding application services and ports.
#[derive(Debug, Clone)]
pub struct AppState {
    /// Auth use-case service.
    pub auth: AuthService,
    /// Tasks & habits use-case service.
    pub tasks: TaskService,
    /// Notes use-case service.
    pub notes: NoteService,
    /// Finance & subscriptions use-case service.
    pub finance: FinanceService,
    /// Document archive use-case service.
    pub documents: DocumentService,
    /// Delta sync use-case service.
    pub sync: SyncService,
    /// Dashboard summary use-case service.
    pub dashboard: DashboardService,
    /// Idempotency store for safe retry replay.
    pub idempotency: Arc<dyn IdempotencyRepository>,
    /// Allowed CORS origins.
    pub cors_origins: Vec<String>,
}

impl AppState {
    /// Builds a fully-wired in-memory `AppState` for hermetic testing without Postgres.
    pub fn in_memory(jwt_secret: &str) -> Result<Self, DomainError> {
        let store = Arc::new(InMemoryStore::new());
        let hasher = Arc::new(Argon2Hasher::new());
        let tokens = Arc::new(JwtTokenProvider::new(
            SecretString::from(jwt_secret.to_owned()),
            900,
            2_592_000,
        )?);

        Ok(Self {
            auth: AuthService::new(store.clone(), store.clone(), hasher, tokens),
            tasks: TaskService::new(store.clone(), store.clone()),
            notes: NoteService::new(store.clone()),
            finance: FinanceService::new(store.clone()),
            documents: DocumentService::new(store.clone(), store.clone()),
            sync: SyncService::new(
                store.clone(),
                store.clone(),
                store.clone(),
                store.clone(),
                store.clone(),
            ),
            dashboard: DashboardService::new(
                store.clone(),
                store.clone(),
                store.clone(),
                store.clone(),
                store.clone(),
            ),
            idempotency: store,
            cors_origins: vec!["http://localhost:5173".to_owned()],
        })
    }
}
