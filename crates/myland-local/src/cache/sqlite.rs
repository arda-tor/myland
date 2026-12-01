//! Local SQLite WAL-mode cache and FTS5 universal search engine.
//!
//! Stores canonical mirrors of all 7 `MyLand` domain entities synchronized from
//! the VPS so reads, dashboard aggregations, and millisecond `Ctrl+K` universal
//! search work identically online and offline.

use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;
use std::sync::Mutex;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use myland_core::{
    BillingCycle, Currency, CurrencyTotals, DashboardSummary, DocumentRecord, EntityId, Habit,
    HabitLog, ModuleId, Money, Note, ReminderItem, ReminderKind, SearchHit, Subscription,
    SyncCursor, SyncDeltaResponse, Task, TaskPriority, TaskStatus, Transaction, TransactionKind,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::LocalError;

const SCHEMA_SQL: &str = r"
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS sync_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL,
    priority TEXT NOT NULL,
    due_date TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS habits (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    target_per_week INTEGER NOT NULL,
    active INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS habit_logs (
    id TEXT PRIMARY KEY,
    habit_id TEXT NOT NULL,
    logged_date TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content_markdown TEXT NOT NULL,
    tags_json TEXT NOT NULL,
    folder TEXT,
    pinned INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS transactions (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    currency TEXT NOT NULL,
    category TEXT NOT NULL,
    description TEXT NOT NULL,
    occurred_on TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    currency TEXT NOT NULL,
    billing_cycle TEXT NOT NULL,
    next_renewal_date TEXT NOT NULL,
    active INTEGER NOT NULL,
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    category TEXT NOT NULL,
    file_name TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    sha256 TEXT NOT NULL,
    expires_on TEXT,
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_tasks_due ON tasks(due_date) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_habit_logs_habit ON habit_logs(habit_id, logged_date) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_notes_pinned ON notes(pinned, updated_at) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_tx_occurred ON transactions(occurred_on) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_subs_renewal ON subscriptions(next_renewal_date) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_docs_expires ON documents(expires_on) WHERE deleted_at IS NULL;

CREATE VIRTUAL TABLE IF NOT EXISTS search_index USING fts5(
    entity_id UNINDEXED,
    module UNINDEXED,
    title,
    body,
    updated_at UNINDEXED,
    tokenize = 'unicode61'
);
";

/// Thread-safe local SQLite WAL cache with integrated FTS5 search index.
#[derive(Debug)]
pub struct SqliteCache {
    conn: Mutex<Connection>,
}

impl SqliteCache {
    /// Opens or creates a persistent SQLite cache at the given file path.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, LocalError> {
        let path_ref = path.as_ref();
        if let Some(parent) = path_ref.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                LocalError::Storage(format!("failed to create cache directory: {err}"))
            })?;
        }
        let conn = Connection::open(path_ref)
            .map_err(|err| LocalError::Storage(format!("failed to open sqlite cache: {err}")))?;
        Self::init(conn)
    }

    /// Creates an ephemeral in-memory SQLite cache (useful for tests).
    pub fn open_in_memory() -> Result<Self, LocalError> {
        let conn = Connection::open_in_memory().map_err(|err| {
            LocalError::Storage(format!("failed to open in-memory sqlite cache: {err}"))
        })?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, LocalError> {
        conn.execute_batch(SCHEMA_SQL)
            .map_err(|err| LocalError::Storage(format!("failed to initialize schema: {err}")))?;
        ensure_notes_folder_column(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>, LocalError> {
        self.conn
            .lock()
            .map_err(|err| LocalError::Storage(format!("sqlite cache lock poisoned: {err}")))
    }

    /// Returns the currently active SQLite journal mode (e.g. `"wal"` for file DBs).
    pub fn journal_mode(&self) -> Result<String, LocalError> {
        let conn = self.lock_conn()?;
        conn.query_row("PRAGMA journal_mode;", [], |row| row.get::<_, String>(0))
            .map_err(storage_err)
    }

    /// Returns the last persisted server sync cursor, if any.
    pub fn sync_cursor(&self) -> Result<Option<SyncCursor>, LocalError> {
        let conn = self.lock_conn()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value FROM sync_meta WHERE key = 'last_cursor'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        match raw {
            Some(ts) => Ok(Some(SyncCursor::from_datetime(parse_dt(&ts)?))),
            None => Ok(None),
        }
    }

    /// Returns the timestamp of the last successful sync, if any.
    pub fn last_synced_at(&self) -> Result<Option<DateTime<Utc>>, LocalError> {
        let conn = self.lock_conn()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value FROM sync_meta WHERE key = 'last_synced_at'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        match raw {
            Some(ts) => Ok(Some(parse_dt(&ts)?)),
            None => Ok(None),
        }
    }

    /// Atomically applies a delta payload from `/api/v1/sync` to all entity tables,
    /// the FTS5 `search_index`, and the sync cursor metadata.
    pub fn apply_sync_delta(&self, delta: &SyncDeltaResponse) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;

        for task in &delta.tasks.changed {
            upsert_task_tx(&tx, task)?;
        }
        for id in &delta.tasks.deleted {
            delete_entity_tx(&tx, "tasks", *id)?;
        }

        for habit in &delta.habits.changed {
            upsert_habit_tx(&tx, habit)?;
        }
        for id in &delta.habits.deleted {
            delete_entity_tx(&tx, "habits", *id)?;
        }

        for log in &delta.habit_logs.changed {
            upsert_habit_log_tx(&tx, log)?;
        }
        for id in &delta.habit_logs.deleted {
            delete_entity_tx(&tx, "habit_logs", *id)?;
        }

        for note in &delta.notes.changed {
            upsert_note_tx(&tx, note)?;
        }
        for id in &delta.notes.deleted {
            delete_entity_tx(&tx, "notes", *id)?;
        }

        for item in &delta.transactions.changed {
            upsert_transaction_tx(&tx, item)?;
        }
        for id in &delta.transactions.deleted {
            delete_entity_tx(&tx, "transactions", *id)?;
        }

        for sub in &delta.subscriptions.changed {
            upsert_subscription_tx(&tx, sub)?;
        }
        for id in &delta.subscriptions.deleted {
            delete_entity_tx(&tx, "subscriptions", *id)?;
        }

        for doc in &delta.documents.changed {
            upsert_document_tx(&tx, doc)?;
        }
        for id in &delta.documents.deleted {
            delete_entity_tx(&tx, "documents", *id)?;
        }

        let now = Utc::now().to_rfc3339();
        tx.execute(
            "INSERT INTO sync_meta (key, value) VALUES ('last_cursor', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![delta.server_cursor.to_rfc3339()],
        )
        .map_err(storage_err)?;
        tx.execute(
            "INSERT INTO sync_meta (key, value) VALUES ('last_synced_at', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![now],
        )
        .map_err(storage_err)?;

        tx.commit().map_err(storage_err)?;
        Ok(())
    }

    /// Clears all cached entities, FTS5 entries, and sync cursors (e.g. on logout).
    pub fn clear_all(&self) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        tx.execute_batch(
            "DELETE FROM tasks;
             DELETE FROM habits;
             DELETE FROM habit_logs;
             DELETE FROM notes;
             DELETE FROM transactions;
             DELETE FROM subscriptions;
             DELETE FROM documents;
             DELETE FROM search_index;
             DELETE FROM sync_meta;",
        )
        .map_err(storage_err)?;
        tx.commit().map_err(storage_err)?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Single-entity upserts & deletes (called after confirmed VPS mutations)
    // -----------------------------------------------------------------------

    /// Upserts a canonical server `Task` into cache and FTS5 index.
    pub fn upsert_task(&self, task: &Task) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_task_tx(&tx, task)?;
        tx.commit().map_err(storage_err)
    }

    /// Removes a deleted `Task` from cache and FTS5 index.
    pub fn delete_task(&self, id: EntityId) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        delete_entity_tx(&tx, "tasks", id)?;
        tx.commit().map_err(storage_err)
    }

    /// Upserts a canonical server `Habit` into cache.
    pub fn upsert_habit(&self, habit: &Habit) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_habit_tx(&tx, habit)?;
        tx.commit().map_err(storage_err)
    }

    /// Removes a deleted `Habit` and its logs from cache.
    pub fn delete_habit(&self, id: EntityId) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        delete_entity_tx(&tx, "habits", id)?;
        tx.execute(
            "DELETE FROM habit_logs WHERE habit_id = ?1",
            params![id.to_string()],
        )
        .map_err(storage_err)?;
        tx.commit().map_err(storage_err)
    }

    /// Upserts a canonical server `HabitLog` into cache.
    pub fn upsert_habit_log(&self, log: &HabitLog) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_habit_log_tx(&tx, log)?;
        tx.commit().map_err(storage_err)
    }

    /// Upserts a canonical server `Note` into cache and FTS5 index.
    pub fn upsert_note(&self, note: &Note) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_note_tx(&tx, note)?;
        tx.commit().map_err(storage_err)
    }

    /// Removes a deleted `Note` from cache and FTS5 index.
    pub fn delete_note(&self, id: EntityId) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        delete_entity_tx(&tx, "notes", id)?;
        tx.commit().map_err(storage_err)
    }

    /// Upserts a canonical server `Transaction` into cache and FTS5 index.
    pub fn upsert_transaction(&self, item: &Transaction) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_transaction_tx(&tx, item)?;
        tx.commit().map_err(storage_err)
    }

    /// Removes a deleted `Transaction` from cache and FTS5 index.
    pub fn delete_transaction(&self, id: EntityId) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        delete_entity_tx(&tx, "transactions", id)?;
        tx.commit().map_err(storage_err)
    }

    /// Upserts a canonical server `Subscription` into cache and FTS5 index.
    pub fn upsert_subscription(&self, sub: &Subscription) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_subscription_tx(&tx, sub)?;
        tx.commit().map_err(storage_err)
    }

    /// Removes a deleted `Subscription` from cache and FTS5 index.
    pub fn delete_subscription(&self, id: EntityId) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        delete_entity_tx(&tx, "subscriptions", id)?;
        tx.commit().map_err(storage_err)
    }

    /// Upserts a canonical server `DocumentRecord` into cache and FTS5 index.
    pub fn upsert_document(&self, doc: &DocumentRecord) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        upsert_document_tx(&tx, doc)?;
        tx.commit().map_err(storage_err)
    }

    /// Removes a deleted `DocumentRecord` from cache and FTS5 index.
    pub fn delete_document(&self, id: EntityId) -> Result<(), LocalError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction().map_err(storage_err)?;
        delete_entity_tx(&tx, "documents", id)?;
        tx.commit().map_err(storage_err)
    }

    // -----------------------------------------------------------------------
    // Read operations (always served offline-capable from local SQLite cache)
    // -----------------------------------------------------------------------

    /// Lists all active cached tasks ordered by status, due date, and update time.
    pub fn list_tasks(&self) -> Result<Vec<Task>, LocalError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, description, status, priority, due_date, created_at, updated_at, deleted_at
                 FROM tasks
                 WHERE deleted_at IS NULL
                 ORDER BY CASE status WHEN 'in_progress' THEN 0 WHEN 'todo' THEN 1 ELSE 2 END,
                          CASE WHEN due_date IS NULL THEN 1 ELSE 0 END,
                          due_date ASC,
                          updated_at DESC",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(storage_err)?;

        let mut tasks = Vec::new();
        for row in rows {
            let (
                id,
                title,
                description,
                status,
                priority,
                due_date,
                created_at,
                updated_at,
                deleted_at,
            ) = row.map_err(storage_err)?;
            tasks.push(Task {
                id: parse_id(&id)?,
                title,
                description,
                status: TaskStatus::from_str(&status)?,
                priority: TaskPriority::from_str(&priority)?,
                due_date: parse_opt_date(due_date.as_deref())?,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(tasks)
    }

    /// Lists all active cached habits ordered by active flag and name.
    pub fn list_habits(&self) -> Result<Vec<Habit>, LocalError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, target_per_week, active, created_at, updated_at, deleted_at
                 FROM habits
                 WHERE deleted_at IS NULL
                 ORDER BY active DESC, name ASC",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            })
            .map_err(storage_err)?;

        let mut habits = Vec::new();
        for row in rows {
            let (id, name, target_per_week, active, created_at, updated_at, deleted_at) =
                row.map_err(storage_err)?;
            let target = u8::try_from(target_per_week).map_err(|_| {
                LocalError::Storage(format!("invalid habit target_per_week: {target_per_week}"))
            })?;
            habits.push(Habit {
                id: parse_id(&id)?,
                name,
                target_per_week: target,
                active: active != 0,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(habits)
    }

    /// Lists active cached habit completion logs, optionally filtered by habit ID.
    pub fn list_habit_logs(&self, habit_id: Option<EntityId>) -> Result<Vec<HabitLog>, LocalError> {
        let conn = self.lock_conn()?;
        let (sql, filter) = match habit_id {
            Some(id) => (
                "SELECT id, habit_id, logged_date, created_at, updated_at, deleted_at
                 FROM habit_logs
                 WHERE deleted_at IS NULL AND habit_id = ?1
                 ORDER BY logged_date DESC",
                Some(id.to_string()),
            ),
            None => (
                "SELECT id, habit_id, logged_date, created_at, updated_at, deleted_at
                 FROM habit_logs
                 WHERE deleted_at IS NULL
                 ORDER BY logged_date DESC",
                None,
            ),
        };

        let mut stmt = conn.prepare(sql).map_err(storage_err)?;
        let map_row = |row: &rusqlite::Row<'_>| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
            ))
        };

        let raw_rows: Vec<_> = match filter {
            Some(ref id_str) => stmt
                .query_map(params![id_str], map_row)
                .map_err(storage_err)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(storage_err)?,
            None => stmt
                .query_map([], map_row)
                .map_err(storage_err)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(storage_err)?,
        };

        let mut logs = Vec::with_capacity(raw_rows.len());
        for (id, hid, logged_date, created_at, updated_at, deleted_at) in raw_rows {
            logs.push(HabitLog {
                id: parse_id(&id)?,
                habit_id: parse_id(&hid)?,
                logged_date: parse_date(&logged_date)?,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(logs)
    }

    /// Lists all active cached notes ordered by pinned status and most recently updated.
    pub fn list_notes(&self) -> Result<Vec<Note>, LocalError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, content_markdown, tags_json, folder, pinned, created_at, updated_at, deleted_at
                 FROM notes
                 WHERE deleted_at IS NULL
                 ORDER BY pinned DESC, updated_at DESC",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(storage_err)?;

        let mut notes = Vec::new();
        for row in rows {
            let (
                id,
                title,
                content_markdown,
                tags_json,
                folder,
                pinned,
                created_at,
                updated_at,
                deleted_at,
            ) = row.map_err(storage_err)?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).map_err(|err| {
                LocalError::Storage(format!("failed to parse cached note tags: {err}"))
            })?;
            notes.push(Note {
                id: parse_id(&id)?,
                title,
                content_markdown,
                tags,
                folder,
                pinned: pinned != 0,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(notes)
    }

    /// Lists all active cached financial transactions ordered by date descending.
    pub fn list_transactions(&self) -> Result<Vec<Transaction>, LocalError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, kind, amount_minor, currency, category, description, occurred_on, created_at, updated_at, deleted_at
                 FROM transactions
                 WHERE deleted_at IS NULL
                 ORDER BY occurred_on DESC, updated_at DESC",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, Option<String>>(9)?,
                ))
            })
            .map_err(storage_err)?;

        let mut items = Vec::new();
        for row in rows {
            let (
                id,
                kind,
                amount_minor,
                currency,
                category,
                description,
                occurred_on,
                created_at,
                updated_at,
                deleted_at,
            ) = row.map_err(storage_err)?;
            items.push(Transaction {
                id: parse_id(&id)?,
                kind: TransactionKind::from_str(&kind)?,
                amount: Money::new(amount_minor, Currency::from_str(&currency)?),
                category,
                description,
                occurred_on: parse_date(&occurred_on)?,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(items)
    }

    /// Lists all active cached subscriptions ordered by active flag and next renewal date.
    pub fn list_subscriptions(&self) -> Result<Vec<Subscription>, LocalError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, amount_minor, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at
                 FROM subscriptions
                 WHERE deleted_at IS NULL
                 ORDER BY active DESC, next_renewal_date ASC",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, Option<String>>(10)?,
                ))
            })
            .map_err(storage_err)?;

        let mut subs = Vec::new();
        for row in rows {
            let (
                id,
                name,
                amount_minor,
                currency,
                billing_cycle,
                next_renewal_date,
                active,
                notes,
                created_at,
                updated_at,
                deleted_at,
            ) = row.map_err(storage_err)?;
            subs.push(Subscription {
                id: parse_id(&id)?,
                name,
                amount: Money::new(amount_minor, Currency::from_str(&currency)?),
                billing_cycle: BillingCycle::from_str(&billing_cycle)?,
                next_renewal_date: parse_date(&next_renewal_date)?,
                active: active != 0,
                notes,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(subs)
    }

    /// Lists all active cached document archive records ordered by soonest expiry first.
    pub fn list_documents(&self) -> Result<Vec<DocumentRecord>, LocalError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at
                 FROM documents
                 WHERE deleted_at IS NULL
                 ORDER BY CASE WHEN expires_on IS NULL THEN 1 ELSE 0 END,
                          expires_on ASC,
                          updated_at DESC",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, Option<String>>(11)?,
                ))
            })
            .map_err(storage_err)?;

        let mut docs = Vec::new();
        for row in rows {
            let (
                id,
                title,
                category,
                file_name,
                mime_type,
                size_bytes,
                sha256,
                expires_on,
                notes,
                created_at,
                updated_at,
                deleted_at,
            ) = row.map_err(storage_err)?;
            docs.push(DocumentRecord {
                id: parse_id(&id)?,
                title,
                category,
                file_name,
                mime_type,
                size_bytes,
                sha256,
                expires_on: parse_opt_date(expires_on.as_deref())?,
                notes,
                created_at: parse_dt(&created_at)?,
                updated_at: parse_dt(&updated_at)?,
                deleted_at: parse_opt_dt(deleted_at.as_deref())?,
            });
        }
        Ok(docs)
    }

    /// Executes a millisecond FTS5 universal search across tasks, notes, transactions,
    /// subscriptions, and documents (100% offline-capable).
    pub fn universal_search(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchHit>, LocalError> {
        let Some(fts_query) = build_fts5_query(query) else {
            return Ok(Vec::new());
        };
        let clamped_limit = i64::try_from(limit.clamp(1, 100)).unwrap_or(25);

        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT entity_id,
                        module,
                        title,
                        snippet(search_index, 3, '', '', '...', 16),
                        updated_at
                 FROM search_index
                 WHERE search_index MATCH ?1
                 ORDER BY bm25(search_index, 0.0, 0.0, 2.0, 1.0, 0.0), updated_at DESC
                 LIMIT ?2",
            )
            .map_err(storage_err)?;

        let rows = stmt
            .query_map(params![fts_query, clamped_limit], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(storage_err)?;

        let mut hits = Vec::new();
        for row in rows {
            let (entity_id, module, title, snippet, updated_at) = row.map_err(storage_err)?;
            hits.push(SearchHit {
                id: parse_id(&entity_id)?,
                module: ModuleId::from_str(&module)?,
                title,
                snippet,
                updated_at: parse_dt(&updated_at)?,
            });
        }
        Ok(hits)
    }

    /// Computes a full cross-module `DashboardSummary` directly from the local SQLite cache.
    pub fn dashboard_summary(&self) -> Result<DashboardSummary, LocalError> {
        let now = Utc::now();
        let today = now.date_naive();
        let current_year = today.year();
        let current_month = today.month();
        let current_iso_week = today.iso_week();

        let tasks = self.list_tasks()?;
        let habits = self.list_habits()?;
        let habit_logs = self.list_habit_logs(None)?;
        let notes = self.list_notes()?;
        let transactions = self.list_transactions()?;
        let subscriptions = self.list_subscriptions()?;
        let documents = self.list_documents()?;

        let open_tasks_count = tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Todo | TaskStatus::InProgress))
            .count();

        let completed_tasks_today = tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Done && t.updated_at.date_naive() == today)
            .count();

        let active_habits_count = habits.iter().filter(|h| h.active).count();
        let habit_logs_this_week = habit_logs
            .iter()
            .filter(|log| log.logged_date.iso_week() == current_iso_week)
            .count();

        let pinned_notes_count = notes.iter().filter(|n| n.pinned).count();
        let total_notes_count = notes.len();

        let monthly_finance = compute_monthly_finance(&transactions, current_year, current_month);
        let active_subscriptions_count = subscriptions.iter().filter(|s| s.active).count();
        let total_documents_count = documents.len();
        let expiring_documents_count = documents
            .iter()
            .filter(|d| {
                d.expires_on
                    .is_some_and(|exp| exp.signed_duration_since(today).num_days() <= 30)
            })
            .count();
        let upcoming_reminders =
            collect_upcoming_reminders(&tasks, &subscriptions, &documents, today);

        Ok(DashboardSummary {
            open_tasks_count,
            completed_tasks_today,
            active_habits_count,
            habit_logs_this_week,
            pinned_notes_count,
            total_notes_count,
            monthly_finance,
            active_subscriptions_count,
            total_documents_count,
            expiring_documents_count,
            upcoming_reminders,
            generated_at: now,
        })
    }
}

