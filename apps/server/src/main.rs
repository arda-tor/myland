use myland_server::application::{
    AuthService, DashboardService, DocumentService, FinanceService, NoteService, SyncService,
    TaskService,
};
use myland_server::config::ServerConfig;
use myland_server::infrastructure::postgres::{PgStore, run_migrations};
use myland_server::infrastructure::security::{Argon2Hasher, JwtTokenProvider};
use myland_server::infrastructure::storage::LocalBlobStore;
use myland_server::{AppState, build_router};
use secrecy::ExposeSecret;
use sqlx::postgres::PgPoolOptions;
use std::error::Error;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,myland_server=debug,tower_http=info")),
        )
        .json()
        .init();

    let config = ServerConfig::from_env()?;
    tracing::info!(addr = %config.bind_addr(), "starting myland-server");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(config.database_url.expose_secret())
        .await?;

    if config.auto_migrate {
        tracing::info!("running PostgreSQL migrations");
        run_migrations(&pool).await?;
    }

    let pg_store = Arc::new(PgStore::new(pool));
    let blob_store = Arc::new(LocalBlobStore::new(&config.storage_dir)?);
    let hasher = Arc::new(Argon2Hasher::new());
    let token_provider = Arc::new(JwtTokenProvider::new(
        config.jwt_secret.clone(),
        config.jwt_access_ttl_seconds,
        config.jwt_refresh_ttl_seconds,
    )?);

    let state = AppState {
        auth: AuthService::new(pg_store.clone(), pg_store.clone(), hasher, token_provider),
        tasks: TaskService::new(pg_store.clone(), pg_store.clone()),
        notes: NoteService::new(pg_store.clone()),
        finance: FinanceService::new(pg_store.clone()),
        documents: DocumentService::new(pg_store.clone(), blob_store),
        sync: SyncService::new(
            pg_store.clone(),
            pg_store.clone(),
            pg_store.clone(),
            pg_store.clone(),
            pg_store.clone(),
        ),
        dashboard: DashboardService::new(
            pg_store.clone(),
            pg_store.clone(),
            pg_store.clone(),
            pg_store.clone(),
            pg_store.clone(),
        ),
        idempotency: pg_store,
        cors_origins: config.cors_origins.clone(),
    };

    let router = build_router(state);
    let listener = TcpListener::bind(&config.bind_addr()).await?;
    tracing::info!(addr = %config.bind_addr(), "myland-server listening");

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("myland-server shut down cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %err, "failed to install Ctrl+C handler");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(err) => {
                tracing::error!(error = %err, "failed to install SIGTERM handler");
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
