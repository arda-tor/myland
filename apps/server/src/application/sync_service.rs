use crate::domain::error::DomainError;
use crate::domain::ports::{
    DocumentRepository, FinanceRepository, HabitRepository, NoteRepository, TaskRepository,
};
use chrono::{DateTime, Utc};
use myland_core::{EntityDelta, EntityId, SyncDeltaResponse};
use std::sync::Arc;

/// Application service assembling incremental delta payloads for desktop/offline clients.
#[derive(Debug, Clone)]
pub struct SyncService {
    tasks: Arc<dyn TaskRepository>,
    habits: Arc<dyn HabitRepository>,
    notes: Arc<dyn NoteRepository>,
    finance: Arc<dyn FinanceRepository>,
    documents: Arc<dyn DocumentRepository>,
}

impl SyncService {
    /// Creates a new `SyncService`.
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        habits: Arc<dyn HabitRepository>,
        notes: Arc<dyn NoteRepository>,
        finance: Arc<dyn FinanceRepository>,
        documents: Arc<dyn DocumentRepository>,
    ) -> Self {
        Self {
            tasks,
            habits,
            notes,
            finance,
            documents,
        }
    }

    /// Computes changed and soft-deleted entities across all 7 domain tables since `since`.
    pub async fn get_delta(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<SyncDeltaResponse, DomainError> {
        let server_cursor = Utc::now();

        let (tasks, habits, habit_logs, notes, transactions, subscriptions, documents) = tokio::try_join!(
            self.tasks.list_changes_since(since),
            self.habits.list_habit_changes_since(since),
            self.habits.list_log_changes_since(since),
            self.notes.list_changes_since(since),
            self.finance.list_transaction_changes_since(since),
            self.finance.list_subscription_changes_since(since),
            self.documents.list_changes_since(since),
        )?;

        Ok(SyncDeltaResponse {
            server_cursor,
            tasks: partition_delta(tasks, |t| (t.id, t.deleted_at.is_some())),
            habits: partition_delta(habits, |h| (h.id, h.deleted_at.is_some())),
            habit_logs: partition_delta(habit_logs, |l| (l.id, l.deleted_at.is_some())),
            notes: partition_delta(notes, |n| (n.id, n.deleted_at.is_some())),
            transactions: partition_delta(transactions, |t| (t.id, t.deleted_at.is_some())),
            subscriptions: partition_delta(subscriptions, |s| (s.id, s.deleted_at.is_some())),
            documents: partition_delta(documents, |d| (d.id, d.deleted_at.is_some())),
        })
    }
}

fn partition_delta<T, F>(items: Vec<T>, inspect: F) -> EntityDelta<T>
where
    F: Fn(&T) -> (EntityId, bool),
{
    let mut changed = Vec::new();
    let mut deleted = Vec::new();
    for item in items {
        let (id, is_deleted) = inspect(&item);
        if is_deleted {
            deleted.push(id);
        } else {
            changed.push(item);
        }
    }
    EntityDelta { changed, deleted }
}
