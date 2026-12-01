use crate::error::DomainError;
use crate::models::{
    BillingCycle, DocumentRecord, Habit, HabitLog, Note, Subscription, Task, TaskPriority,
    TaskStatus, Transaction, TransactionKind,
};
use crate::value_objects::{Currency, EntityId, ModuleId, Money};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

/// Validates a required trimmed string with a maximum character length.
fn validate_non_empty(field: &str, value: &str, max_chars: usize) -> Result<(), DomainError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(format!(
            "{field} must not be empty"
        )));
    }
    if trimmed.chars().count() > max_chars {
        return Err(DomainError::Validation(format!(
            "{field} must be at most {max_chars} characters"
        )));
    }
    Ok(())
}

/// Validates an optional string's maximum character length.
fn validate_optional_max(
    field: &str,
    value: Option<&str>,
    max_chars: usize,
) -> Result<(), DomainError> {
    if let Some(text) = value
        && text.chars().count() > max_chars
    {
        return Err(DomainError::Validation(format!(
            "{field} must be at most {max_chars} characters"
        )));
    }
    Ok(())
}

/// Common trait for domain-level DTO validation.
pub trait DomainValidate {
    /// Validates domain invariants on this DTO.
    fn validate_domain(&self) -> Result<(), DomainError>;
}

// ---------------------------------------------------------------------------
// Auth DTOs
// ---------------------------------------------------------------------------

/// Initial single-user bootstrap request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema, Validate)]
pub struct SetupRequest {
    /// Owner email address.
    #[validate(email)]
    pub email: String,
    /// Owner display name.
    #[validate(length(min = 1, max = 120))]
    pub display_name: String,
    /// Master password (minimum 12 characters).
    #[validate(length(min = 12, max = 128))]
    pub password: String,
}

impl DomainValidate for SetupRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        self.validate()
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        validate_non_empty("email", &self.email, 254)?;
        validate_non_empty("display_name", &self.display_name, 120)?;
        if self.password.len() < 12 || self.password.len() > 128 {
            return Err(DomainError::Validation(
                "password must be between 12 and 128 characters".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Credentials submitted to sign in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema, Validate)]
pub struct LoginRequest {
    /// Account email address.
    #[validate(email)]
    pub email: String,
    /// Plaintext password to verify against Argon2id hash.
    #[validate(length(min = 1, max = 128))]
    pub password: String,
}

impl DomainValidate for LoginRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        self.validate()
            .map_err(|e| DomainError::Validation(e.to_string()))?;
        validate_non_empty("email", &self.email, 254)?;
        if self.password.is_empty() {
            return Err(DomainError::Validation(
                "password must not be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Request to exchange a rotating refresh token for a fresh token pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct RefreshRequest {
    /// Opaque refresh token issued during login or previous refresh.
    pub refresh_token: String,
}

impl DomainValidate for RefreshRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("refresh_token", &self.refresh_token, 512)
    }
}

/// Request to revoke a refresh token upon logout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LogoutRequest {
    /// Opaque refresh token to revoke.
    pub refresh_token: String,
}

impl DomainValidate for LogoutRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("refresh_token", &self.refresh_token, 512)
    }
}

/// Issued access + rotating refresh token pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AuthTokens {
    /// Short-lived JWT access token.
    pub access_token: String,
    /// Opaque rotating refresh token.
    pub refresh_token: String,
    /// Token scheme (`"Bearer"`).
    pub token_type: String,
    /// Access token lifetime in seconds.
    pub expires_in_seconds: i64,
}

/// Authenticated user profile view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UserProfile {
    /// Owner identifier.
    pub id: EntityId,
    /// Owner email address.
    pub email: String,
    /// Owner display name.
    pub display_name: String,
    /// Account creation timestamp.
    pub created_at: DateTime<Utc>,
}

/// Combined response returned by `/api/v1/auth/setup` and `/api/v1/auth/login`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AuthResponse {
    /// Issued tokens.
    pub tokens: AuthTokens,
    /// Authenticated user profile.
    pub user: UserProfile,
}

