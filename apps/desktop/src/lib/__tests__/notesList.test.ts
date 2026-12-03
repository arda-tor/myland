import { describe, expect, it } from 'vitest';
import type { Note } from '../api/client.js';
import { collectFolders, collectTags, filterNotes, groupNotes, sortNotes } from '../notes/noteList.js';

function note(id: string, fields: Partial<Note>): Note {
  return {
    id, title: '', content_markdown: '', tags: [], folder: null, pinned: false,
    updated_at: '2026-03-01T12:00:00Z', created_at: '2026-03-01T12:00:00Z', deleted_at: null,
    ...fields,
  };
}

const notes = [
  note('one', { title: 'İSTANBUL', folder: 'İş/Sunucu', tags: ['Günlük'] }),
  note('two', { title: 'IŞIK', content_markdown: 'KİTAP', folder: 'İş', pinned: true }),
  note('three', { title: 'Ankara', updated_at: '2026-04-01T12:00:00Z', tags: ['Gezi'] }),
];

describe('Notes list', () => {
  it('sorts pinned first and then newest without mutating its input', () => {
    expect(sortNotes(notes).map(({ id }) => id)).toEqual(['two', 'three', 'one']);
    expect(notes[0].id).toBe('one');
  });

  it.each([['istanbul', 'one'], ['ışık', 'two'], ['kitap', 'two'], ['iş/sunucu', 'one'], ['günlük', 'one']])(
    'matches Turkish query %s across the searchable fields',
    (query, id) => {
      expect(filterNotes(notes, { query, scope: 'all', filter: null }).map((note) => note.id)).toEqual([id]);
    },
  );

  it('combines scope, folder descendants, and tag or query filters', () => {
    const folder = { kind: 'folder', value: 'İş' } as const;
    expect(filterNotes(notes, { query: '', scope: 'all', filter: folder })).toHaveLength(2);
    expect(filterNotes(notes, { query: '', scope: 'pinned', filter: folder })).toEqual([notes[1]]);
    expect(filterNotes(notes, { query: '', scope: 'all', filter: { kind: 'tag', value: 'Gezi' } })).toEqual([notes[2]]);
    expect(filterNotes(notes, { query: 'olmayan', scope: 'all', filter: null })).toEqual([]);
  });

  it('lists unique tag and folder options and includes otherwise absent parent paths', () => {
    expect(collectFolders([notes[0]])).toEqual(['İş', 'İş/Sunucu']);
    expect(collectTags([...notes, notes[0]])).toEqual(['Gezi', 'Günlük']);
  });
  it('groups pinned and recent notes by local calendar day without duplicates', () => {
    const now = new Date(2026, 2, 20, 12);
    const example = (id: string, day: number, pinned = false) => note(id, {
      updated_at: new Date(2026, 2, day, 9).toISOString(),
      pinned,
    });
    const grouped = groupNotes([
      example('old', 0), example('month', 5), example('week', 14),
      example('yesterday', 19), example('today', 20), example('pin', 20, true),
    ], now);
    expect(grouped.map(({ label, notes }) => [label, notes.map(({ id }) => id)])).toEqual([
      ['Sabitlenenler', ['pin']], ['Bugün', ['today']], ['Dün', ['yesterday']],
      ['Son 7 gün', ['week']], ['Bu ay', ['month']], ['Daha eski', ['old']],
    ]);
  });

});
