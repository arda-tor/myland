use crate::domain::entities::{IdempotencyRecord, RefreshTokenRecord, User};
use crate::domain::error::DomainError;
use crate::domain::ports::{
    DocumentRepository, FinanceRepository, HabitRepository, IdempotencyRepository, NoteRepository,
    RefreshTokenRepository, TaskRepository, UserRepository,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use myland_core::{
    BillingCycle, Currency, DocumentRecord, EntityId, Habit, HabitLog, Money, Note, Subscription,
    Task, TaskPriority, TaskStatus, Transaction, TransactionKind,
};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use std::str::FromStr;
use uuid::Uuid;

/// Runs embedded `SQLx` PostgreSQL migrations against the given pool.
pub async fn run_migrations(pool: &PgPool) -> Result<(), DomainError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|e| DomainError::Repository(format!("database migration failed: {e}")))
}

/// PostgreSQL adapter implementing all persistence repository ports via `sqlx::PgPool`.
#[derive(Debug, Clone)]
pub struct PgStore {
    pool: PgPool,
}

impl PgStore {
    /// Creates a new `PgStore` wrapping an initialized `PgPool`.
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[allow(clippy::needless_pass_by_value)]
fn map_sqlx(err: sqlx::Error) -> DomainError {
    DomainError::Repository(err.to_string())
}

fn map_user(row: &PgRow) -> Result<User, DomainError> {
    Ok(User {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        email: row.try_get("email").map_err(map_sqlx)?,
        display_name: row.try_get("display_name").map_err(map_sqlx)?,
        password_hash: row.try_get("password_hash").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
    })
}

fn map_refresh_token(row: &PgRow) -> Result<RefreshTokenRecord, DomainError> {
    Ok(RefreshTokenRecord {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        user_id: EntityId::from_uuid(row.try_get::<Uuid, _>("user_id").map_err(map_sqlx)?),
        token_hash: row.try_get("token_hash").map_err(map_sqlx)?,
        expires_at: row.try_get("expires_at").map_err(map_sqlx)?,
        revoked_at: row.try_get("revoked_at").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
    })
}

fn map_task(row: &PgRow) -> Result<Task, DomainError> {
    let status_raw: String = row.try_get("status").map_err(map_sqlx)?;
    let priority_raw: String = row.try_get("priority").map_err(map_sqlx)?;
    Ok(Task {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        title: row.try_get("title").map_err(map_sqlx)?,
        description: row.try_get("description").map_err(map_sqlx)?,
        status: TaskStatus::from_str(&status_raw)?,
        priority: TaskPriority::from_str(&priority_raw)?,
        due_date: row
            .try_get::<Option<NaiveDate>, _>("due_date")
            .map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

fn map_habit(row: &PgRow) -> Result<Habit, DomainError> {
    let target_i16: i16 = row.try_get("target_per_week").map_err(map_sqlx)?;
    let target_per_week = u8::try_from(target_i16)
        .map_err(|_| DomainError::Repository("invalid target_per_week value".to_owned()))?;
    Ok(Habit {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        name: row.try_get("name").map_err(map_sqlx)?,
        target_per_week,
        active: row.try_get("active").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

fn map_habit_log(row: &PgRow) -> Result<HabitLog, DomainError> {
    Ok(HabitLog {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        habit_id: EntityId::from_uuid(row.try_get::<Uuid, _>("habit_id").map_err(map_sqlx)?),
        logged_date: row.try_get("logged_date").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

fn map_note(row: &PgRow) -> Result<Note, DomainError> {
    Ok(Note {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        title: row.try_get("title").map_err(map_sqlx)?,
        content_markdown: row.try_get("content_markdown").map_err(map_sqlx)?,
        tags: row.try_get("tags").map_err(map_sqlx)?,
        folder: row.try_get("folder").map_err(map_sqlx)?,
        pinned: row.try_get("pinned").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

fn map_transaction(row: &PgRow) -> Result<Transaction, DomainError> {
    let kind_raw: String = row.try_get("kind").map_err(map_sqlx)?;
    let currency_raw: String = row.try_get("currency").map_err(map_sqlx)?;
    let minor_units: i64 = row.try_get("amount_minor_units").map_err(map_sqlx)?;
    Ok(Transaction {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        kind: TransactionKind::from_str(&kind_raw)?,
        amount: Money::new(minor_units, Currency::from_str(&currency_raw)?),
        category: row.try_get("category").map_err(map_sqlx)?,
        description: row.try_get("description").map_err(map_sqlx)?,
        occurred_on: row.try_get("occurred_on").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

fn map_subscription(row: &PgRow) -> Result<Subscription, DomainError> {
    let currency_raw: String = row.try_get("currency").map_err(map_sqlx)?;
    let cycle_raw: String = row.try_get("billing_cycle").map_err(map_sqlx)?;
    let minor_units: i64 = row.try_get("amount_minor_units").map_err(map_sqlx)?;
    Ok(Subscription {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        name: row.try_get("name").map_err(map_sqlx)?,
        amount: Money::new(minor_units, Currency::from_str(&currency_raw)?),
        billing_cycle: BillingCycle::from_str(&cycle_raw)?,
        next_renewal_date: row.try_get("next_renewal_date").map_err(map_sqlx)?,
        active: row.try_get("active").map_err(map_sqlx)?,
        notes: row.try_get("notes").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

fn map_document(row: &PgRow) -> Result<DocumentRecord, DomainError> {
    Ok(DocumentRecord {
        id: EntityId::from_uuid(row.try_get::<Uuid, _>("id").map_err(map_sqlx)?),
        title: row.try_get("title").map_err(map_sqlx)?,
        category: row.try_get("category").map_err(map_sqlx)?,
        file_name: row.try_get("file_name").map_err(map_sqlx)?,
        mime_type: row.try_get("mime_type").map_err(map_sqlx)?,
        size_bytes: row.try_get("size_bytes").map_err(map_sqlx)?,
        sha256: row.try_get("sha256").map_err(map_sqlx)?,
        expires_on: row.try_get("expires_on").map_err(map_sqlx)?,
        notes: row.try_get("notes").map_err(map_sqlx)?,
        created_at: row.try_get("created_at").map_err(map_sqlx)?,
        updated_at: row.try_get("updated_at").map_err(map_sqlx)?,
        deleted_at: row.try_get("deleted_at").map_err(map_sqlx)?,
    })
}

#[async_trait]
impl UserRepository for PgStore {
    async fn count_users(&self) -> Result<i64, DomainError> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx)?;
        Ok(count)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let row = sqlx::query(
            "SELECT id, email, display_name, password_hash, created_at, updated_at
             FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_user).transpose()
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<User>, DomainError> {
        let row = sqlx::query(
            "SELECT id, email, display_name, password_hash, created_at, updated_at
             FROM users WHERE id = $1",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_user).transpose()
    }

    async fn create_single_user(&self, user: &User) -> Result<(), DomainError> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        sqlx::query("LOCK TABLE users IN EXCLUSIVE MODE")
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;

        let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        if existing > 0 {
            return Err(DomainError::SetupAlreadyCompleted);
        }

        sqlx::query(
            "INSERT INTO users (id, email, display_name, password_hash, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(user.id.as_uuid())
        .bind(&user.email)
        .bind(&user.display_name)
        .bind(&user.password_hash)
        .bind(user.created_at)
        .bind(user.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }
}

#[async_trait]
impl RefreshTokenRepository for PgStore {
    async fn store(&self, record: &RefreshTokenRecord) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO refresh_tokens (id, user_id, token_hash, expires_at, revoked_at, created_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(record.id.as_uuid())
        .bind(record.user_id.as_uuid())
        .bind(&record.token_hash)
        .bind(record.expires_at)
        .bind(record.revoked_at)
        .bind(record.created_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<RefreshTokenRecord>, DomainError> {
        let row = sqlx::query(
            "SELECT id, user_id, token_hash, expires_at, revoked_at, created_at
             FROM refresh_tokens WHERE token_hash = $1",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_refresh_token).transpose()
    }

    async fn revoke(&self, id: EntityId, revoked_at: DateTime<Utc>) -> Result<(), DomainError> {
        sqlx::query("UPDATE refresh_tokens SET revoked_at = $2 WHERE id = $1")
            .bind(id.as_uuid())
            .bind(revoked_at)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;
        Ok(())
    }

    async fn revoke_all_for_user(
        &self,
        user_id: EntityId,
        revoked_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id.as_uuid())
        .bind(revoked_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }
}

#[async_trait]
impl IdempotencyRepository for PgStore {
    async fn find(
        &self,
        user_id: EntityId,
        key: &str,
        method: &str,
        path: &str,
    ) -> Result<Option<IdempotencyRecord>, DomainError> {
        let row = sqlx::query(
            "SELECT user_id, idempotency_key, method, path, status_code, response_body, created_at
             FROM idempotency_keys
             WHERE user_id = $1 AND idempotency_key = $2 AND method = $3 AND path = $4",
        )
        .bind(user_id.as_uuid())
        .bind(key)
        .bind(method)
        .bind(path)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        row.map(|r| {
            let status_i16: i16 = r.try_get("status_code").map_err(map_sqlx)?;
            let status_code = u16::try_from(status_i16)
                .map_err(|_| DomainError::Repository("invalid status_code".to_owned()))?;
            Ok(IdempotencyRecord {
                key: r.try_get("idempotency_key").map_err(map_sqlx)?,
                user_id: EntityId::from_uuid(r.try_get::<Uuid, _>("user_id").map_err(map_sqlx)?),
                method: r.try_get("method").map_err(map_sqlx)?,
                path: r.try_get("path").map_err(map_sqlx)?,
                status_code,
                response_body: r.try_get("response_body").map_err(map_sqlx)?,
                created_at: r.try_get("created_at").map_err(map_sqlx)?,
            })
        })
        .transpose()
    }

    async fn save(&self, record: &IdempotencyRecord) -> Result<(), DomainError> {
        let status_i16 = i16::try_from(record.status_code)
            .map_err(|_| DomainError::Repository("status_code out of range".to_owned()))?;
        sqlx::query(
            "INSERT INTO idempotency_keys
             (user_id, idempotency_key, method, path, status_code, response_body, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (user_id, idempotency_key, method, path) DO NOTHING",
        )
        .bind(record.user_id.as_uuid())
        .bind(&record.key)
        .bind(&record.method)
        .bind(&record.path)
        .bind(status_i16)
        .bind(&record.response_body)
        .bind(record.created_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }
}

#[async_trait]
impl TaskRepository for PgStore {
    async fn list_active(&self) -> Result<Vec<Task>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, title, description, status, priority, due_date, created_at, updated_at, deleted_at
             FROM tasks WHERE deleted_at IS NULL ORDER BY updated_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_task).collect()
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<Task>, DomainError> {
        let row = sqlx::query(
            "SELECT id, title, description, status, priority, due_date, created_at, updated_at, deleted_at
             FROM tasks WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_task).transpose()
    }

    async fn create(&self, task: &Task) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO tasks (id, title, description, status, priority, due_date, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(task.id.as_uuid())
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status.as_str())
        .bind(task.priority.as_str())
        .bind(task.due_date)
        .bind(task.created_at)
        .bind(task.updated_at)
        .bind(task.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn update(&self, task: &Task) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE tasks
             SET title = $2, description = $3, status = $4, priority = $5, due_date = $6, updated_at = $7
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(task.id.as_uuid())
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status.as_str())
        .bind(task.priority.as_str())
        .bind(task.due_date)
        .bind(task.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE tasks SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Task>, DomainError> {
        let rows = match since {
            Some(ts) => {
                sqlx::query(
                    "SELECT id, title, description, status, priority, due_date, created_at, updated_at, deleted_at
                     FROM tasks WHERE updated_at > $1 ORDER BY updated_at ASC",
                )
                .bind(ts)
                .fetch_all(&self.pool)
                .await
                .map_err(map_sqlx)?
            }
            None => {
                sqlx::query(
                    "SELECT id, title, description, status, priority, due_date, created_at, updated_at, deleted_at
                     FROM tasks ORDER BY updated_at ASC",
                )
                .fetch_all(&self.pool)
                .await
                .map_err(map_sqlx)?
            }
        };
        rows.iter().map(map_task).collect()
    }
}

#[async_trait]
impl HabitRepository for PgStore {
    async fn list_active_habits(&self) -> Result<Vec<Habit>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, name, target_per_week, active, created_at, updated_at, deleted_at
             FROM habits WHERE deleted_at IS NULL ORDER BY created_at ASC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_habit).collect()
    }

    async fn find_habit_by_id(&self, id: EntityId) -> Result<Option<Habit>, DomainError> {
        let row = sqlx::query(
            "SELECT id, name, target_per_week, active, created_at, updated_at, deleted_at
             FROM habits WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_habit).transpose()
    }

    async fn create_habit(&self, habit: &Habit) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO habits (id, name, target_per_week, active, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(habit.id.as_uuid())
        .bind(&habit.name)
        .bind(i16::from(habit.target_per_week))
        .bind(habit.active)
        .bind(habit.created_at)
        .bind(habit.updated_at)
        .bind(habit.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn update_habit(&self, habit: &Habit) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE habits
             SET name = $2, target_per_week = $3, active = $4, updated_at = $5
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(habit.id.as_uuid())
        .bind(&habit.name)
        .bind(i16::from(habit.target_per_week))
        .bind(habit.active)
        .bind(habit.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete_habit(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE habits SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_habit_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Habit>, DomainError> {
        let rows = match since {
            Some(ts) => sqlx::query(
                "SELECT id, name, target_per_week, active, created_at, updated_at, deleted_at
                 FROM habits WHERE updated_at > $1 ORDER BY updated_at ASC",
            )
            .bind(ts)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
            None => sqlx::query(
                "SELECT id, name, target_per_week, active, created_at, updated_at, deleted_at
                 FROM habits ORDER BY updated_at ASC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
        };
        rows.iter().map(map_habit).collect()
    }

    async fn list_logs_for_habit(&self, habit_id: EntityId) -> Result<Vec<HabitLog>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, habit_id, logged_date, created_at, updated_at, deleted_at
             FROM habit_logs WHERE habit_id = $1 AND deleted_at IS NULL ORDER BY logged_date DESC",
        )
        .bind(habit_id.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_habit_log).collect()
    }

    async fn list_active_logs(&self) -> Result<Vec<HabitLog>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, habit_id, logged_date, created_at, updated_at, deleted_at
             FROM habit_logs WHERE deleted_at IS NULL ORDER BY logged_date DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_habit_log).collect()
    }

    async fn create_log(&self, log: &HabitLog) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO habit_logs (id, habit_id, logged_date, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(log.id.as_uuid())
        .bind(log.habit_id.as_uuid())
        .bind(log.logged_date)
        .bind(log.created_at)
        .bind(log.updated_at)
        .bind(log.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete_log(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE habit_logs SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_log_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<HabitLog>, DomainError> {
        let rows = match since {
            Some(ts) => sqlx::query(
                "SELECT id, habit_id, logged_date, created_at, updated_at, deleted_at
                 FROM habit_logs WHERE updated_at > $1 ORDER BY updated_at ASC",
            )
            .bind(ts)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
            None => sqlx::query(
                "SELECT id, habit_id, logged_date, created_at, updated_at, deleted_at
                 FROM habit_logs ORDER BY updated_at ASC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
        };
        rows.iter().map(map_habit_log).collect()
    }
}

#[async_trait]
impl NoteRepository for PgStore {
    async fn list_active(&self) -> Result<Vec<Note>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, title, content_markdown, tags, folder, pinned, created_at, updated_at, deleted_at
             FROM notes WHERE deleted_at IS NULL ORDER BY pinned DESC, updated_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_note).collect()
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<Note>, DomainError> {
        let row = sqlx::query(
            "SELECT id, title, content_markdown, tags, folder, pinned, created_at, updated_at, deleted_at
             FROM notes WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_note).transpose()
    }

    async fn create(&self, note: &Note) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO notes (id, title, content_markdown, tags, folder, pinned, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(note.id.as_uuid())
        .bind(&note.title)
        .bind(&note.content_markdown)
        .bind(&note.tags)
        .bind(&note.folder)
        .bind(note.pinned)
        .bind(note.created_at)
        .bind(note.updated_at)
        .bind(note.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn update(&self, note: &Note) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE notes
             SET title = $2, content_markdown = $3, tags = $4, folder = $5, pinned = $6, updated_at = $7
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(note.id.as_uuid())
        .bind(&note.title)
        .bind(&note.content_markdown)
        .bind(&note.tags)
        .bind(&note.folder)
        .bind(note.pinned)
        .bind(note.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE notes SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Note>, DomainError> {
        let rows = match since {
            Some(ts) => sqlx::query(
                "SELECT id, title, content_markdown, tags, folder, pinned, created_at, updated_at, deleted_at
                 FROM notes WHERE updated_at > $1 ORDER BY updated_at ASC",
            )
            .bind(ts)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
            None => sqlx::query(
                "SELECT id, title, content_markdown, tags, folder, pinned, created_at, updated_at, deleted_at
                 FROM notes ORDER BY updated_at ASC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
        };
        rows.iter().map(map_note).collect()
    }
}

#[async_trait]
impl FinanceRepository for PgStore {
    async fn list_active_transactions(&self) -> Result<Vec<Transaction>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, kind, amount_minor_units, currency, category, description, occurred_on, created_at, updated_at, deleted_at
             FROM transactions WHERE deleted_at IS NULL ORDER BY occurred_on DESC, created_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_transaction).collect()
    }

    async fn find_transaction_by_id(
        &self,
        id: EntityId,
    ) -> Result<Option<Transaction>, DomainError> {
        let row = sqlx::query(
            "SELECT id, kind, amount_minor_units, currency, category, description, occurred_on, created_at, updated_at, deleted_at
             FROM transactions WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_transaction).transpose()
    }

    async fn create_transaction(&self, tx: &Transaction) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO transactions
             (id, kind, amount_minor_units, currency, category, description, occurred_on, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(tx.id.as_uuid())
        .bind(tx.kind.as_str())
        .bind(tx.amount.minor_units)
        .bind(tx.amount.currency.code())
        .bind(&tx.category)
        .bind(&tx.description)
        .bind(tx.occurred_on)
        .bind(tx.created_at)
        .bind(tx.updated_at)
        .bind(tx.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn update_transaction(&self, tx: &Transaction) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE transactions
             SET kind = $2, amount_minor_units = $3, currency = $4, category = $5,
                 description = $6, occurred_on = $7, updated_at = $8
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(tx.id.as_uuid())
        .bind(tx.kind.as_str())
        .bind(tx.amount.minor_units)
        .bind(tx.amount.currency.code())
        .bind(&tx.category)
        .bind(&tx.description)
        .bind(tx.occurred_on)
        .bind(tx.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete_transaction(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE transactions SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_transaction_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Transaction>, DomainError> {
        let rows = match since {
            Some(ts) => sqlx::query(
                "SELECT id, kind, amount_minor_units, currency, category, description, occurred_on, created_at, updated_at, deleted_at
                 FROM transactions WHERE updated_at > $1 ORDER BY updated_at ASC",
            )
            .bind(ts)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
            None => sqlx::query(
                "SELECT id, kind, amount_minor_units, currency, category, description, occurred_on, created_at, updated_at, deleted_at
                 FROM transactions ORDER BY updated_at ASC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
        };
        rows.iter().map(map_transaction).collect()
    }

    async fn list_active_subscriptions(&self) -> Result<Vec<Subscription>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, name, amount_minor_units, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at
             FROM subscriptions WHERE deleted_at IS NULL ORDER BY next_renewal_date ASC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_subscription).collect()
    }

    async fn find_subscription_by_id(
        &self,
        id: EntityId,
    ) -> Result<Option<Subscription>, DomainError> {
        let row = sqlx::query(
            "SELECT id, name, amount_minor_units, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at
             FROM subscriptions WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_subscription).transpose()
    }

    async fn create_subscription(&self, sub: &Subscription) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO subscriptions
             (id, name, amount_minor_units, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(sub.id.as_uuid())
        .bind(&sub.name)
        .bind(sub.amount.minor_units)
        .bind(sub.amount.currency.code())
        .bind(sub.billing_cycle.as_str())
        .bind(sub.next_renewal_date)
        .bind(sub.active)
        .bind(&sub.notes)
        .bind(sub.created_at)
        .bind(sub.updated_at)
        .bind(sub.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn update_subscription(&self, sub: &Subscription) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE subscriptions
             SET name = $2, amount_minor_units = $3, currency = $4, billing_cycle = $5,
                 next_renewal_date = $6, active = $7, notes = $8, updated_at = $9
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(sub.id.as_uuid())
        .bind(&sub.name)
        .bind(sub.amount.minor_units)
        .bind(sub.amount.currency.code())
        .bind(sub.billing_cycle.as_str())
        .bind(sub.next_renewal_date)
        .bind(sub.active)
        .bind(&sub.notes)
        .bind(sub.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete_subscription(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE subscriptions SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_subscription_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Subscription>, DomainError> {
        let rows = match since {
            Some(ts) => sqlx::query(
                "SELECT id, name, amount_minor_units, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at
                 FROM subscriptions WHERE updated_at > $1 ORDER BY updated_at ASC",
            )
            .bind(ts)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
            None => sqlx::query(
                "SELECT id, name, amount_minor_units, currency, billing_cycle, next_renewal_date, active, notes, created_at, updated_at, deleted_at
                 FROM subscriptions ORDER BY updated_at ASC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
        };
        rows.iter().map(map_subscription).collect()
    }
}

#[async_trait]
impl DocumentRepository for PgStore {
    async fn list_active(&self) -> Result<Vec<DocumentRecord>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at
             FROM documents WHERE deleted_at IS NULL ORDER BY updated_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        rows.iter().map(map_document).collect()
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<DocumentRecord>, DomainError> {
        let row = sqlx::query(
            "SELECT id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at
             FROM documents WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;
        row.as_ref().map(map_document).transpose()
    }

    async fn create(&self, doc: &DocumentRecord) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO documents
             (id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(doc.id.as_uuid())
        .bind(&doc.title)
        .bind(&doc.category)
        .bind(&doc.file_name)
        .bind(&doc.mime_type)
        .bind(doc.size_bytes)
        .bind(&doc.sha256)
        .bind(doc.expires_on)
        .bind(&doc.notes)
        .bind(doc.created_at)
        .bind(doc.updated_at)
        .bind(doc.deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn update(&self, doc: &DocumentRecord) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE documents
             SET title = $2, category = $3, file_name = $4, mime_type = $5,
                 size_bytes = $6, sha256 = $7, expires_on = $8, notes = $9, updated_at = $10
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(doc.id.as_uuid())
        .bind(&doc.title)
        .bind(&doc.category)
        .bind(&doc.file_name)
        .bind(&doc.mime_type)
        .bind(doc.size_bytes)
        .bind(&doc.sha256)
        .bind(doc.expires_on)
        .bind(&doc.notes)
        .bind(doc.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn soft_delete(
        &self,
        id: EntityId,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query(
            "UPDATE documents SET deleted_at = $2, updated_at = $2 WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.as_uuid())
        .bind(deleted_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_changes_since(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<DocumentRecord>, DomainError> {
        let rows = match since {
            Some(ts) => sqlx::query(
                "SELECT id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at
                 FROM documents WHERE updated_at > $1 ORDER BY updated_at ASC",
            )
            .bind(ts)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
            None => sqlx::query(
                "SELECT id, title, category, file_name, mime_type, size_bytes, sha256, expires_on, notes, created_at, updated_at, deleted_at
                 FROM documents ORDER BY updated_at ASC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?,
        };
        rows.iter().map(map_document).collect()
    }
}