// ---------------------------------------------------------------------------
// Task & Habit DTOs
// ---------------------------------------------------------------------------

/// Request payload to create a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateTaskRequest {
    /// Required task title (1..=200 chars).
    pub title: String,
    /// Optional detailed description (max 10,000 chars).
    #[serde(default)]
    pub description: Option<String>,
    /// Initial status (defaults to `todo`).
    #[serde(default)]
    pub status: Option<TaskStatus>,
    /// Priority (defaults to `medium`).
    #[serde(default)]
    pub priority: Option<TaskPriority>,
    /// Optional due date.
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
}

impl DomainValidate for CreateTaskRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("title", &self.title, 200)?;
        validate_optional_max("description", self.description.as_deref(), 10_000)?;
        Ok(())
    }
}

/// Partial update payload for an existing task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UpdateTaskRequest {
    /// Updated title.
    #[serde(default)]
    pub title: Option<String>,
    /// Updated description.
    #[serde(default)]
    pub description: Option<String>,
    /// Clear description explicitly when `true`.
    #[serde(default)]
    pub clear_description: bool,
    /// Updated workflow status.
    #[serde(default)]
    pub status: Option<TaskStatus>,
    /// Updated priority.
    #[serde(default)]
    pub priority: Option<TaskPriority>,
    /// Updated due date.
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    /// Clear due date explicitly when `true`.
    #[serde(default)]
    pub clear_due_date: bool,
}

impl DomainValidate for UpdateTaskRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if let Some(title) = &self.title {
            validate_non_empty("title", title, 200)?;
        }
        validate_optional_max("description", self.description.as_deref(), 10_000)?;
        Ok(())
    }
}

/// Request payload to create a habit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateHabitRequest {
    /// Required habit name (1..=120 chars).
    pub name: String,
    /// Weekly target count (`1..=7`).
    pub target_per_week: u8,
    /// Whether active (defaults to `true`).
    #[serde(default)]
    pub active: Option<bool>,
}

