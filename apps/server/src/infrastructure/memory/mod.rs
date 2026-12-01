use crate::application::MAX_UPLOAD_BYTES;
use crate::domain::entities::{IdempotencyRecord, RefreshTokenRecord, UploadedBlob, User};
use crate::domain::error::DomainError;
use crate::domain::ports::{
    BlobStore, DocumentRepository, FinanceRepository, HabitRepository, IdempotencyRepository,
    NoteRepository, RefreshTokenRepository, TaskRepository, UserRepository,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use myland_core::{
    DocumentRecord, EntityId, Habit, HabitLog, Note, Subscription, Task, Transaction,
};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

type IdempotencyKey = (EntityId, String, String, String);
type IdempotencyMap = Arc<RwLock<HashMap<IdempotencyKey, IdempotencyRecord>>>;

/// Shared thread-safe in-memory backing store for fast, hermetic unit and HTTP integration tests.
#[derive(Debug, Default, Clone)]
pub struct InMemoryStore {
    users: Arc<RwLock<HashMap<EntityId, User>>>,
    refresh_tokens: Arc<RwLock<HashMap<EntityId, RefreshTokenRecord>>>,
    idempotency: IdempotencyMap,
    tasks: Arc<RwLock<HashMap<EntityId, Task>>>,
    habits: Arc<RwLock<HashMap<EntityId, Habit>>>,
    habit_logs: Arc<RwLock<HashMap<EntityId, HabitLog>>>,
    notes: Arc<RwLock<HashMap<EntityId, Note>>>,
    transactions: Arc<RwLock<HashMap<EntityId, Transaction>>>,
    subscriptions: Arc<RwLock<HashMap<EntityId, Subscription>>>,
    documents: Arc<RwLock<HashMap<EntityId, DocumentRecord>>>,
    blobs: Arc<RwLock<HashMap<EntityId, Vec<u8>>>>,
}

impl InMemoryStore {
    /// Creates an empty `InMemoryStore`.
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl UserRepository for InMemoryStore {
    async fn count_users(&self) -> Result<i64, DomainError> {
        let len = self.users.read().await.len();
        i64::try_from(len).map_err(|_| DomainError::Repository("user count overflow".to_owned()))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let guard = self.users.read().await;
        Ok(guard.values().find(|u| u.email == email).cloned())
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<User>, DomainError> {
        Ok(self.users.read().await.get(&id).cloned())
    }

    async fn create_single_user(&self, user: &User) -> Result<(), DomainError> {
        let mut guard = self.users.write().await;
        if !guard.is_empty() {
            return Err(DomainError::SetupAlreadyCompleted);
        }
        guard.insert(user.id, user.clone());
        Ok(())
    }
}

#[async_trait]
impl RefreshTokenRepository for InMemoryStore {
    async fn store(&self, record: &RefreshTokenRecord) -> Result<(), DomainError> {
        self.refresh_tokens
            .write()
            .await
            .insert(record.id, record.clone());
        Ok(())
    }

    async fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<RefreshTokenRecord>, DomainError> {
        let guard = self.refresh_tokens.read().await;
        Ok(guard.values().find(|r| r.token_hash == token_hash).cloned())
    }

    async fn revoke(&self, id: EntityId, revoked_at: DateTime<Utc>) -> Result<(), DomainError> {
        if let Some(rec) = self.refresh_tokens.write().await.get_mut(&id) {
            rec.revoked_at = Some(revoked_at);
        }
        Ok(())
    }

    async fn revoke_all_for_user(
        &self,
        user_id: EntityId,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let mut guard = self.refresh_tokens.write().await;
        for rec in guard.values_mut() {
            if rec.user_id == user_id && rec.revoked_at.is_none() {
                rec.revoked_at = Some(revoked_at);
            }
        }
        Ok(())
    }
}

#[async_trait]
impl IdempotencyRepository for InMemoryStore {
    async fn find(
        &self,
        user_id: EntityId,
        key: &str,
        method: &str,
        path: &str,
    ) -> Result<Option<IdempotencyRecord>, DomainError> {
        let lookup = (user_id, key.to_owned(), method.to_owned(), path.to_owned());
        Ok(self.idempotency.read().await.get(&lookup).cloned())
    }

    async fn save(&self, record: &IdempotencyRecord) -> Result<(), DomainError> {
        let key = (
            record.user_id,
            record.key.clone(),
            record.method.clone(),
            record.path.clone(),
        );
        self.idempotency.write().await.insert(key, record.clone());
        Ok(())
    }
}

#[async_trait]
impl TaskRepository for InMemoryStore {
    async fn list_active(&self) -> Result<Vec<Task>, DomainError> {
        Ok(self
            .tasks
            .read()
            .await
            .values()
            .filter(|t| t.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<Task>, DomainError> {
        Ok(self
            .tasks
            .read()
            .await
            .get(&id)
            .filter(|t| t.deleted_at.is_none())
            .cloned())
    }

    async fn create(&self, task: &Task) -> Result<(), DomainError> {
        self.tasks.write().await.insert(task.id, task.clone());
        Ok(())
    }

    async fn update(&self, task: &Task) -> Result<(), DomainError> {
        self.tasks.write().await.insert(task.id, task.clone());
        Ok(())
    }

    async fn soft_delete(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(task) = self.tasks.write().await.get_mut(&id) {
            task.deleted_at = Some(deleted_at);
            task.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Task>, DomainError> {
        Ok(self
            .tasks
            .read()
            .await
            .values()
            .filter(|t| since.is_none_or(|ts| t.updated_at > ts))
            .cloned()
            .collect())
    }
}

#[async_trait]
impl HabitRepository for InMemoryStore {
    async fn list_active_habits(&self) -> Result<Vec<Habit>, DomainError> {
        Ok(self
            .habits
            .read()
            .await
            .values()
            .filter(|h| h.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn find_habit_by_id(&self, id: EntityId) -> Result<Option<Habit>, DomainError> {
        Ok(self
            .habits
            .read()
            .await
            .get(&id)
            .filter(|h| h.deleted_at.is_none())
            .cloned())
    }

    async fn create_habit(&self, habit: &Habit) -> Result<(), DomainError> {
        self.habits.write().await.insert(habit.id, habit.clone());
        Ok(())
    }

    async fn update_habit(&self, habit: &Habit) -> Result<(), DomainError> {
        self.habits.write().await.insert(habit.id, habit.clone());
        Ok(())
    }

    async fn soft_delete_habit(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(habit) = self.habits.write().await.get_mut(&id) {
            habit.deleted_at = Some(deleted_at);
            habit.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_habit_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Habit>, DomainError> {
        Ok(self
            .habits
            .read()
            .await
            .values()
            .filter(|h| since.is_none_or(|ts| h.updated_at > ts))
            .cloned()
            .collect())
    }

    async fn list_logs_for_habit(&self, habit_id: EntityId) -> Result<Vec<HabitLog>, DomainError> {
        Ok(self
            .habit_logs
            .read()
            .await
            .values()
            .filter(|l| l.habit_id == habit_id && l.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn list_active_logs(&self) -> Result<Vec<HabitLog>, DomainError> {
        Ok(self
            .habit_logs
            .read()
            .await
            .values()
            .filter(|l| l.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn create_log(&self, log: &HabitLog) -> Result<(), DomainError> {
        self.habit_logs.write().await.insert(log.id, log.clone());
        Ok(())
    }

    async fn soft_delete_log(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(log) = self.habit_logs.write().await.get_mut(&id) {
            log.deleted_at = Some(deleted_at);
            log.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_log_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<HabitLog>, DomainError> {
        Ok(self
            .habit_logs
            .read()
            .await
            .values()
            .filter(|l| since.is_none_or(|ts| l.updated_at > ts))
            .cloned()
            .collect())
    }
}

#[async_trait]
impl NoteRepository for InMemoryStore {
    async fn list_active(&self) -> Result<Vec<Note>, DomainError> {
        Ok(self
            .notes
            .read()
            .await
            .values()
            .filter(|n| n.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<Note>, DomainError> {
        Ok(self
            .notes
            .read()
            .await
            .get(&id)
            .filter(|n| n.deleted_at.is_none())
            .cloned())
    }

    async fn create(&self, note: &Note) -> Result<(), DomainError> {
        self.notes.write().await.insert(note.id, note.clone());
        Ok(())
    }

    async fn update(&self, note: &Note) -> Result<(), DomainError> {
        self.notes.write().await.insert(note.id, note.clone());
        Ok(())
    }

    async fn soft_delete(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(note) = self.notes.write().await.get_mut(&id) {
            note.deleted_at = Some(deleted_at);
            note.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Note>, DomainError> {
        Ok(self
            .notes
            .read()
            .await
            .values()
            .filter(|n| since.is_none_or(|ts| n.updated_at > ts))
            .cloned()
            .collect())
    }
}

#[async_trait]
impl FinanceRepository for InMemoryStore {
    async fn list_active_transactions(&self) -> Result<Vec<Transaction>, DomainError> {
        Ok(self
            .transactions
            .read()
            .await
            .values()
            .filter(|t| t.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn find_transaction_by_id(
        &self,
        id: EntityId,
    ) -> Result<Option<Transaction>, DomainError> {
        Ok(self
            .transactions
            .read()
            .await
            .get(&id)
            .filter(|t| t.deleted_at.is_none())
            .cloned())
    }

    async fn create_transaction(&self, tx: &Transaction) -> Result<(), DomainError> {
        self.transactions.write().await.insert(tx.id, tx.clone());
        Ok(())
    }

    async fn update_transaction(&self, tx: &Transaction) -> Result<(), DomainError> {
        self.transactions.write().await.insert(tx.id, tx.clone());
        Ok(())
    }

    async fn soft_delete_transaction(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(tx) = self.transactions.write().await.get_mut(&id) {
            tx.deleted_at = Some(deleted_at);
            tx.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_transaction_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Transaction>, DomainError> {
        Ok(self
            .transactions
            .read()
            .await
            .values()
            .filter(|t| since.is_none_or(|ts| t.updated_at > ts))
            .cloned()
            .collect())
    }

    async fn list_active_subscriptions(&self) -> Result<Vec<Subscription>, DomainError> {
        Ok(self
            .subscriptions
            .read()
            .await
            .values()
            .filter(|s| s.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn find_subscription_by_id(
        &self,
        id: EntityId,
    ) -> Result<Option<Subscription>, DomainError> {
        Ok(self
            .subscriptions
            .read()
            .await
            .get(&id)
            .filter(|s| s.deleted_at.is_none())
            .cloned())
    }

    async fn create_subscription(&self, sub: &Subscription) -> Result<(), DomainError> {
        self.subscriptions.write().await.insert(sub.id, sub.clone());
        Ok(())
    }

    async fn update_subscription(&self, sub: &Subscription) -> Result<(), DomainError> {
        self.subscriptions.write().await.insert(sub.id, sub.clone());
        Ok(())
    }

    async fn soft_delete_subscription(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(sub) = self.subscriptions.write().await.get_mut(&id) {
            sub.deleted_at = Some(deleted_at);
            sub.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_subscription_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Subscription>, DomainError> {
        Ok(self
            .subscriptions
            .read()
            .await
            .values()
            .filter(|s| since.is_none_or(|ts| s.updated_at > ts))
            .cloned()
            .collect())
    }
}

#[async_trait]
impl DocumentRepository for InMemoryStore {
    async fn list_active(&self) -> Result<Vec<DocumentRecord>, DomainError> {
        Ok(self
            .documents
            .read()
            .await
            .values()
            .filter(|d| d.deleted_at.is_none())
            .cloned()
            .collect())
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<DocumentRecord>, DomainError> {
        Ok(self
            .documents
            .read()
            .await
            .get(&id)
            .filter(|d| d.deleted_at.is_none())
            .cloned())
    }

    async fn create(&self, doc: &DocumentRecord) -> Result<(), DomainError> {
        self.documents.write().await.insert(doc.id, doc.clone());
        Ok(())
    }

    async fn update(&self, doc: &DocumentRecord) -> Result<(), DomainError> {
        self.documents.write().await.insert(doc.id, doc.clone());
        Ok(())
    }

    async fn soft_delete(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        if let Some(doc) = self.documents.write().await.get_mut(&id) {
            doc.deleted_at = Some(deleted_at);
            doc.updated_at = deleted_at;
        }
        Ok(())
    }

    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<DocumentRecord>, DomainError> {
        Ok(self
            .documents
            .read()
            .await
            .values()
            .filter(|d| since.is_none_or(|ts| d.updated_at > ts))
            .cloned()
            .collect())
    }
}

#[async_trait]
impl BlobStore for InMemoryStore {
    async fn put(&self, doc_id: EntityId, data: &[u8]) -> Result<UploadedBlob, DomainError> {
        let len_u64 = u64::try_from(data.len()).unwrap_or(u64::MAX);
        if len_u64 > MAX_UPLOAD_BYTES {
            return Err(DomainError::PayloadTooLarge {
                max_bytes: MAX_UPLOAD_BYTES,
            });
        }
        self.blobs.write().await.insert(doc_id, data.to_vec());
        let sha256 = hex::encode(Sha256::digest(data));
        let size_bytes = i64::try_from(data.len())
            .map_err(|_| DomainError::Storage("blob length exceeds i64".to_owned()))?;
        Ok(UploadedBlob { size_bytes, sha256 })
    }

    async fn get(&self, doc_id: EntityId) -> Result<Vec<u8>, DomainError> {
        self.blobs
            .read()
            .await
            .get(&doc_id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("blob for document {doc_id} not found")))
    }

    async fn delete(&self, doc_id: EntityId) -> Result<(), DomainError> {
        self.blobs.write().await.remove(&doc_id);
        Ok(())
    }
}
