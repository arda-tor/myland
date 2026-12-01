use crate::domain::error::DomainError;
use crate::domain::ports::NoteRepository;
use chrono::Utc;
use myland_core::{
    CreateNoteRequest, DomainValidate, EntityId, Note, UpdateNoteRequest, normalize_folder,
};
use std::sync::Arc;

/// Application service managing Markdown notes in the personal knowledge vault.
#[derive(Debug, Clone)]
pub struct NoteService {
    notes: Arc<dyn NoteRepository>,
}

impl NoteService {
    /// Creates a new `NoteService`.
    pub fn new(notes: Arc<dyn NoteRepository>) -> Self {
        Self { notes }
    }

    /// Lists all active notes (pinned first, then most recently updated).
    pub async fn list_notes(&self) -> Result<Vec<Note>, DomainError> {
        let mut notes = self.notes.list_active().await?;
        notes.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.updated_at.cmp(&a.updated_at))
        });
        Ok(notes)
    }

    /// Fetches an active note by ID.
    pub async fn get_note(&self, id: EntityId) -> Result<Note, DomainError> {
        self.notes
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("note {id} not found")))
    }

    /// Validates and creates a new note.
    pub async fn create_note(&self, req: CreateNoteRequest) -> Result<Note, DomainError> {
        req.validate_domain()?;
        let folder = normalize_folder(req.folder.as_deref())?;
        let now = Utc::now();
        let note = Note {
            id: EntityId::new(),
            title: req.title.trim().to_owned(),
            content_markdown: req.content_markdown,
            tags: normalize_tags(req.tags),
            folder,
            pinned: req.pinned.unwrap_or(false),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.notes.create(&note).await?;
        Ok(note)
    }

    /// Validates and updates an existing note.
    pub async fn update_note(
        &self,
        id: EntityId,
        req: UpdateNoteRequest,
    ) -> Result<Note, DomainError> {
        req.validate_domain()?;
        let mut note = self.get_note(id).await?;
        if let Some(title) = req.title {
            title.trim().clone_into(&mut note.title);
        }
        if let Some(content) = req.content_markdown {
            note.content_markdown = content;
        }
        if let Some(tags) = req.tags {
            note.tags = normalize_tags(tags);
        }
        if req.clear_folder {
            note.folder = None;
        } else if let Some(folder) = req.folder {
            note.folder = normalize_folder(Some(folder.as_str()))?;
        }
        if let Some(pinned) = req.pinned {
            note.pinned = pinned;
        }
        note.updated_at = Utc::now();
        self.notes.update(&note).await?;
        Ok(note)
    }

    /// Soft-deletes a note.
    pub async fn delete_note(&self, id: EntityId) -> Result<(), DomainError> {
        let _ = self.get_note(id).await?;
        self.notes.soft_delete(id, Utc::now()).await
    }
}

fn normalize_tags(tags: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::with_capacity(tags.len());
    for tag in tags {
        let trimmed = tag.trim().to_owned();
        if !trimmed.is_empty() && !normalized.contains(&trimmed) {
            normalized.push(trimmed);
        }
    }
    normalized
}
