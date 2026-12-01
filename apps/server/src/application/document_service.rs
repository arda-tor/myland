use crate::domain::error::DomainError;
use crate::domain::ports::{BlobStore, DocumentRepository};
use chrono::Utc;
use myland_core::{
    CreateDocumentRequest, DocumentRecord, DomainValidate, EntityId, UpdateDocumentRequest,
};
use std::sync::Arc;

/// Maximum permitted document file upload size (25 MiB).
pub const MAX_UPLOAD_BYTES: u64 = 25 * 1024 * 1024;

/// Application service managing archived personal documents and their binary blobs.
#[derive(Debug, Clone)]
pub struct DocumentService {
    documents: Arc<dyn DocumentRepository>,
    blobs: Arc<dyn BlobStore>,
}

impl DocumentService {
    /// Creates a new `DocumentService`.
    pub fn new(documents: Arc<dyn DocumentRepository>, blobs: Arc<dyn BlobStore>) -> Self {
        Self { documents, blobs }
    }

    /// Lists all active document records sorted by `updated_at` descending.
    pub async fn list_documents(&self) -> Result<Vec<DocumentRecord>, DomainError> {
        let mut docs = self.documents.list_active().await?;
        docs.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        Ok(docs)
    }

    /// Fetches a single active document record by ID.
    pub async fn get_document(&self, id: EntityId) -> Result<DocumentRecord, DomainError> {
        self.documents
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("document {id} not found")))
    }

    /// Validates and creates a new document metadata record.
    pub async fn create_document(
        &self,
        req: CreateDocumentRequest,
    ) -> Result<DocumentRecord, DomainError> {
        req.validate_domain()?;
        let file_name = match req.file_name {
            Some(raw) if !raw.trim().is_empty() => sanitize_file_name(&raw)?,
            _ => String::new(),
        };
        let mime_type = req
            .mime_type
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "application/octet-stream".to_owned());

        let now = Utc::now();
        let doc = DocumentRecord {
            id: EntityId::new(),
            title: req.title.trim().to_owned(),
            category: req.category.trim().to_owned(),
            file_name,
            mime_type,
            size_bytes: 0,
            sha256: String::new(),
            expires_on: req.expires_on,
            notes: req
                .notes
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.documents.create(&doc).await?;
        Ok(doc)
    }

    /// Validates and updates metadata on an existing document record.
    pub async fn update_document(
        &self,
        id: EntityId,
        req: UpdateDocumentRequest,
    ) -> Result<DocumentRecord, DomainError> {
        req.validate_domain()?;
        let mut doc = self.get_document(id).await?;
        if let Some(title) = req.title {
            title.trim().clone_into(&mut doc.title);
        }
        if let Some(category) = req.category {
            category.trim().clone_into(&mut doc.category);
        }
        if req.clear_expires_on {
            doc.expires_on = None;
        } else if let Some(expires_on) = req.expires_on {
            doc.expires_on = Some(expires_on);
        }
        if req.clear_notes {
            doc.notes = None;
        } else if let Some(notes) = req.notes {
            let trimmed = notes.trim().to_owned();
            doc.notes = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
        }
        doc.updated_at = Utc::now();
        self.documents.update(&doc).await?;
        Ok(doc)
    }

    /// Soft-deletes a document record and removes its binary blob if stored.
    pub async fn delete_document(&self, id: EntityId) -> Result<(), DomainError> {
        let _ = self.get_document(id).await?;
        self.documents.soft_delete(id, Utc::now()).await?;
        let _ = self.blobs.delete(id).await;
        Ok(())
    }

    /// Validates filename and payload size, stores binary blob, and updates document metadata.
    pub async fn upload_file(
        &self,
        id: EntityId,
        raw_file_name: &str,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<DocumentRecord, DomainError> {
        let mut doc = self.get_document(id).await?;
        let safe_name = sanitize_file_name(raw_file_name)?;
        let len_u64 = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if len_u64 > MAX_UPLOAD_BYTES {
            return Err(DomainError::PayloadTooLarge {
                max_bytes: MAX_UPLOAD_BYTES,
            });
        }
        if bytes.is_empty() {
            return Err(DomainError::Core(myland_core::DomainError::Validation(
                "uploaded file must not be empty".to_owned(),
            )));
        }

        let uploaded = self.blobs.put(id, bytes).await?;
        doc.file_name = safe_name;
        doc.mime_type = sanitize_mime_type(mime_type);
        doc.size_bytes = uploaded.size_bytes;
        doc.sha256 = uploaded.sha256;
        doc.updated_at = Utc::now();
        self.documents.update(&doc).await?;
        Ok(doc)
    }

    /// Downloads the binary blob and metadata for a document.
    pub async fn download_file(
        &self,
        id: EntityId,
    ) -> Result<(DocumentRecord, Vec<u8>), DomainError> {
        let doc = self.get_document(id).await?;
        if doc.size_bytes <= 0 {
            return Err(DomainError::NotFound(format!(
                "document {id} has no uploaded file"
            )));
        }
        let bytes = self.blobs.get(id).await?;
        Ok((doc, bytes))
    }
}

/// Rejects path traversal attempts, directory separators, null bytes, and control characters.
pub fn sanitize_file_name(raw: &str) -> Result<String, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(DomainError::InvalidFilePath(
            "file name must not be empty".to_owned(),
        ));
    }
    if trimmed.len() > 255 {
        return Err(DomainError::InvalidFilePath(
            "file name exceeds 255 bytes".to_owned(),
        ));
    }
    if trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
        || trimmed.starts_with('.')
        || trimmed.chars().any(char::is_control)
    {
        return Err(DomainError::InvalidFilePath(format!(
            "unsafe file name rejected: '{trimmed}'"
        )));
    }
    Ok(trimmed.to_owned())
}

fn sanitize_mime_type(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 120 || trimmed.chars().any(char::is_control) {
        "application/octet-stream".to_owned()
    } else {
        trimmed.to_owned()
    }
}
