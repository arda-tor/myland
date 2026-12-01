use crate::error::DomainError;
use crate::value_objects::{EntityId, Money};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use utoipa::ToSchema;

/// Workflow status of a personal task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    /// Not started yet.
    #[default]
    Todo,
    /// Currently being worked on.
    InProgress,
    /// Completed.
    Done,
}

impl TaskStatus {
    /// Canonical string representation stored in databases.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Done => "done",
        }
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaskStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "todo" => Ok(Self::Todo),
            "in_progress" => Ok(Self::InProgress),
            "done" => Ok(Self::Done),
            other => Err(DomainError::InvalidValue(format!(
                "invalid task status '{other}'"
            ))),
        }
    }
}

/// Priority level of a personal task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    /// Low urgency.
    Low,
    /// Standard urgency.
    #[default]
    Medium,
    /// High urgency.
    High,
}

impl TaskPriority {
    /// Canonical string representation stored in databases.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

impl fmt::Display for TaskPriority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaskPriority {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            other => Err(DomainError::InvalidValue(format!(
                "invalid task priority '{other}'"
            ))),
        }
    }
}

/// Personal task item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Task {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Short task title.
    pub title: String,
    /// Optional detailed description.
    pub description: Option<String>,
    /// Current workflow status.
    pub status: TaskStatus,
    /// Task priority level.
    pub priority: TaskPriority,
    /// Optional calendar due date.
    pub due_date: Option<NaiveDate>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Recurring personal habit definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Habit {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Habit display name.
    pub name: String,
    /// Weekly completion target (1..=7).
    pub target_per_week: u8,
    /// Whether this habit is actively tracked.
    pub active: bool,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Single daily check-in entry for a habit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct HabitLog {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Referenced habit identifier.
    pub habit_id: EntityId,
    /// Calendar date on which the habit was completed.
    pub logged_date: NaiveDate,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Markdown note in the personal knowledge vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Note {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Note heading.
    pub title: String,
    /// Markdown body content.
    pub content_markdown: String,
    /// Categorization tags.
    pub tags: Vec<String>,
    /// Optional hierarchical folder path (e.g. `"Altyapı/Sunucu"`). `None` means vault root.
    #[serde(default)]
    pub folder: Option<String>,
    /// Whether the note is pinned to the top.
    pub pinned: bool,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Direction of a personal financial transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransactionKind {
    /// Money coming in.
    Income,
    /// Money going out.
    Expense,
}

impl TransactionKind {
    /// Canonical string representation stored in databases.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }
}

impl fmt::Display for TransactionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TransactionKind {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "income" => Ok(Self::Income),
            "expense" => Ok(Self::Expense),
            other => Err(DomainError::InvalidValue(format!(
                "invalid transaction kind '{other}'"
            ))),
        }
    }
}

/// Single financial income or expense ledger entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Transaction {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Income or expense.
    pub kind: TransactionKind,
    /// Exact minor-unit monetary amount.
    pub amount: Money,
    /// Spending or income category (e.g. `"Market"`, `"Maaş"`).
    pub category: String,
    /// Human-readable description.
    pub description: String,
    /// Calendar date of the transaction.
    pub occurred_on: NaiveDate,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Renewal cadence for a recurring subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BillingCycle {
    /// Renews every month.
    Monthly,
    /// Renews once per year.
    Yearly,
}

impl BillingCycle {
    /// Canonical string representation stored in databases.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
        }
    }
}

impl fmt::Display for BillingCycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for BillingCycle {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "monthly" => Ok(Self::Monthly),
            "yearly" => Ok(Self::Yearly),
            other => Err(DomainError::InvalidValue(format!(
                "invalid billing cycle '{other}'"
            ))),
        }
    }
}

/// Recurring subscription tracked in the finance module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Subscription {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Service or provider name.
    pub name: String,
    /// Exact recurring charge amount.
    pub amount: Money,
    /// Monthly or yearly renewal cadence.
    pub billing_cycle: BillingCycle,
    /// Next expected billing date.
    pub next_renewal_date: NaiveDate,
    /// Whether the subscription is currently active.
    pub active: bool,
    /// Optional notes (e.g. cancellation details, plan tier).
    pub notes: Option<String>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Metadata record for an archived personal document or certificate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DocumentRecord {
    /// Unique `UUIDv7` identifier.
    pub id: EntityId,
    /// Document display title.
    pub title: String,
    /// Category (e.g. `"Kimlik"`, `"Garanti"`, `"Sözleşme"`).
    pub category: String,
    /// Original sanitized file name.
    pub file_name: String,
    /// MIME media type (e.g. `application/pdf`).
    pub mime_type: String,
    /// File size in bytes.
    pub size_bytes: i64,
    /// Hex-encoded `SHA-256` digest of the stored binary payload.
    pub sha256: String,
    /// Optional expiry or warranty end date.
    pub expires_on: Option<NaiveDate>,
    /// Optional user notes.
    pub notes: Option<String>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<Utc>,
    /// Last modification timestamp (UTC).
    pub updated_at: DateTime<Utc>,
    /// Soft-delete tombstone timestamp (UTC).
    pub deleted_at: Option<DateTime<Utc>>,
}
