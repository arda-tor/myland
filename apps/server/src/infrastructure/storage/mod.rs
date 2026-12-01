use crate::application::{MAX_UPLOAD_BYTES, sanitize_file_name};
use crate::domain::entities::UploadedBlob;
use crate::domain::error::DomainError;
use crate::domain::ports::BlobStore;
use async_trait::async_trait;
use myland_core::EntityId;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Local filesystem `BlobStore` preventing path traversal and enforcing the 25 MiB upload ceiling.
#[derive(Debug, Clone)]
pub struct LocalBlobStore {
    base_dir: PathBuf,
    max_bytes: u64,
}

impl LocalBlobStore {
    /// Initializes a `LocalBlobStore`, creating and canonicalizing `base_dir`.
    pub fn new(base_dir: impl AsRef<Path>) -> Result<Self, DomainError> {
        let dir = base_dir.as_ref();
        std::fs::create_dir_all(dir)
            .map_err(|e| DomainError::Storage(format!("failed to create blob directory: {e}")))?;
        let canonical = std::fs::canonicalize(dir).map_err(|e| {
            DomainError::Storage(format!("failed to canonicalize blob directory: {e}"))
        })?;
        Ok(Self {
            base_dir: canonical,
            max_bytes: MAX_UPLOAD_BYTES,
        })
    }

    /// Resolves a safe storage path strictly inside `self.base_dir` for a document ID.
    pub fn resolve_blob_path(&self, doc_id: EntityId) -> Result<PathBuf, DomainError> {
        let safe_name = sanitize_file_name(&format!("{doc_id}.blob"))?;
        self.resolve_safe_child(&safe_name)
    }

    /// Validates an arbitrary relative filename and guarantees it resolves directly inside `base_dir`.
    pub fn resolve_safe_child(&self, raw_name: &str) -> Result<PathBuf, DomainError> {
        let safe_name = sanitize_file_name(raw_name)?;
        let candidate = self.base_dir.join(&safe_name);
        if candidate.parent() != Some(self.base_dir.as_path()) {
            return Err(DomainError::InvalidFilePath(
                "resolved path escapes storage root".to_owned(),
            ));
        }
        Ok(candidate)
    }
}

#[async_trait]
impl BlobStore for LocalBlobStore {
    async fn put(&self, doc_id: EntityId, data: &[u8]) -> Result<UploadedBlob, DomainError> {
        let len_u64 = u64::try_from(data.len()).unwrap_or(u64::MAX);
        if len_u64 > self.max_bytes {
            return Err(DomainError::PayloadTooLarge {
                max_bytes: self.max_bytes,
            });
        }

        let target = self.resolve_blob_path(doc_id)?;
        let tmp = self.resolve_safe_child(&format!("{doc_id}.tmp"))?;

        tokio::fs::write(&tmp, data)
            .await
            .map_err(|e| DomainError::Storage(format!("failed to write blob temp file: {e}")))?;
        tokio::fs::rename(&tmp, &target)
            .await
            .map_err(|e| DomainError::Storage(format!("failed to finalize blob file: {e}")))?;

        let sha256 = hex::encode(Sha256::digest(data));
        let size_bytes = i64::try_from(data.len())
            .map_err(|_| DomainError::Storage("blob length exceeds i64".to_owned()))?;

        Ok(UploadedBlob { size_bytes, sha256 })
    }

    async fn get(&self, doc_id: EntityId) -> Result<Vec<u8>, DomainError> {
        let target = self.resolve_blob_path(doc_id)?;
        tokio::fs::read(&target).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                DomainError::NotFound(format!("blob for document {doc_id} not found"))
            } else {
                DomainError::Storage(format!("failed to read blob: {e}"))
            }
        })
    }

    async fn delete(&self, doc_id: EntityId) -> Result<(), DomainError> {
        let target = self.resolve_blob_path(doc_id)?;
        match tokio::fs::remove_file(&target).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(DomainError::Storage(format!("failed to delete blob: {e}"))),
        }
    }
}
