use crate::interfaces::http::auth::AuthenticatedUser;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use myland_core::{CreateNoteRequest, EntityId, Note, ProblemDetails, UpdateNoteRequest};

/// List all active notes.
#[utoipa::path(
    get,
    path = "/api/v1/notes",
    tag = "notes",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of active notes", body = [Note])
    )
)]
pub async fn list_notes(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Note>>, ApiError> {
    Ok(Json(state.notes.list_notes().await?))
}

/// Fetch a single active note.
#[utoipa::path(
    get,
    path = "/api/v1/notes/{id}",
    tag = "notes",
    params(("id" = EntityId, Path, description = "Note ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Note found", body = Note),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn get_note(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<Note>, ApiError> {
    Ok(Json(state.notes.get_note(id).await?))
}

/// Create a new Markdown note.
#[utoipa::path(
    post,
    path = "/api/v1/notes",
    tag = "notes",
    request_body = CreateNoteRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Note created", body = Note)
    )
)]
pub async fn create_note(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateNoteRequest>,
) -> Result<(StatusCode, Json<Note>), ApiError> {
    let note = state.notes.create_note(req).await?;
    Ok((StatusCode::CREATED, Json(note)))
}

/// Update an existing note.
#[utoipa::path(
    patch,
    path = "/api/v1/notes/{id}",
    tag = "notes",
    params(("id" = EntityId, Path, description = "Note ID")),
    request_body = UpdateNoteRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Note updated", body = Note)
    )
)]
pub async fn update_note(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<UpdateNoteRequest>,
) -> Result<Json<Note>, ApiError> {
    Ok(Json(state.notes.update_note(id, req).await?))
}

/// Soft-delete a note.
#[utoipa::path(
    delete,
    path = "/api/v1/notes/{id}",
    tag = "notes",
    params(("id" = EntityId, Path, description = "Note ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Note deleted")
    )
)]
pub async fn delete_note(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<StatusCode, ApiError> {
    state.notes.delete_note(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
