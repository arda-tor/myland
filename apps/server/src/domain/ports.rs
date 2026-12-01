use crate::domain::entities::{
    AccessTokenClaims, IdempotencyRecord, RefreshTokenRecord, UploadedBlob, User,
};
use crate::domain::error::DomainError;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use myland_core::{
    DocumentRecord, EntityId, Habit, HabitLog, Note, Subscription, Task, Transaction,
};
use std::fmt::Debug;

/// Persistence port for the single owner account.
#[async_trait]
pub trait UserRepository: Send + Sync + Debug {
    /// Counts registered user accounts (single-user guard checks `== 0`).
    async fn count_users(&self) -> Result<i64, DomainError>;
    /// Looks up a user by normalized email.
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
    /// Looks up a user by ID.
    async fn find_by_id(&self, id: EntityId) -> Result<Option<User>, DomainError>;
    /// Persists a new user atomically enforcing single-user constraint.
    async fn create_single_user(&self, user: &User) -> Result<(), DomainError>;
}

/// Persistence port for hashed rotating refresh tokens.
#[async_trait]
pub trait RefreshTokenRepository: Send + Sync + Debug {
    /// Stores a new hashed refresh token record.
    async fn store(&self, record: &RefreshTokenRecord) -> Result<(), DomainError>;
    /// Finds a refresh token record by its `SHA-256` hex hash.
    async fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<RefreshTokenRecord>, DomainError>;
    /// Marks a single refresh token as revoked.
    async fn revoke(&self, id: EntityId, revoked_at: DateTime<Utc>) -> Result<(), DomainError>;
    /// Revokes all active refresh tokens for a user (used on reuse detection).
    async fn revoke_all_for_user(
        &self,
        user_id: EntityId,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
}

/// Persistence port for HTTP `Idempotency-Key` records.
#[async_trait]
pub trait IdempotencyRepository: Send + Sync + Debug {
    /// Finds an existing idempotent response for the given user, key, method, and path.
    async fn find(
        &self,
        user_id: EntityId,
        key: &str,
        method: &str,
        path: &str,
    ) -> Result<Option<IdempotencyRecord>, DomainError>;
    /// Stores a completed idempotent response.
    async fn save(&self, record: &IdempotencyRecord) -> Result<(), DomainError>;
}

/// Persistence port for tasks.
#[async_trait]
pub trait TaskRepository: Send + Sync + Debug {
    /// Lists all non-deleted tasks.
    async fn list_active(&self) -> Result<Vec<Task>, DomainError>;
    /// Finds a non-deleted task by ID.
    async fn find_by_id(&self, id: EntityId) -> Result<Option<Task>, DomainError>;
    /// Inserts a new task.
    async fn create(&self, task: &Task) -> Result<(), DomainError>;
    /// Updates an existing non-deleted task.
    async fn update(&self, task: &Task) -> Result<(), DomainError>;
    /// Soft-deletes a task by setting `deleted_at` and `updated_at`.
    async fn soft_delete(&self, id: EntityId, deleted_at: DateTime<Utc>)
    -> Result<(), DomainError>;
    /// Returns all tasks (active and soft-deleted) updated strictly after `since` (or all if `None`).
    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Task>, DomainError>;
}

/// Persistence port for habits and habit completion logs.
#[async_trait]
pub trait HabitRepository: Send + Sync + Debug {
    /// Lists all non-deleted habits.
    async fn list_active_habits(&self) -> Result<Vec<Habit>, DomainError>;
    /// Finds a non-deleted habit by ID.
    async fn find_habit_by_id(&self, id: EntityId) -> Result<Option<Habit>, DomainError>;
    /// Inserts a new habit.
    async fn create_habit(&self, habit: &Habit) -> Result<(), DomainError>;
    /// Updates an existing non-deleted habit.
    async fn update_habit(&self, habit: &Habit) -> Result<(), DomainError>;
    /// Soft-deletes a habit.
    async fn soft_delete_habit(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
    /// Returns all habits changed after `since`.
    async fn list_habit_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Habit>, DomainError>;

    /// Lists all non-deleted logs for a given habit.
    async fn list_logs_for_habit(&self, habit_id: EntityId) -> Result<Vec<HabitLog>, DomainError>;
    /// Lists all non-deleted habit logs across all habits.
    async fn list_active_logs(&self) -> Result<Vec<HabitLog>, DomainError>;
    /// Inserts a new habit log entry.
    async fn create_log(&self, log: &HabitLog) -> Result<(), DomainError>;
    /// Soft-deletes a habit log entry.
    async fn soft_delete_log(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
    /// Returns all habit logs changed after `since`.
    async fn list_log_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<HabitLog>, DomainError>;
}

/// Persistence port for Markdown notes.
#[async_trait]
pub trait NoteRepository: Send + Sync + Debug {
    /// Lists all non-deleted notes.
    async fn list_active(&self) -> Result<Vec<Note>, DomainError>;
    /// Finds a non-deleted note by ID.
    async fn find_by_id(&self, id: EntityId) -> Result<Option<Note>, DomainError>;
    /// Inserts a new note.
    async fn create(&self, note: &Note) -> Result<(), DomainError>;
    /// Updates an existing note.
    async fn update(&self, note: &Note) -> Result<(), DomainError>;
    /// Soft-deletes a note.
    async fn soft_delete(&self, id: EntityId, deleted_at: DateTime<Utc>)
    -> Result<(), DomainError>;
    /// Returns all notes changed after `since`.
    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Note>, DomainError>;
}

/// Persistence port for personal finance transactions and recurring subscriptions.
#[async_trait]
pub trait FinanceRepository: Send + Sync + Debug {
    /// Lists all non-deleted transactions.
    async fn list_active_transactions(&self) -> Result<Vec<Transaction>, DomainError>;
    /// Finds a non-deleted transaction by ID.
    async fn find_transaction_by_id(
        &self,
        id: EntityId,
    ) -> Result<Option<Transaction>, DomainError>;
    /// Inserts a new transaction.
    async fn create_transaction(&self, tx: &Transaction) -> Result<(), DomainError>;
    /// Updates an existing transaction.
    async fn update_transaction(&self, tx: &Transaction) -> Result<(), DomainError>;
    /// Soft-deletes a transaction.
    async fn soft_delete_transaction(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
    /// Returns all transactions changed after `since`.
    async fn list_transaction_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Transaction>, DomainError>;

    /// Lists all non-deleted subscriptions.
    async fn list_active_subscriptions(&self) -> Result<Vec<Subscription>, DomainError>;
    /// Finds a non-deleted subscription by ID.
    async fn find_subscription_by_id(
        &self,
        id: EntityId,
    ) -> Result<Option<Subscription>, DomainError>;
    /// Inserts a new subscription.
    async fn create_subscription(&self, sub: &Subscription) -> Result<(), DomainError>;
    /// Updates an existing subscription.
    async fn update_subscription(&self, sub: &Subscription) -> Result<(), DomainError>;
    /// Soft-deletes a subscription.
    async fn soft_delete_subscription(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
    /// Returns all subscriptions changed after `since`.
    async fn list_subscription_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Subscription>, DomainError>;
}

/// Persistence port for archived document metadata.
#[async_trait]
pub trait DocumentRepository: Send + Sync + Debug {
    /// Lists all non-deleted document records.
    async fn list_active(&self) -> Result<Vec<DocumentRecord>, DomainError>;
    /// Finds a non-deleted document record by ID.
    async fn find_by_id(&self, id: EntityId) -> Result<Option<DocumentRecord>, DomainError>;
    /// Inserts a new document record.
    async fn create(&self, doc: &DocumentRecord) -> Result<(), DomainError>;
    /// Updates an existing document record.
    async fn update(&self, doc: &DocumentRecord) -> Result<(), DomainError>;
    /// Soft-deletes a document record.
    async fn soft_delete(&self, id: EntityId, deleted_at: DateTime<Utc>)
    -> Result<(), DomainError>;
    /// Returns all document records changed after `since`.
    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<DocumentRecord>, DomainError>;
}

/// Binary object storage port for uploaded document files.
#[async_trait]
pub trait BlobStore: Send + Sync + Debug {
    /// Stores binary content for a document and returns size + `SHA-256` digest.
    async fn put(&self, doc_id: EntityId, data: &[u8]) -> Result<UploadedBlob, DomainError>;
    /// Reads stored binary content for a document.
    async fn get(&self, doc_id: EntityId) -> Result<Vec<u8>, DomainError>;
    /// Removes stored binary content if present.
    async fn delete(&self, doc_id: EntityId) -> Result<(), DomainError>;
}

/// Password hashing and verification port.
pub trait PasswordHasher: Send + Sync + Debug {
    /// Computes an Argon2id password hash string.
    fn hash_password(&self, password: &str) -> Result<String, DomainError>;
    /// Verifies a plaintext password against an existing hash string.
    fn verify_password(&self, password: &str, hash: &str) -> Result<bool, DomainError>;
}

/// Access JWT and rotating refresh token provider port.
pub trait TokenProvider: Send + Sync + Debug {
    /// Issues a signed access token along with its lifetime in seconds.
    fn issue_access_token(&self, user: &User) -> Result<(String, i64), DomainError>;
    /// Verifies a signed access token and extracts claims.
    fn verify_access_token(&self, token: &str) -> Result<AccessTokenClaims, DomainError>;
    /// Generates a cryptographically random opaque refresh token.
    fn generate_refresh_token(&self) -> String;
    /// Deterministically hashes an opaque refresh token using `SHA-256`.
    fn hash_refresh_token(&self, token: &str) -> String;
    /// Returns the refresh token lifetime in seconds.
    fn refresh_token_ttl_seconds(&self) -> i64;
}
