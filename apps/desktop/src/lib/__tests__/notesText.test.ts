import { describe, expect, it } from 'vitest';
import {
  computeNoteStats, normalizeFolderPath, notePreviewText, toggleMarkdownChecklistLine, validateFolderPath,
} from '../notes/noteText.js';

describe('Notes text', () => {
  it('creates a compact plain-text preview', () => {
    const markdown = [
      '# Başlık', '> [!NOTE] Bir **not**', '- [ ] görev', '[[Hedef|Takma ad]] [[Not]]',
      '```ts', '`kod` | _vurgu_', '```',
    ].join('\n');
    expect(notePreviewText(markdown)).toBe('Başlık Bir not görev Takma ad Not kod vurgu');
    expect(notePreviewText('uzun içerik', 6)).toBe('uzun…');
  });

  it.each(['../x', 'a\\b', 'a//b', '/a', 'a'.repeat(121)])('rejects invalid folder %s', (folder) => {
    expect(validateFolderPath(folder)).toBeTruthy();
  });

  it('normalizes valid folders and supports clearing them', () => {
    expect(validateFolderPath(' İş / Plan ')).toBeNull();
    expect(normalizeFolderPath(' İş / Plan ')).toBe('İş/Plan');
    expect(normalizeFolderPath('')).toBeNull();
  });

  it('toggles only the requested checklist line', () => {
    const markdown = '# Bugün\n- [ ] İlk\n- [X] İkinci';
    expect(toggleMarkdownChecklistLine(markdown, 1)).toBe('# Bugün\n- [x] İlk\n- [X] İkinci');
    expect(toggleMarkdownChecklistLine(markdown, 2)).toBe('# Bugün\n- [ ] İlk\n- [ ] İkinci');
    expect(toggleMarkdownChecklistLine(markdown, 0)).toBe(markdown);
  });

  it('counts words and characters and estimates reading time', () => {
    expect(computeNoteStats('İki kelime')).toEqual({ words: 2, chars: 10, readingMinutes: 1 });
    expect(computeNoteStats('')).toEqual({ words: 0, chars: 0, readingMinutes: 0 });
  });
});
