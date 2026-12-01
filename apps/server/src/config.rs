use crate::domain::error::DomainError;
use secrecy::SecretString;
use std::env;
use std::fmt;
use std::path::PathBuf;

/// Typed runtime configuration loaded from environment variables.
#[derive(Clone)]
pub struct ServerConfig {
    /// Interface to bind (`0.0.0.0` by default).
    pub host: String,
    /// TCP port to listen on (`8080` by default).
    pub port: u16,
    /// PostgreSQL connection URI.
    pub database_url: SecretString,
    /// Symmetric HS256 signing secret (at least 32 characters).
    pub jwt_secret: SecretString,
    /// Access token TTL in seconds (default 900s = 15m).
    pub jwt_access_ttl_seconds: i64,
    /// Refresh token TTL in seconds (default 2,592,000s = 30d).
    pub jwt_refresh_ttl_seconds: i64,
    /// Directory where uploaded document blobs are stored.
    pub storage_dir: PathBuf,
    /// Allowed CORS origins.
    pub cors_origins: Vec<String>,
    /// Whether to run `SQLx` migrations automatically on startup.
    pub auto_migrate: bool,
}

impl fmt::Debug for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServerConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database_url", &"[REDACTED]")
            .field("jwt_secret", &"[REDACTED]")
            .field("jwt_access_ttl_seconds", &self.jwt_access_ttl_seconds)
            .field("jwt_refresh_ttl_seconds", &self.jwt_refresh_ttl_seconds)
            .field("storage_dir", &self.storage_dir)
            .field("cors_origins", &self.cors_origins)
            .field("auto_migrate", &self.auto_migrate)
            .finish()
    }
}

impl ServerConfig {
    /// Loads and validates `ServerConfig` from process environment variables.
    pub fn from_env() -> Result<Self, DomainError> {
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_owned());
        let port = match env::var("PORT") {
            Ok(raw) => raw
                .parse::<u16>()
                .map_err(|e| DomainError::Internal(format!("invalid PORT '{raw}': {e}")))?,
            Err(_) => 8080,
        };
        let database_url = env::var("DATABASE_URL")
            .map(SecretString::from)
            .map_err(|_| DomainError::Internal("DATABASE_URL must be set".to_owned()))?;
        let jwt_secret = env::var("JWT_SECRET")
            .map(SecretString::from)
            .map_err(|_| DomainError::Internal("JWT_SECRET must be set".to_owned()))?;

        let jwt_access_ttl_seconds = parse_env_i64("JWT_ACCESS_TTL_SECONDS", 900)?;
        let jwt_refresh_ttl_seconds = parse_env_i64("JWT_REFRESH_TTL_SECONDS", 2_592_000)?;
        let storage_dir =
            PathBuf::from(env::var("STORAGE_DIR").unwrap_or_else(|_| "./data/blobs".to_owned()));
        let cors_raw = env::var("CORS_ORIGINS").unwrap_or_else(|_| {
            "http://localhost:5173,http://localhost:1420,tauri://localhost".to_owned()
        });
        let cors_origins = cors_raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        let auto_migrate = match env::var("AUTO_MIGRATE") {
            Ok(raw) => matches!(
                raw.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            ),
            Err(_) => true,
        };

        Ok(Self {
            host,
            port,
            database_url,
            jwt_secret,
            jwt_access_ttl_seconds,
            jwt_refresh_ttl_seconds,
            storage_dir,
            cors_origins,
            auto_migrate,
        })
    }

    /// Socket bind address `host:port`.
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

fn parse_env_i64(key: &str, default: i64) -> Result<i64, DomainError> {
    match env::var(key) {
        Ok(raw) => raw
            .parse::<i64>()
            .map_err(|e| DomainError::Internal(format!("invalid {key} '{raw}': {e}"))),
        Err(_) => Ok(default),
    }
}
