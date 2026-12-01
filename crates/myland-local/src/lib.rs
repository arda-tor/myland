//! Local offline-read-only cache, SQLite FTS5 universal search, and sync engine for `MyLand`.
//!
//! This crate compiles cleanly in pure Rust without GTK/WebKit dependencies so it can be
//! tested and linted in headless CI environments while powering the thin Tauri v2 desktop shell.

pub mod auth;
pub mod cache;
pub mod client;
pub mod engine;
pub mod error;

pub use auth::{FileTokenStore, MemoryTokenStore, StoredSession, TokenStore};
pub use cache::SqliteCache;
pub use client::{RemoteApi, ReqwestApiClient};
pub use engine::{ConnectivityState, MyLandLocalEngine, SyncStatus};
pub use error::{LocalError, LocalErrorPayload};