fn compute_monthly_finance(
    transactions: &[Transaction],
    current_year: i32,
    current_month: u32,
) -> Vec<CurrencyTotals> {
    let mut finance_by_currency: BTreeMap<&'static str, (Currency, i64, i64)> = BTreeMap::new();
    for tx in transactions {
        if tx.occurred_on.year() == current_year && tx.occurred_on.month() == current_month {
            let entry = finance_by_currency
                .entry(tx.amount.currency.code())
                .or_insert((tx.amount.currency, 0, 0));
            match tx.kind {
                TransactionKind::Income => {
                    entry.1 = entry.1.saturating_add(tx.amount.minor_units);
                }
                TransactionKind::Expense => {
                    entry.2 = entry.2.saturating_add(tx.amount.minor_units);
                }
            }
        }
    }
    finance_by_currency
        .into_values()
        .map(|(currency, income, expense)| CurrencyTotals {
            currency,
            income_minor_units: income,
            expense_minor_units: expense,
            net_minor_units: income.saturating_sub(expense),
        })
        .collect()
}

fn collect_upcoming_reminders(
    tasks: &[Task],
    subscriptions: &[Subscription],
    documents: &[DocumentRecord],
    today: NaiveDate,
) -> Vec<ReminderItem> {
    let mut upcoming_reminders = Vec::new();
    for task in tasks {
        if task.status != TaskStatus::Done
            && let Some(due_date) = task.due_date
        {
            let days_remaining = due_date.signed_duration_since(today).num_days();
            if days_remaining <= 14 {
                upcoming_reminders.push(ReminderItem {
                    id: task.id,
                    module: ModuleId::Tasks,
                    kind: ReminderKind::TaskDue,
                    title: task.title.clone(),
                    due_date,
                    days_remaining,
                });
            }
        }
    }
    for sub in subscriptions {
        if sub.active {
            let days_remaining = sub
                .next_renewal_date
                .signed_duration_since(today)
                .num_days();
            if days_remaining <= 30 {
                upcoming_reminders.push(ReminderItem {
                    id: sub.id,
                    module: ModuleId::Finance,
                    kind: ReminderKind::SubscriptionRenewal,
                    title: sub.name.clone(),
                    due_date: sub.next_renewal_date,
                    days_remaining,
                });
            }
        }
    }
    for doc in documents {
        if let Some(expires_on) = doc.expires_on {
            let days_remaining = expires_on.signed_duration_since(today).num_days();
            if days_remaining <= 60 {
                upcoming_reminders.push(ReminderItem {
                    id: doc.id,
                    module: ModuleId::Documents,
                    kind: ReminderKind::DocumentExpiry,
                    title: doc.title.clone(),
                    due_date: expires_on,
                    days_remaining,
                });
            }
        }
    }
    upcoming_reminders.sort_by_key(|item| (item.due_date, item.title.clone()));
    upcoming_reminders
}

