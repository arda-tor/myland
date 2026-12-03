import type { Note } from '../api/client.js';

export type NoteListFilter = { kind: 'folder' | 'tag'; value: string } | null;
export type NoteScope = 'all' | 'pinned';

export function sortNotes(notes: readonly Note[]): Note[] {
  return [...notes].sort((a, b) =>
    Number(b.pinned) - Number(a.pinned) || Date.parse(b.updated_at) - Date.parse(a.updated_at)
  );
}

export function filterNotes(
  notes: readonly Note[],
  { query, scope, filter }: { query: string; scope: NoteScope; filter: NoteListFilter },
): Note[] {
  const term = query.trim().normalize().toLocaleLowerCase('tr-TR');
  return notes.filter((note) => {
    if (scope === 'pinned' && !note.pinned) return false;
    if (filter?.kind === 'folder' &&
        note.folder !== filter.value && !note.folder?.startsWith(`${filter.value}/`)) return false;
    if (filter?.kind === 'tag' && !note.tags.includes(filter.value)) return false;
    return !term || [note.title, note.content_markdown, note.folder ?? '', ...note.tags]
      .some((value) => value.normalize().toLocaleLowerCase('tr-TR').includes(term));
  });
}

export function collectFolders(notes: readonly Note[]): string[] {
  const folders = new Set<string>();
  for (const note of notes) {
    const parts = note.folder?.split('/') ?? [];
    parts.forEach((_, index) => folders.add(parts.slice(0, index + 1).join('/')));
  }
  return [...folders].sort((a, b) => a.localeCompare(b, 'tr'));
}

export function collectTags(notes: readonly Note[]): string[] {
  return [...new Set(notes.flatMap((note) => note.tags))].sort((a, b) => a.localeCompare(b, 'tr'));
}

export function groupNotes(notes: readonly Note[], now = new Date()): { label: string; notes: Note[] }[] {
  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const yesterday = new Date(midnight);
  const week = new Date(midnight);
  yesterday.setDate(yesterday.getDate() - 1);
  week.setDate(week.getDate() - 6);
  const month = new Date(now.getFullYear(), now.getMonth(), 1);
  const groups = ['Sabitlenenler', 'Bugün', 'Dün', 'Son 7 gün', 'Bu ay', 'Daha eski']
    .map((label) => ({ label, notes: [] as Note[] }));
  for (const note of sortNotes(notes)) {
    const date = Date.parse(note.updated_at);
    const index = note.pinned ? 0 : date >= +midnight ? 1 : date >= +yesterday ? 2 : date >= +week ? 3 : date >= +month ? 4 : 5;
    groups[index].notes.push(note);
  }
  return groups.filter((group) => group.notes.length);
}