impl DomainValidate for CreateHabitRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("name", &self.name, 120)?;
        if self.target_per_week == 0 || self.target_per_week > 7 {
            return Err(DomainError::Validation(
                "target_per_week must be between 1 and 7".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Partial update payload for an existing habit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UpdateHabitRequest {
    /// Updated habit name.
    #[serde(default)]
    pub name: Option<String>,
    /// Updated weekly target (`1..=7`).
    #[serde(default)]
    pub target_per_week: Option<u8>,
    /// Updated active flag.
    #[serde(default)]
    pub active: Option<bool>,
}

impl DomainValidate for UpdateHabitRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if let Some(name) = &self.name {
            validate_non_empty("name", name, 120)?;
        }
        if let Some(target) = self.target_per_week
            && (target == 0 || target > 7)
        {
            return Err(DomainError::Validation(
                "target_per_week must be between 1 and 7".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Request payload to log a habit completion date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateHabitLogRequest {
    /// Calendar date on which the habit was completed.
    pub logged_date: NaiveDate,
}

impl DomainValidate for CreateHabitLogRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Note DTOs
// ---------------------------------------------------------------------------

/// Validates and normalizes an optional note folder path.
///
/// Trims surrounding whitespace, converts empty strings to `None`, enforces a 120-character
/// ceiling, and rejects path traversal (`..`), backslashes (`\`), leading/trailing slashes,
/// consecutive slashes (`//`), empty path segments, and control characters.
/// Nested folder paths such as `"Altyapı/Sunucu"` are permitted.
pub fn normalize_folder(raw: Option<&str>) -> Result<Option<String>, DomainError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > 120 {
        return Err(DomainError::Validation(
            "folder must be at most 120 characters".to_owned(),
        ));
    }
    if trimmed.contains("..") {
        return Err(DomainError::Validation(
            "folder must not contain '..'".to_owned(),
        ));
    }
    if trimmed.contains('\\') {
        return Err(DomainError::Validation(
            "folder must not contain '\\'".to_owned(),
        ));
    }
    if trimmed.starts_with('/') || trimmed.ends_with('/') {
        return Err(DomainError::Validation(
            "folder must not start or end with '/'".to_owned(),
        ));
    }
    if trimmed.contains("//") {
        return Err(DomainError::Validation(
            "folder must not contain '//'".to_owned(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(DomainError::Validation(
            "folder must not contain control characters".to_owned(),
        ));
    }
    if trimmed.split('/').any(|segment| segment.trim().is_empty()) {
        return Err(DomainError::Validation(
            "folder segments must not be empty".to_owned(),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

/// Request payload to create a Markdown note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateNoteRequest {
    /// Required note title (1..=200 chars).
    pub title: String,
    /// Markdown body (max 200,000 chars).
    #[serde(default)]
    pub content_markdown: String,
    /// Tags (at most 20 tags, each 1..=40 chars).
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional hierarchical folder path (e.g. `"Altyapı/Sunucu"`). Empty normalizes to `None`.
    #[serde(default)]
    pub folder: Option<String>,
    /// Whether pinned (defaults to `false`).
    #[serde(default)]
    pub pinned: Option<bool>,
}

impl DomainValidate for CreateNoteRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("title", &self.title, 200)?;
        if self.content_markdown.chars().count() > 200_000 {
            return Err(DomainError::Validation(
                "content_markdown must be at most 200000 characters".to_owned(),
            ));
        }
        validate_tags(&self.tags)?;
        let _ = normalize_folder(self.folder.as_deref())?;
        Ok(())
    }
}

/// Partial update payload for an existing note.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UpdateNoteRequest {
    /// Updated title.
    #[serde(default)]
    pub title: Option<String>,
    /// Updated Markdown body.
    #[serde(default)]
    pub content_markdown: Option<String>,
    /// Updated tags list.
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    /// Updated folder path (`Some("")` clears the folder to vault root; `None` leaves unchanged).
    #[serde(default)]
    pub folder: Option<String>,
    /// Clear folder explicitly back to vault root when `true`.
    #[serde(default)]
    pub clear_folder: bool,
    /// Updated pinned flag.
    #[serde(default)]
    pub pinned: Option<bool>,
}

impl DomainValidate for UpdateNoteRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if let Some(title) = &self.title {
            validate_non_empty("title", title, 200)?;
        }
        if let Some(content) = &self.content_markdown
            && content.chars().count() > 200_000
        {
            return Err(DomainError::Validation(
                "content_markdown must be at most 200000 characters".to_owned(),
            ));
        }
        if let Some(tags) = &self.tags {
            validate_tags(tags)?;
        }
        if let Some(folder) = &self.folder {
            let _ = normalize_folder(Some(folder.as_str()))?;
        }
        Ok(())
    }
}

fn validate_tags(tags: &[String]) -> Result<(), DomainError> {
    if tags.len() > 20 {
        return Err(DomainError::Validation(
            "at most 20 tags are allowed".to_owned(),
        ));
    }
    for tag in tags {
        validate_non_empty("tag", tag, 40)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Finance & Subscription DTOs
// ---------------------------------------------------------------------------

/// Request payload to create a financial transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateTransactionRequest {
    /// Income or expense.
    pub kind: TransactionKind,
    /// Strictly positive minor-unit amount.
    pub amount: Money,
    /// Category label (1..=80 chars).
    pub category: String,
    /// Description (max 500 chars).
    #[serde(default)]
    pub description: String,
    /// Date of transaction.
    pub occurred_on: NaiveDate,
}

impl DomainValidate for CreateTransactionRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if !self.amount.is_positive() {
            return Err(DomainError::Validation(
                "transaction amount must be strictly positive".to_owned(),
            ));
        }
        validate_non_empty("category", &self.category, 80)?;
        validate_optional_max("description", Some(&self.description), 500)?;
        Ok(())
    }
}

/// Partial update payload for an existing transaction.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UpdateTransactionRequest {
    /// Updated kind.
    #[serde(default)]
    pub kind: Option<TransactionKind>,
    /// Updated positive monetary amount.
    #[serde(default)]
    pub amount: Option<Money>,
    /// Updated category.
    #[serde(default)]
    pub category: Option<String>,
    /// Updated description.
    #[serde(default)]
    pub description: Option<String>,
    /// Updated transaction date.
    #[serde(default)]
    pub occurred_on: Option<NaiveDate>,
}

impl DomainValidate for UpdateTransactionRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if let Some(amount) = self.amount
            && !amount.is_positive()
        {
            return Err(DomainError::Validation(
                "transaction amount must be strictly positive".to_owned(),
            ));
        }
        if let Some(category) = &self.category {
            validate_non_empty("category", category, 80)?;
        }
        validate_optional_max("description", self.description.as_deref(), 500)?;
        Ok(())
    }
}

/// Request payload to create a recurring subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateSubscriptionRequest {
    /// Provider or service name (1..=120 chars).
    pub name: String,
    /// Strictly positive minor-unit recurring price.
    pub amount: Money,
    /// Billing cadence.
    pub billing_cycle: BillingCycle,
    /// Next renewal calendar date.
    pub next_renewal_date: NaiveDate,
    /// Whether active (defaults to `true`).
    #[serde(default)]
    pub active: Option<bool>,
    /// Optional notes (max 2,000 chars).
    #[serde(default)]
    pub notes: Option<String>,
}

impl DomainValidate for CreateSubscriptionRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("name", &self.name, 120)?;
        if !self.amount.is_positive() {
            return Err(DomainError::Validation(
                "subscription amount must be strictly positive".to_owned(),
            ));
        }
        validate_optional_max("notes", self.notes.as_deref(), 2_000)?;
        Ok(())
    }
}

