//! `MyLand` VPS backend server built with strict Hexagonal Clean Architecture.

pub mod application;
pub mod config;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

pub use interfaces::http::{AppState, build_router};