// ---------------------------------------------------------------------------
// Internal transactional upsert / FTS5 synchronization helpers
// ---------------------------------------------------------------------------

fn upsert_search_entry_tx(
    tx: &rusqlite::Transaction<'_>,
    entity_id: EntityId,
    module: ModuleId,
    title: &str,
    body: &str,
    updated_at: DateTime<Utc>,
) -> Result<(), LocalError> {
    let id_str = entity_id.to_string();
    tx.execute(
        "DELETE FROM search_index WHERE entity_id = ?1",
        params![id_str],
    )
    .map_err(storage_err)?;
    tx.execute(
        "INSERT INTO search_index (entity_id, module, title, body, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id_str,
            module.as_str(),
            title,
            body,
            updated_at.to_rfc3339(),
        ],
    )
    .map_err(storage_err)?;
    Ok(())
}

fn delete_entity_tx(
    tx: &rusqlite::Transaction<'_>,
    table: &str,
    id: EntityId,
) -> Result<(), LocalError> {
    let id_str = id.to_string();
    let sql = match table {
        "tasks" => "DELETE FROM tasks WHERE id = ?1",
        "habits" => "DELETE FROM habits WHERE id = ?1",
        "habit_logs" => "DELETE FROM habit_logs WHERE id = ?1",
        "notes" => "DELETE FROM notes WHERE id = ?1",
        "transactions" => "DELETE FROM transactions WHERE id = ?1",
        "subscriptions" => "DELETE FROM subscriptions WHERE id = ?1",
        "documents" => "DELETE FROM documents WHERE id = ?1",
        other => {
            return Err(LocalError::Storage(format!(
                "unknown cache table '{other}'"
            )));
        }
    };
    tx.execute(sql, params![id_str]).map_err(storage_err)?;
    tx.execute(
        "DELETE FROM search_index WHERE entity_id = ?1",
        params![id_str],
    )
    .map_err(storage_err)?;
    Ok(())
}

