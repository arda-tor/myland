use crate::interfaces::http::auth::AuthenticatedUser;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use myland_core::{
    CreateHabitLogRequest, CreateHabitRequest, CreateTaskRequest, EntityId, Habit, HabitLog,
    ProblemDetails, Task, UpdateHabitRequest, UpdateTaskRequest,
};

/// List all active tasks.
#[utoipa::path(
    get,
    path = "/api/v1/tasks",
    tag = "tasks",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of active tasks", body = [Task]),
        (status = 401, description = "Unauthorized", body = ProblemDetails)
    )
)]
pub async fn list_tasks(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Task>>, ApiError> {
    Ok(Json(state.tasks.list_tasks().await?))
}

/// Get a single active task.
#[utoipa::path(
    get,
    path = "/api/v1/tasks/{id}",
    tag = "tasks",
    params(("id" = EntityId, Path, description = "Task ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Task found", body = Task),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn get_task(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<Task>, ApiError> {
    Ok(Json(state.tasks.get_task(id).await?))
}

/// Create a new task.
#[utoipa::path(
    post,
    path = "/api/v1/tasks",
    tag = "tasks",
    request_body = CreateTaskRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Task created", body = Task),
        (status = 422, description = "Validation error", body = ProblemDetails)
    )
)]
pub async fn create_task(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    let task = state.tasks.create_task(req).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

/// Update an existing task.
#[utoipa::path(
    patch,
    path = "/api/v1/tasks/{id}",
    tag = "tasks",
    params(("id" = EntityId, Path, description = "Task ID")),
    request_body = UpdateTaskRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Task updated", body = Task),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn update_task(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, ApiError> {
    Ok(Json(state.tasks.update_task(id, req).await?))
}

/// Soft-delete a task.
#[utoipa::path(
    delete,
    path = "/api/v1/tasks/{id}",
    tag = "tasks",
    params(("id" = EntityId, Path, description = "Task ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Task deleted"),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn delete_task(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<StatusCode, ApiError> {
    state.tasks.delete_task(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List all active habits.
#[utoipa::path(
    get,
    path = "/api/v1/habits",
    tag = "habits",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of active habits", body = [Habit])
    )
)]
pub async fn list_habits(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Habit>>, ApiError> {
    Ok(Json(state.tasks.list_habits().await?))
}

/// Get a single active habit.
#[utoipa::path(
    get,
    path = "/api/v1/habits/{id}",
    tag = "habits",
    params(("id" = EntityId, Path, description = "Habit ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Habit found", body = Habit),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn get_habit(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<Habit>, ApiError> {
    Ok(Json(state.tasks.get_habit(id).await?))
}

/// Create a new habit.
#[utoipa::path(
    post,
    path = "/api/v1/habits",
    tag = "habits",
    request_body = CreateHabitRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Habit created", body = Habit)
    )
)]
pub async fn create_habit(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateHabitRequest>,
) -> Result<(StatusCode, Json<Habit>), ApiError> {
    let habit = state.tasks.create_habit(req).await?;
    Ok((StatusCode::CREATED, Json(habit)))
}

/// Update an existing habit.
#[utoipa::path(
    patch,
    path = "/api/v1/habits/{id}",
    tag = "habits",
    params(("id" = EntityId, Path, description = "Habit ID")),
    request_body = UpdateHabitRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Habit updated", body = Habit)
    )
)]
pub async fn update_habit(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<UpdateHabitRequest>,
) -> Result<Json<Habit>, ApiError> {
    Ok(Json(state.tasks.update_habit(id, req).await?))
}

/// Soft-delete a habit.
#[utoipa::path(
    delete,
    path = "/api/v1/habits/{id}",
    tag = "habits",
    params(("id" = EntityId, Path, description = "Habit ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Habit deleted")
    )
)]
pub async fn delete_habit(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<StatusCode, ApiError> {
    state.tasks.delete_habit(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List completion logs for a habit.
#[utoipa::path(
    get,
    path = "/api/v1/habits/{id}/logs",
    tag = "habits",
    params(("id" = EntityId, Path, description = "Habit ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Habit logs", body = [HabitLog])
    )
)]
pub async fn list_habit_logs(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<Vec<HabitLog>>, ApiError> {
    Ok(Json(state.tasks.list_habit_logs(id).await?))
}

/// Log a completion date for a habit.
#[utoipa::path(
    post,
    path = "/api/v1/habits/{id}/logs",
    tag = "habits",
    params(("id" = EntityId, Path, description = "Habit ID")),
    request_body = CreateHabitLogRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Habit logged", body = HabitLog)
    )
)]
pub async fn log_habit(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<CreateHabitLogRequest>,
) -> Result<(StatusCode, Json<HabitLog>), ApiError> {
    let log = state.tasks.log_habit(id, req).await?;
    Ok((StatusCode::CREATED, Json(log)))
}

/// Soft-delete a habit completion log.
#[utoipa::path(
    delete,
    path = "/api/v1/habits/{id}/logs/{log_id}",
    tag = "habits",
    params(
        ("id" = EntityId, Path, description = "Habit ID"),
        ("log_id" = EntityId, Path, description = "Habit log ID")
    ),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Habit log deleted")
    )
)]
pub async fn delete_habit_log(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path((id, log_id)): Path<(EntityId, EntityId)>,
) -> Result<StatusCode, ApiError> {
    state.tasks.delete_habit_log(id, log_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
