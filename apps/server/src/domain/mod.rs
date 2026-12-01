//! Pure domain entities, errors, and repository/security ports.
//! Zero web framework (`axum`) or database driver (`sqlx`) dependencies live here.

pub mod entities;
pub mod error;
pub mod ports;
