use crate::error::DomainError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;

/// Strongly-typed `UUIDv7` entity identifier.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(transparent)]
#[schema(value_type = Uuid)]
pub struct EntityId(Uuid);

impl EntityId {
    /// Generates a new time-ordered `UUIDv7` identifier.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Wraps an existing `Uuid`.
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    /// Returns the inner `Uuid`.
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for EntityId {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| DomainError::InvalidValue(format!("invalid entity id '{s}': {e}")))
    }
}

impl From<Uuid> for EntityId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl From<EntityId> for Uuid {
    fn from(value: EntityId) -> Self {
        value.0
    }
}

impl AsRef<Uuid> for EntityId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

/// Supported currencies for exact minor-unit monetary values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    /// Turkish Lira (kuruş minor units, 100 = 1 TRY).
    TRY,
    /// US Dollar (cents minor units, 100 = 1 USD).
    USD,
    /// Euro (cents minor units, 100 = 1 EUR).
    EUR,
}

impl Currency {
    /// Returns the ISO-4217 three-letter currency code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TRY => "TRY",
            Self::USD => "USD",
            Self::EUR => "EUR",
        }
    }

    /// Returns the display currency symbol.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::TRY => "₺",
            Self::USD => "$",
            Self::EUR => "€",
        }
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Currency {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_uppercase().as_str() {
            "TRY" => Ok(Self::TRY),
            "USD" => Ok(Self::USD),
            "EUR" => Ok(Self::EUR),
            other => Err(DomainError::InvalidValue(format!(
                "unsupported currency '{other}'"
            ))),
        }
    }
}

/// Exact integer monetary value in minor units (e.g. kuruş / cents). Never uses floating-point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Money {
    /// Amount in minor units (e.g., `1250` represents `12.50`).
    pub minor_units: i64,
    /// ISO-4217 currency code.
    pub currency: Currency,
}

impl Money {
    /// Creates a new `Money` value from minor units and currency.
    pub const fn new(minor_units: i64, currency: Currency) -> Self {
        Self {
            minor_units,
            currency,
        }
    }

    /// Creates a zero-valued `Money` in the given currency.
    pub const fn zero(currency: Currency) -> Self {
        Self {
            minor_units: 0,
            currency,
        }
    }

    /// Checked addition ensuring matching currencies and no `i64` overflow.
    pub fn checked_add(self, rhs: Self) -> Result<Self, DomainError> {
        if self.currency != rhs.currency {
            return Err(DomainError::CurrencyMismatch {
                expected: self.currency,
                actual: rhs.currency,
            });
        }
        let sum = self
            .minor_units
            .checked_add(rhs.minor_units)
            .ok_or(DomainError::Overflow)?;
        Ok(Self {
            minor_units: sum,
            currency: self.currency,
        })
    }

    /// Checked subtraction ensuring matching currencies and no `i64` overflow.
    pub fn checked_sub(self, rhs: Self) -> Result<Self, DomainError> {
        if self.currency != rhs.currency {
            return Err(DomainError::CurrencyMismatch {
                expected: self.currency,
                actual: rhs.currency,
            });
        }
        let diff = self
            .minor_units
            .checked_sub(rhs.minor_units)
            .ok_or(DomainError::Overflow)?;
        Ok(Self {
            minor_units: diff,
            currency: self.currency,
        })
    }

    /// Checked negation ensuring no `i64::MIN` overflow.
    pub fn checked_neg(self) -> Result<Self, DomainError> {
        let neg = self
            .minor_units
            .checked_neg()
            .ok_or(DomainError::Overflow)?;
        Ok(Self {
            minor_units: neg,
            currency: self.currency,
        })
    }

    /// Returns `true` if `minor_units > 0`.
    pub const fn is_positive(self) -> bool {
        self.minor_units > 0
    }

    /// Returns `true` if `minor_units < 0`.
    pub const fn is_negative(self) -> bool {
        self.minor_units < 0
    }

    /// Returns `true` if `minor_units == 0`.
    pub const fn is_zero(self) -> bool {
        self.minor_units == 0
    }
}

/// Watermark timestamp used for incremental delta synchronization.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSchema,
)]
#[serde(transparent)]
pub struct SyncCursor(DateTime<Utc>);

impl SyncCursor {
    /// Creates a cursor at the current UTC timestamp.
    pub fn now() -> Self {
        Self(Utc::now())
    }

    /// Creates a cursor at the Unix epoch (`1970-01-01T00:00:00Z`).
    pub const fn epoch() -> Self {
        Self(DateTime::UNIX_EPOCH)
    }

    /// Wraps a `DateTime<Utc>`.
    pub const fn from_datetime(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }

    /// Returns the inner `DateTime<Utc>`.
    pub const fn as_datetime(self) -> DateTime<Utc> {
        self.0
    }
}

impl fmt::Display for SyncCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.to_rfc3339())
    }
}

impl From<DateTime<Utc>> for SyncCursor {
    fn from(value: DateTime<Utc>) -> Self {
        Self(value)
    }
}

impl From<SyncCursor> for DateTime<Utc> {
    fn from(value: SyncCursor) -> Self {
        value.0
    }
}

/// Top-level personal service module identifiers in `MyLand`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModuleId {
    /// Tasks & habits module.
    Tasks,
    /// Notes & knowledge vault module.
    Notes,
    /// Personal finance & subscriptions module.
    Finance,
    /// Personal document & certificate archive module.
    Documents,
}

impl ModuleId {
    /// Returns the canonical snake-case slug for this module.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Notes => "notes",
            Self::Finance => "finance",
            Self::Documents => "documents",
        }
    }
}

impl fmt::Display for ModuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ModuleId {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "tasks" => Ok(Self::Tasks),
            "notes" => Ok(Self::Notes),
            "finance" => Ok(Self::Finance),
            "documents" => Ok(Self::Documents),
            other => Err(DomainError::InvalidValue(format!(
                "unknown module id '{other}'"
            ))),
        }
    }
}
