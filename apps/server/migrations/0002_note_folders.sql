-- Add optional hierarchical folder path support to notes for knowledge vault organization.

ALTER TABLE notes ADD COLUMN IF NOT EXISTS folder TEXT;
CREATE INDEX IF NOT EXISTS idx_notes_folder ON notes (folder) WHERE deleted_at IS NULL;
