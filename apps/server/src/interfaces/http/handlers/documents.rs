use crate::domain::error::DomainError;
use crate::interfaces::http::auth::AuthenticatedUser;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::Json;
use axum::extract::{Multipart, Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::IntoResponse;
use myland_core::{
    CreateDocumentRequest, DocumentRecord, EntityId, ProblemDetails, UpdateDocumentRequest,
};

/// List all active archived documents.
#[utoipa::path(
    get,
    path = "/api/v1/documents",
    tag = "documents",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of document records", body = [DocumentRecord])
    )
)]
pub async fn list_documents(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<DocumentRecord>>, ApiError> {
    Ok(Json(state.documents.list_documents().await?))
}

/// Fetch a single document record.
#[utoipa::path(
    get,
    path = "/api/v1/documents/{id}",
    tag = "documents",
    params(("id" = EntityId, Path, description = "Document ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Document found", body = DocumentRecord),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn get_document(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<DocumentRecord>, ApiError> {
    Ok(Json(state.documents.get_document(id).await?))
}

/// Create a new document metadata record.
#[utoipa::path(
    post,
    path = "/api/v1/documents",
    tag = "documents",
    request_body = CreateDocumentRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Document created", body = DocumentRecord)
    )
)]
pub async fn create_document(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateDocumentRequest>,
) -> Result<(StatusCode, Json<DocumentRecord>), ApiError> {
    let doc = state.documents.create_document(req).await?;
    Ok((StatusCode::CREATED, Json(doc)))
}

/// Update metadata for an existing document record.
#[utoipa::path(
    patch,
    path = "/api/v1/documents/{id}",
    tag = "documents",
    params(("id" = EntityId, Path, description = "Document ID")),
    request_body = UpdateDocumentRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Document updated", body = DocumentRecord)
    )
)]
pub async fn update_document(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<UpdateDocumentRequest>,
) -> Result<Json<DocumentRecord>, ApiError> {
    Ok(Json(state.documents.update_document(id, req).await?))
}

/// Soft-delete a document record and purge its binary blob.
#[utoipa::path(
    delete,
    path = "/api/v1/documents/{id}",
    tag = "documents",
    params(("id" = EntityId, Path, description = "Document ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Document deleted")
    )
)]
pub async fn delete_document(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<StatusCode, ApiError> {
    state.documents.delete_document(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Upload or replace the binary file attached to a document record (`multipart/form-data`).
#[utoipa::path(
    put,
    path = "/api/v1/documents/{id}/file",
    tag = "documents",
    params(("id" = EntityId, Path, description = "Document ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "File uploaded", body = DocumentRecord),
        (status = 400, description = "Invalid filename or multipart payload", body = ProblemDetails),
        (status = 413, description = "File exceeds 25 MiB limit", body = ProblemDetails)
    )
)]
pub async fn upload_document_file(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    mut multipart: Multipart,
) -> Result<Json<DocumentRecord>, ApiError> {
    while let Some(field) = multipart.next_field().await.map_err(|e| {
        ApiError(DomainError::InvalidFilePath(format!(
            "invalid multipart field: {e}"
        )))
    })? {
        if field.name() == Some("file") || field.file_name().is_some() {
            let file_name = field.file_name().unwrap_or("").to_owned();
            let content_type = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_owned();
            let bytes = field.bytes().await.map_err(|e| {
                ApiError(DomainError::InvalidFilePath(format!(
                    "failed to read uploaded file bytes: {e}"
                )))
            })?;

            let updated = state
                .documents
                .upload_file(id, &file_name, &content_type, &bytes)
                .await?;
            return Ok(Json(updated));
        }
    }

    Err(ApiError(DomainError::Core(
        myland_core::DomainError::Validation(
            "multipart payload must contain a 'file' field".to_owned(),
        ),
    )))
}

/// Download the binary file attached to a document record.
#[utoipa::path(
    get,
    path = "/api/v1/documents/{id}/file",
    tag = "documents",
    params(("id" = EntityId, Path, description = "Document ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Binary file stream"),
        (status = 404, description = "Document or file not found", body = ProblemDetails)
    )
)]
pub async fn download_document_file(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<impl IntoResponse, ApiError> {
    let (doc, bytes) = state.documents.download_file(id).await?;
    let mut headers = HeaderMap::new();
    let content_type = HeaderValue::from_str(&doc.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    headers.insert(header::CONTENT_TYPE, content_type);

    let safe_disposition = format!(
        "attachment; filename=\"{}\"",
        doc.file_name.replace('"', "_")
    );
    if let Ok(val) = HeaderValue::from_str(&safe_disposition) {
        headers.insert(header::CONTENT_DISPOSITION, val);
    }

    Ok((StatusCode::OK, headers, bytes))
}
