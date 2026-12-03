import type { Note, UpdateNoteRequest } from '../api/client.js';
import { normalizeFolderPath, UNTITLED_NOTE_TITLE, validateFolderPath } from './noteText.js';

export interface NoteDraft {
  noteId: string;
  title: string;
  content: string;
  folder: string;
  tags: string[];
}

export function draftFromNote(note: Note): NoteDraft {
  return {
    noteId: note.id,
    title: note.title,
    content: note.content_markdown,
    folder: note.folder ?? '',
    tags: [...note.tags],
  };
}

export function buildNotePatch(draft: NoteDraft, note: Note): UpdateNoteRequest | null {
  const patch: UpdateNoteRequest = {};
  const title = draft.title.trim() || UNTITLED_NOTE_TITLE;
  if (title !== note.title) patch.title = title;
  if (draft.content !== note.content_markdown) patch.content_markdown = draft.content;
  const tags = [...new Set(draft.tags.map((tag) => tag.trim()).filter(Boolean))];
  if (tags.length !== note.tags.length || tags.some((tag, index) => tag !== note.tags[index])) {
    patch.tags = tags;
  }
  if (!validateFolderPath(draft.folder)) {
    const folder = normalizeFolderPath(draft.folder);
    if (folder !== note.folder) {
      if (folder === null) patch.clear_folder = true;
      else patch.folder = folder;
    }
  }
  return Object.keys(patch).length ? patch : null;
}

export function validateTag(input: string, tags: readonly string[]): string | null {
  const tag = input.trim();
  if (!tag) return 'Etiket boş olamaz.';
  if (Array.from(tag).length > 40) return 'Etiket en fazla 40 karakter olabilir.';
  if (tags.includes(tag)) return 'Bu etiket zaten ekli.';
  if (tags.length >= 20) return 'Bir nota en fazla 20 etiket eklenebilir.';
  return null;
}
