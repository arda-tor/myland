use crate::value_objects::Currency;
use thiserror::Error;

/// Pure domain errors shared across server and desktop crates.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    /// Attempted arithmetic on two monetary values with different currencies.
    #[error("currency mismatch: expected {expected}, got {actual}")]
    CurrencyMismatch {
        /// Left-hand side currency.
        expected: Currency,
        /// Right-hand side currency.
        actual: Currency,
    },

    /// Checked integer arithmetic overflowed `i64`.
    #[error("monetary arithmetic overflow")]
    Overflow,

    /// Input failed domain validation rules.
    #[error("validation error: {0}")]
    Validation(String),

    /// Failed to parse an identifier or enum value.
    #[error("invalid value: {0}")]
    InvalidValue(String),
}