/// Partial update payload for an existing subscription.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UpdateSubscriptionRequest {
    /// Updated service name.
    #[serde(default)]
    pub name: Option<String>,
    /// Updated positive recurring price.
    #[serde(default)]
    pub amount: Option<Money>,
    /// Updated cadence.
    #[serde(default)]
    pub billing_cycle: Option<BillingCycle>,
    /// Updated next renewal date.
    #[serde(default)]
    pub next_renewal_date: Option<NaiveDate>,
    /// Updated active flag.
    #[serde(default)]
    pub active: Option<bool>,
    /// Updated notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Clear notes explicitly when `true`.
    #[serde(default)]
    pub clear_notes: bool,
}

impl DomainValidate for UpdateSubscriptionRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if let Some(name) = &self.name {
            validate_non_empty("name", name, 120)?;
        }
        if let Some(amount) = self.amount
            && !amount.is_positive()
        {
            return Err(DomainError::Validation(
                "subscription amount must be strictly positive".to_owned(),
            ));
        }
        validate_optional_max("notes", self.notes.as_deref(), 2_000)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Document Archive DTOs
// ---------------------------------------------------------------------------

/// Request payload to create a document archive record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreateDocumentRequest {
    /// Display title (1..=200 chars).
    pub title: String,
    /// Document category (1..=80 chars).
    pub category: String,
    /// Optional initial file name (populated or updated on file upload).
    #[serde(default)]
    pub file_name: Option<String>,
    /// Optional initial MIME type.
    #[serde(default)]
    pub mime_type: Option<String>,
    /// Optional expiry or warranty end date.
    #[serde(default)]
    pub expires_on: Option<NaiveDate>,
    /// Optional notes (max 5,000 chars).
    #[serde(default)]
    pub notes: Option<String>,
}

impl DomainValidate for CreateDocumentRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        validate_non_empty("title", &self.title, 200)?;
        validate_non_empty("category", &self.category, 80)?;
        validate_optional_max("file_name", self.file_name.as_deref(), 255)?;
        validate_optional_max("mime_type", self.mime_type.as_deref(), 120)?;
        validate_optional_max("notes", self.notes.as_deref(), 5_000)?;
        Ok(())
    }
}

