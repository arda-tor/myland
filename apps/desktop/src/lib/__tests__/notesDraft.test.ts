import { describe, expect, it } from 'vitest';
import type { Note } from '../api/client.js';
import { buildNotePatch, draftFromNote, validateTag } from '../notes/draft.js';

const note: Note = {
  id: 'one', title: 'İlk not', content_markdown: 'İçerik', tags: ['Günlük'], folder: 'İş', pinned: false,
  updated_at: '2026-03-01T12:00:00Z', created_at: '2026-03-01T12:00:00Z', deleted_at: null,
};
const draft = draftFromNote(note);

describe('Notes draft', () => {
  it('omits unchanged fields and only sends changed values', () => {
    expect(buildNotePatch(draft, note)).toBeNull();
    expect(buildNotePatch({ ...draft, content: '', tags: [' İş ', 'İş', ''] }, note))
      .toEqual({ content_markdown: '', tags: ['İş'] });
  });

  it('preserves the API title and folder rules', () => {
    expect(buildNotePatch({ ...draft, title: ' ', folder: '' }, note))
      .toEqual({ title: 'Başlıksız not', clear_folder: true });
    expect(buildNotePatch({ ...draft, folder: '../a' }, note)).toBeNull();
    expect(buildNotePatch({ ...draft, folder: ' İş / Teknik ' }, note)).toEqual({ folder: 'İş/Teknik' });
  });

  it('returns a validation result for each tag limit', () => {
    expect(validateTag(' ', [])).toMatch(/boş/);
    expect(validateTag('a'.repeat(41), [])).toMatch(/40/);
    expect(validateTag(' Günlük ', note.tags)).toMatch(/zaten/);
    expect(validateTag('Yeni', Array.from({ length: 20 }, (_, index) => String(index)))).toMatch(/20/);
    expect(validateTag('Yeni', note.tags)).toBeNull();
  });
});
