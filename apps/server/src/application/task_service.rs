use crate::domain::error::DomainError;
use crate::domain::ports::{HabitRepository, TaskRepository};
use chrono::Utc;
use myland_core::{
    CreateHabitLogRequest, CreateHabitRequest, CreateTaskRequest, DomainValidate, EntityId, Habit,
    HabitLog, Task, TaskPriority, TaskStatus, UpdateHabitRequest, UpdateTaskRequest,
};
use std::sync::Arc;

/// Application service managing tasks, habits, and habit completion logs.
#[derive(Debug, Clone)]
pub struct TaskService {
    tasks: Arc<dyn TaskRepository>,
    habits: Arc<dyn HabitRepository>,
}

impl TaskService {
    /// Creates a new `TaskService`.
    pub fn new(tasks: Arc<dyn TaskRepository>, habits: Arc<dyn HabitRepository>) -> Self {
        Self { tasks, habits }
    }

    /// Lists all active tasks.
    pub async fn list_tasks(&self) -> Result<Vec<Task>, DomainError> {
        self.tasks.list_active().await
    }

    /// Fetches a single active task by ID.
    pub async fn get_task(&self, id: EntityId) -> Result<Task, DomainError> {
        self.tasks
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("task {id} not found")))
    }

    /// Validates and creates a new task.
    pub async fn create_task(&self, req: CreateTaskRequest) -> Result<Task, DomainError> {
        req.validate_domain()?;
        let now = Utc::now();
        let task = Task {
            id: EntityId::new(),
            title: req.title.trim().to_owned(),
            description: req
                .description
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
            status: req.status.unwrap_or(TaskStatus::Todo),
            priority: req.priority.unwrap_or(TaskPriority::Medium),
            due_date: req.due_date,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.tasks.create(&task).await?;
        Ok(task)
    }

    /// Validates and applies partial updates to an existing task.
    pub async fn update_task(
        &self,
        id: EntityId,
        req: UpdateTaskRequest,
    ) -> Result<Task, DomainError> {
        req.validate_domain()?;
        let mut task = self.get_task(id).await?;

        if let Some(title) = req.title {
            title.trim().clone_into(&mut task.title);
        }
        if req.clear_description {
            task.description = None;
        } else if let Some(desc) = req.description {
            let trimmed = desc.trim().to_owned();
            task.description = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
        }
        if let Some(status) = req.status {
            task.status = status;
        }
        if let Some(priority) = req.priority {
            task.priority = priority;
        }
        if req.clear_due_date {
            task.due_date = None;
        } else if let Some(due_date) = req.due_date {
            task.due_date = Some(due_date);
        }

        task.updated_at = Utc::now();
        self.tasks.update(&task).await?;
        Ok(task)
    }

    /// Soft-deletes a task.
    pub async fn delete_task(&self, id: EntityId) -> Result<(), DomainError> {
        let _ = self.get_task(id).await?;
        self.tasks.soft_delete(id, Utc::now()).await
    }

    /// Lists all active habits.
    pub async fn list_habits(&self) -> Result<Vec<Habit>, DomainError> {
        self.habits.list_active_habits().await
    }

    /// Fetches a single active habit by ID.
    pub async fn get_habit(&self, id: EntityId) -> Result<Habit, DomainError> {
        self.habits
            .find_habit_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("habit {id} not found")))
    }

    /// Validates and creates a new habit.
    pub async fn create_habit(&self, req: CreateHabitRequest) -> Result<Habit, DomainError> {
        req.validate_domain()?;
        let now = Utc::now();
        let habit = Habit {
            id: EntityId::new(),
            name: req.name.trim().to_owned(),
            target_per_week: req.target_per_week,
            active: req.active.unwrap_or(true),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.habits.create_habit(&habit).await?;
        Ok(habit)
    }

    /// Validates and updates an existing habit.
    pub async fn update_habit(
        &self,
        id: EntityId,
        req: UpdateHabitRequest,
    ) -> Result<Habit, DomainError> {
        req.validate_domain()?;
        let mut habit = self.get_habit(id).await?;
        if let Some(name) = req.name {
            name.trim().clone_into(&mut habit.name);
        }
        if let Some(target) = req.target_per_week {
            habit.target_per_week = target;
        }
        if let Some(active) = req.active {
            habit.active = active;
        }
        habit.updated_at = Utc::now();
        self.habits.update_habit(&habit).await?;
        Ok(habit)
    }

    /// Soft-deletes a habit.
    pub async fn delete_habit(&self, id: EntityId) -> Result<(), DomainError> {
        let _ = self.get_habit(id).await?;
        self.habits.soft_delete_habit(id, Utc::now()).await
    }

    /// Lists active completion logs for a habit.
    pub async fn list_habit_logs(&self, habit_id: EntityId) -> Result<Vec<HabitLog>, DomainError> {
        let _ = self.get_habit(habit_id).await?;
        self.habits.list_logs_for_habit(habit_id).await
    }

    /// Logs a daily completion for an existing habit.
    pub async fn log_habit(
        &self,
        habit_id: EntityId,
        req: CreateHabitLogRequest,
    ) -> Result<HabitLog, DomainError> {
        req.validate_domain()?;
        let _ = self.get_habit(habit_id).await?;

        let existing = self.habits.list_logs_for_habit(habit_id).await?;
        if let Some(found) = existing
            .into_iter()
            .find(|log| log.logged_date == req.logged_date)
        {
            return Ok(found);
        }

        let now = Utc::now();
        let log = HabitLog {
            id: EntityId::new(),
            habit_id,
            logged_date: req.logged_date,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.habits.create_log(&log).await?;
        Ok(log)
    }

    /// Soft-deletes a habit completion log.
    pub async fn delete_habit_log(
        &self,
        habit_id: EntityId,
        log_id: EntityId,
    ) -> Result<(), DomainError> {
        let _ = self.get_habit(habit_id).await?;
        self.habits.soft_delete_log(log_id, Utc::now()).await
    }
}