/// Partial update payload for an existing document archive record.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UpdateDocumentRequest {
    /// Updated title.
    #[serde(default)]
    pub title: Option<String>,
    /// Updated category.
    #[serde(default)]
    pub category: Option<String>,
    /// Updated expiry date.
    #[serde(default)]
    pub expires_on: Option<NaiveDate>,
    /// Clear expiry date explicitly when `true`.
    #[serde(default)]
    pub clear_expires_on: bool,
    /// Updated notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Clear notes explicitly when `true`.
    #[serde(default)]
    pub clear_notes: bool,
}

impl DomainValidate for UpdateDocumentRequest {
    fn validate_domain(&self) -> Result<(), DomainError> {
        if let Some(title) = &self.title {
            validate_non_empty("title", title, 200)?;
        }
        if let Some(category) = &self.category {
            validate_non_empty("category", category, 80)?;
        }
        validate_optional_max("notes", self.notes.as_deref(), 5_000)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Sync, Dashboard, Search, Health, ProblemDetails DTOs
// ---------------------------------------------------------------------------

/// Changed and soft-deleted delta items for a single entity type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct EntityDelta<T> {
    /// Active records created or updated since the requested cursor.
    pub changed: Vec<T>,
    /// Identifiers of records soft-deleted since the requested cursor.
    pub deleted: Vec<EntityId>,
}

impl<T> Default for EntityDelta<T> {
    fn default() -> Self {
        Self {
            changed: Vec::new(),
            deleted: Vec::new(),
        }
    }
}

/// Incremental synchronization payload returned by `GET /api/v1/sync`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SyncDeltaResponse {
    /// Server-side watermark timestamp to pass as `since` on the next sync.
    pub server_cursor: DateTime<Utc>,
    /// Task deltas.
    pub tasks: EntityDelta<Task>,
    /// Habit deltas.
    pub habits: EntityDelta<Habit>,
    /// Habit log deltas.
    pub habit_logs: EntityDelta<HabitLog>,
    /// Note deltas.
    pub notes: EntityDelta<Note>,
    /// Financial transaction deltas.
    pub transactions: EntityDelta<Transaction>,
    /// Subscription deltas.
    pub subscriptions: EntityDelta<Subscription>,
    /// Document archive deltas.
    pub documents: EntityDelta<DocumentRecord>,
}

/// Aggregated financial totals for a single currency in the current month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CurrencyTotals {
    /// Currency for these totals.
    pub currency: Currency,
    /// Sum of income transactions in minor units.
    pub income_minor_units: i64,
    /// Sum of expense transactions in minor units.
    pub expense_minor_units: i64,
    /// Net balance (`income - expense`) in minor units.
    pub net_minor_units: i64,
}

/// Classification of an upcoming dashboard reminder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReminderKind {
    /// Upcoming task deadline.
    TaskDue,
    /// Upcoming recurring subscription renewal.
    SubscriptionRenewal,
    /// Upcoming document or warranty expiration.
    DocumentExpiry,
}

/// Actionable upcoming item surfaced on the dashboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ReminderItem {
    /// Underlying entity identifier.
    pub id: EntityId,
    /// Owning module.
    pub module: ModuleId,
    /// Kind of reminder.
    pub kind: ReminderKind,
    /// Human-readable title.
    pub title: String,
    /// Target calendar date.
    pub due_date: NaiveDate,
    /// Signed days remaining relative to today (negative means overdue).
    pub days_remaining: i64,
}