fn upsert_task_tx(tx: &rusqlite::Transaction<'_>, task: &Task) -> Result<(), LocalError> {
    if task.deleted_at.is_some() {
        return delete_entity_tx(tx, "tasks", task.id);
    }
    tx.execute(
        "INSERT INTO tasks (id, title, description, status, priority, due_date, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            description = excluded.description,
            status = excluded.status,
            priority = excluded.priority,
            due_date = excluded.due_date,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            task.id.to_string(),
            task.title,
            task.description,
            task.status.as_str(),
            task.priority.as_str(),
            task.due_date.map(|d| d.to_string()),
            task.created_at.to_rfc3339(),
            task.updated_at.to_rfc3339(),
            task.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;

    let body = format!(
        "{} {} {}",
        task.description.as_deref().unwrap_or_default(),
        task.status.as_str(),
        task.priority.as_str(),
    );
    upsert_search_entry_tx(
        tx,
        task.id,
        ModuleId::Tasks,
        &task.title,
        body.trim(),
        task.updated_at,
    )
}

fn upsert_habit_tx(tx: &rusqlite::Transaction<'_>, habit: &Habit) -> Result<(), LocalError> {
    if habit.deleted_at.is_some() {
        return delete_entity_tx(tx, "habits", habit.id);
    }
    tx.execute(
        "INSERT INTO habits (id, name, target_per_week, active, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            target_per_week = excluded.target_per_week,
            active = excluded.active,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            habit.id.to_string(),
            habit.name,
            i64::from(habit.target_per_week),
            i64::from(habit.active),
            habit.created_at.to_rfc3339(),
            habit.updated_at.to_rfc3339(),
            habit.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;
    Ok(())
}

fn upsert_habit_log_tx(tx: &rusqlite::Transaction<'_>, log: &HabitLog) -> Result<(), LocalError> {
    if log.deleted_at.is_some() {
        return delete_entity_tx(tx, "habit_logs", log.id);
    }
    tx.execute(
        "INSERT INTO habit_logs (id, habit_id, logged_date, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET
            habit_id = excluded.habit_id,
            logged_date = excluded.logged_date,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            log.id.to_string(),
            log.habit_id.to_string(),
            log.logged_date.to_string(),
            log.created_at.to_rfc3339(),
            log.updated_at.to_rfc3339(),
            log.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;
    Ok(())
}

fn upsert_note_tx(tx: &rusqlite::Transaction<'_>, note: &Note) -> Result<(), LocalError> {
    if note.deleted_at.is_some() {
        return delete_entity_tx(tx, "notes", note.id);
    }
    let tags_json = serde_json::to_string(&note.tags)
        .map_err(|err| LocalError::Storage(format!("failed to serialize note tags: {err}")))?;
    tx.execute(
        "INSERT INTO notes (id, title, content_markdown, tags_json, folder, pinned, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            content_markdown = excluded.content_markdown,
            tags_json = excluded.tags_json,
            folder = excluded.folder,
            pinned = excluded.pinned,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            note.id.to_string(),
            note.title,
            note.content_markdown,
            tags_json,
            note.folder,
            i64::from(note.pinned),
            note.created_at.to_rfc3339(),
            note.updated_at.to_rfc3339(),
            note.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;

    let body = format!(
        "{} {} {}",
        note.folder.as_deref().unwrap_or_default(),
        note.tags.join(" "),
        note.content_markdown,
    );
    upsert_search_entry_tx(
        tx,
        note.id,
        ModuleId::Notes,
        &note.title,
        body.trim(),
        note.updated_at,
    )
}

fn upsert_transaction_tx(
    tx: &rusqlite::Transaction<'_>,
    item: &Transaction,
) -> Result<(), LocalError> {
    if item.deleted_at.is_some() {
        return delete_entity_tx(tx, "transactions", item.id);
    }
    tx.execute(
        "INSERT INTO transactions (id, kind, amount_minor, currency, category, description, occurred_on, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(id) DO UPDATE SET
            kind = excluded.kind,
            amount_minor = excluded.amount_minor,
            currency = excluded.currency,
            category = excluded.category,
            description = excluded.description,
            occurred_on = excluded.occurred_on,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            item.id.to_string(),
            item.kind.as_str(),
            item.amount.minor_units,
            item.amount.currency.code(),
            item.category,
            item.description,
            item.occurred_on.to_string(),
            item.created_at.to_rfc3339(),
            item.updated_at.to_rfc3339(),
            item.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;

    let title = if item.description.trim().is_empty() {
        item.category.clone()
    } else {
        format!("{} — {}", item.category, item.description)
    };
    let body = format!(
        "{} {} {} {}",
        item.category,
        item.description,
        item.kind.as_str(),
        item.amount.currency.code(),
    );
    upsert_search_entry_tx(
        tx,
        item.id,
        ModuleId::Finance,
        &title,
        body.trim(),
        item.updated_at,
    )
}

fn upsert_subscription_tx(
    tx: &rusqlite::Transaction<'_>,
    sub: &Subscription,
) -> Result<(), LocalError> {
    if sub.deleted_at.is_some() {
        return delete_entity_tx(tx, "subscriptions", sub.id);
    }
    tx.execute(
        "INSERT INTO subscriptions (id, name, amount_minor, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            amount_minor = excluded.amount_minor,
            currency = excluded.currency,
            billing_cycle = excluded.billing_cycle,
            next_renewal_date = excluded.next_renewal_date,
            active = excluded.active,
            notes = excluded.notes,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            sub.id.to_string(),
            sub.name,
            sub.amount.minor_units,
            sub.amount.currency.code(),
            sub.billing_cycle.as_str(),
            sub.next_renewal_date.to_string(),
            i64::from(sub.active),
            sub.notes,
            sub.created_at.to_rfc3339(),
            sub.updated_at.to_rfc3339(),
            sub.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;

    let body = format!(
        "{} {} {} {}",
        sub.notes.as_deref().unwrap_or_default(),
        sub.billing_cycle.as_str(),
        sub.amount.currency.code(),
        sub.next_renewal_date,
    );
    upsert_search_entry_tx(
        tx,
        sub.id,
        ModuleId::Finance,
        &sub.name,
        body.trim(),
        sub.updated_at,
    )
}

fn upsert_document_tx(
    tx: &rusqlite::Transaction<'_>,
    doc: &DocumentRecord,
) -> Result<(), LocalError> {
    if doc.deleted_at.is_some() {
        return delete_entity_tx(tx, "documents", doc.id);
    }
    tx.execute(
        "INSERT INTO documents (id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            category = excluded.category,
            file_name = excluded.file_name,
            mime_type = excluded.mime_type,
            size_bytes = excluded.size_bytes,
            sha256 = excluded.sha256,
            expires_on = excluded.expires_on,
            notes = excluded.notes,
            updated_at = excluded.updated_at,
            deleted_at = excluded.deleted_at",
        params![
            doc.id.to_string(),
            doc.title,
            doc.category,
            doc.file_name,
            doc.mime_type,
            doc.size_bytes,
            doc.sha256,
            doc.expires_on.map(|d| d.to_string()),
            doc.notes,
            doc.created_at.to_rfc3339(),
            doc.updated_at.to_rfc3339(),
            doc.deleted_at.map(|d| d.to_rfc3339()),
        ],
    )
    .map_err(storage_err)?;

    let body = format!(
        "{} {} {}",
        doc.category,
        doc.file_name,
        doc.notes.as_deref().unwrap_or_default(),
    );
    upsert_search_entry_tx(
        tx,
        doc.id,
        ModuleId::Documents,
        &doc.title,
        body.trim(),
        doc.updated_at,
    )
}

/// Converts arbitrary user input into a safe FTS5 prefix-matching query so punctuation
/// or operator words can never trigger an SQLite FTS5 syntax error.
fn build_fts5_query(raw: &str) -> Option<String> {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .filter_map(|word| {
            let cleaned: String = word
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if cleaned.is_empty() {
                None
            } else {
                Some(format!("\"{cleaned}\"*"))
            }
        })
        .collect();

    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" AND "))
    }
}

/// Backwards-compatible migration ensuring existing SQLite cache files receive `notes.folder`.
fn ensure_notes_folder_column(conn: &Connection) -> Result<(), LocalError> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(notes);")
        .map_err(storage_err)?;
    let has_folder = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(storage_err)?
        .filter_map(Result::ok)
        .any(|col| col == "folder");

    if !has_folder {
        conn.execute("ALTER TABLE notes ADD COLUMN folder TEXT;", [])
            .map_err(storage_err)?;
    }

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_notes_folder ON notes(folder) WHERE deleted_at IS NULL;",
        [],
    )
    .map_err(storage_err)?;
    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
fn storage_err(err: rusqlite::Error) -> LocalError {
    LocalError::Storage(err.to_string())
}

fn parse_id(raw: &str) -> Result<EntityId, LocalError> {
    EntityId::from_str(raw).map_err(|err| LocalError::Storage(err.to_string()))
}

fn parse_dt(raw: &str) -> Result<DateTime<Utc>, LocalError> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|err| LocalError::Storage(format!("invalid cached timestamp '{raw}': {err}")))
}

fn parse_opt_dt(raw: Option<&str>) -> Result<Option<DateTime<Utc>>, LocalError> {
    raw.map(parse_dt).transpose()
}

fn parse_date(raw: &str) -> Result<NaiveDate, LocalError> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|err| LocalError::Storage(format!("invalid cached date '{raw}': {err}")))
}

fn parse_opt_date(raw: Option<&str>) -> Result<Option<NaiveDate>, LocalError> {
    raw.map(parse_date).transpose()
}
