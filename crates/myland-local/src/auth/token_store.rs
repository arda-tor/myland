//! Token persistence abstraction for desktop sessions.
//!
//! [`TokenStore`] isolates session storage from the HTTP client and engine so
//! desktop builds can swap [`FileTokenStore`] (0600 permissions under the app
//! data directory) for an OS keyring backend (Secret Service / Keychain /
//! Credential Manager) without touching engine logic.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::LocalError;

/// Authenticated session credentials persisted locally for a single user.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredSession {
    /// Base URL of the `MyLand` VPS server (e.g. `https://myland.example.com`).
    pub server_url: String,
    /// Short-lived JWT access token.
    pub access_token: String,
    /// Rotating opaque refresh token.
    pub refresh_token: String,
    /// UTC timestamp when `access_token` expires, if known.
    pub access_expires_at: Option<DateTime<Utc>>,
}

impl fmt::Debug for StoredSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredSession")
            .field("server_url", &self.server_url)
            .field("access_token", &"[REDACTED]")
            .field("refresh_token", &"[REDACTED]")
            .field("access_expires_at", &self.access_expires_at)
            .finish()
    }
}

/// Port for persisting and clearing the active session tokens.
///
/// Implementations must be thread-safe (`Send + Sync`). A future OS keyring
/// adapter (e.g. via the `keyring` crate) implements this same trait.
pub trait TokenStore: fmt::Debug + Send + Sync {
    /// Loads the stored session, returning `Ok(None)` when signed out.
    fn load(&self) -> Result<Option<StoredSession>, LocalError>;

    /// Persists the given session, replacing any previous session.
    fn save(&self, session: &StoredSession) -> Result<(), LocalError>;

    /// Removes any persisted session tokens.
    fn clear(&self) -> Result<(), LocalError>;
}

/// In-memory [`TokenStore`] implementation for hermetic unit and integration tests.
#[derive(Debug, Default)]
pub struct MemoryTokenStore {
    inner: RwLock<Option<StoredSession>>,
}

impl MemoryTokenStore {
    /// Creates an empty in-memory token store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an in-memory token store pre-populated with a session.
    pub fn with_session(session: StoredSession) -> Self {
        Self {
            inner: RwLock::new(Some(session)),
        }
    }
}

impl TokenStore for MemoryTokenStore {
    fn load(&self) -> Result<Option<StoredSession>, LocalError> {
        let guard = self
            .inner
            .read()
            .map_err(|err| LocalError::Storage(format!("token store lock poisoned: {err}")))?;
        Ok(guard.clone())
    }

    fn save(&self, session: &StoredSession) -> Result<(), LocalError> {
        let mut guard = self
            .inner
            .write()
            .map_err(|err| LocalError::Storage(format!("token store lock poisoned: {err}")))?;
        *guard = Some(session.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), LocalError> {
        let mut guard = self
            .inner
            .write()
            .map_err(|err| LocalError::Storage(format!("token store lock poisoned: {err}")))?;
        *guard = None;
        Ok(())
    }
}

/// File-backed [`TokenStore`] storing JSON credentials with `0600` permissions on Unix.
///
/// Intended as a portable local fallback under the desktop app data directory
/// while keeping the [`TokenStore`] boundary ready for an OS keyring backend.
#[derive(Debug, Clone)]
pub struct FileTokenStore {
    path: PathBuf,
}

impl FileTokenStore {
    /// Creates a file token store targeting the given file path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the backing file path.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl TokenStore for FileTokenStore {
    fn load(&self) -> Result<Option<StoredSession>, LocalError> {
        if !self.path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&self.path)
            .map_err(|err| LocalError::Storage(format!("failed to read token file: {err}")))?;
        if raw.trim().is_empty() {
            return Ok(None);
        }
        let session = serde_json::from_str::<StoredSession>(&raw)
            .map_err(|err| LocalError::Storage(format!("failed to parse token file: {err}")))?;
        Ok(Some(session))
    }

    fn save(&self, session: &StoredSession) -> Result<(), LocalError> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| {
                LocalError::Storage(format!("failed to create token directory: {err}"))
            })?;
        }

        let payload = serde_json::to_vec_pretty(session)
            .map_err(|err| LocalError::Storage(format!("failed to serialize session: {err}")))?;

        let tmp_path = self.path.with_extension("tmp");
        write_private_file(&tmp_path, &payload)?;
        fs::rename(&tmp_path, &self.path)
            .map_err(|err| LocalError::Storage(format!("failed to persist token file: {err}")))?;

        Ok(())
    }

    fn clear(&self) -> Result<(), LocalError> {
        if self.path.exists() {
            fs::remove_file(&self.path).map_err(|err| {
                LocalError::Storage(format!("failed to remove token file: {err}"))
            })?;
        }
        Ok(())
    }
}

#[cfg(unix)]
fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), LocalError> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .map_err(|err| LocalError::Storage(format!("failed to open token file: {err}")))?;

    file.write_all(bytes)
        .map_err(|err| LocalError::Storage(format!("failed to write token file: {err}")))?;
    file.sync_all()
        .map_err(|err| LocalError::Storage(format!("failed to sync token file: {err}")))?;

    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|err| {
        LocalError::Storage(format!("failed to restrict token file permissions: {err}"))
    })?;
    Ok(())
}

#[cfg(not(unix))]
fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), LocalError> {
    fs::write(path, bytes)
        .map_err(|err| LocalError::Storage(format!("failed to write token file: {err}")))
}