/// Cross-module summary rendered on the main personal control panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DashboardSummary {
    /// Tasks in `todo` or `in_progress` state.
    pub open_tasks_count: usize,
    /// Tasks marked `done` updated today (UTC).
    pub completed_tasks_today: usize,
    /// Active habits count.
    pub active_habits_count: usize,
    /// Habit check-ins logged in the current ISO week.
    pub habit_logs_this_week: usize,
    /// Pinned notes count.
    pub pinned_notes_count: usize,
    /// Total active notes count.
    pub total_notes_count: usize,
    /// Current-month financial totals grouped by currency.
    pub monthly_finance: Vec<CurrencyTotals>,
    /// Active recurring subscriptions count.
    pub active_subscriptions_count: usize,
    /// Total archived documents count.
    pub total_documents_count: usize,
    /// Documents expiring within the next 30 days (including overdue).
    pub expiring_documents_count: usize,
    /// Upcoming tasks, renewals, and expirations sorted by date.
    pub upcoming_reminders: Vec<ReminderItem>,
    /// Snapshot timestamp (UTC).
    pub generated_at: DateTime<Utc>,
}

/// Universal search match returned by command palette (`Ctrl+K`) queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SearchHit {
    /// Matched entity identifier.
    pub id: EntityId,
    /// Module owning the matched entity.
    pub module: ModuleId,
    /// Primary title or name.
    pub title: String,
    /// Contextual excerpt.
    pub snippet: String,
    /// Last modification timestamp.
    pub updated_at: DateTime<Utc>,
}

/// Health-check payload returned by `GET /api/v1/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Service status (`"ok"`).
    pub status: String,
    /// Build version string.
    pub version: String,
    /// Current UTC timestamp.
    pub timestamp: DateTime<Utc>,
}

/// RFC 7807 `application/problem+json` error payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ProblemDetails {
    /// URI reference identifying the problem type.
    #[serde(rename = "type")]
    pub problem_type: String,
    /// Short, human-readable summary of the problem type.
    pub title: String,
    /// HTTP status code generated by the origin server.
    pub status: u16,
    /// Human-readable explanation specific to this occurrence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// URI reference identifying the specific occurrence of the problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    /// Machine-readable application error code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

impl ProblemDetails {
    /// Constructs a generic RFC 7807 `ProblemDetails` value.
    pub fn new(
        status: u16,
        title: impl Into<String>,
        detail: impl Into<String>,
        code: impl Into<String>,
    ) -> Self {
        let code_str = code.into();
        Self {
            problem_type: format!("https://myland.local/problems/{code_str}"),
            title: title.into(),
            status,
            detail: Some(detail.into()),
            instance: None,
            code: Some(code_str),
        }
    }

    /// Attaches a request path or instance URI.
    #[must_use]
    pub fn with_instance(mut self, instance: impl Into<String>) -> Self {
        self.instance = Some(instance.into());
        self
    }

    /// Builds a `400 Bad Request` problem.
    pub fn bad_request(detail: impl Into<String>) -> Self {
        Self::new(400, "Bad Request", detail, "bad_request")
    }

    /// Builds a `401 Unauthorized` problem.
    pub fn unauthorized(detail: impl Into<String>) -> Self {
        Self::new(401, "Unauthorized", detail, "unauthorized")
    }

    /// Builds a `403 Forbidden` problem.
    pub fn forbidden(detail: impl Into<String>) -> Self {
        Self::new(403, "Forbidden", detail, "forbidden")
    }

    /// Builds a `404 Not Found` problem.
    pub fn not_found(detail: impl Into<String>) -> Self {
        Self::new(404, "Not Found", detail, "not_found")
    }

    /// Builds a `409 Conflict` problem.
    pub fn conflict(detail: impl Into<String>) -> Self {
        Self::new(409, "Conflict", detail, "conflict")
    }

    /// Builds a `413 Payload Too Large` problem.
    pub fn payload_too_large(detail: impl Into<String>) -> Self {
        Self::new(413, "Payload Too Large", detail, "payload_too_large")
    }

    /// Builds a `422 Unprocessable Entity` problem.
    pub fn unprocessable_entity(detail: impl Into<String>) -> Self {
        Self::new(422, "Unprocessable Entity", detail, "validation_error")
    }

    /// Builds a `500 Internal Server Error` problem.
    pub fn internal_server_error(detail: impl Into<String>) -> Self {
        Self::new(
            500,
            "Internal Server Error",
            detail,
            "internal_server_error",
        )
    }
}
