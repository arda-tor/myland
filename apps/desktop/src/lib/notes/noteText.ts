import type { Note } from '../api/client.js';

export interface NoteStats {
  words: number;
  chars: number;
  readingMinutes: number;
}

/**
 * Normalizes a folder path into a safe, clean slash-delimited string or null.
 * Rejects traversal (`..`), backslashes, and empty segments.
 */
export function normalizeFolderPath(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const trimmed = raw.trim().replace(/^\/+|\/+$/g, '');
  if (!trimmed) return null;
  if (trimmed.includes('..') || trimmed.includes('\\') || trimmed.includes('//')) {
    return null;
  }
  const segments = trimmed
    .split('/')
    .map((s) => s.trim())
    .filter(Boolean);
  if (segments.length === 0) return null;
  const joined = segments.join('/');
  return joined.length <= 120 ? joined : joined.slice(0, 120);
}

/**
 * Validates a folder path input and returns an error string when invalid.
 */
export function validateFolderPath(raw: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;
  if (trimmed.length > 120) {
    return 'Klasör yolu en fazla 120 karakter olabilir.';
  }
  if (trimmed.includes('..') || trimmed.includes('\\')) {
    return 'Klasör yolunda ".." veya ters eğik çizgi kullanılamaz.';
  }
  if (trimmed.startsWith('/') || trimmed.endsWith('/') || trimmed.includes('//')) {
    return 'Klasör yolu "/" ile başlayamaz, bitemez ve ardışık "//" içeremez.';
  }
  return null;
}

/**
 * Generates deterministic URL/DOM-safe heading slugs supporting Turkish characters.
 */
export function slugifyHeading(text: string): string {
  const trMap: Record<string, string> = {
    ç: 'c',
    ğ: 'g',
    ı: 'i',
    İ: 'i',
    ö: 'o',
    ş: 's',
    ü: 'u',
    Ç: 'c',
    Ğ: 'g',
    Ö: 'o',
    Ş: 's',
    Ü: 'u',
  };

  const replaced = text
    .trim()
    .split('')
    .map((ch) => trMap[ch] ?? ch)
    .join('')
    .toLowerCase();

  const slug = replaced
    .replace(/[^a-z0-9\s-]/g, '')
    .replace(/\s+/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '');

  return slug || 'bolum';
}

export function resolveNoteByTitle(notes: readonly Note[], target: string): Note | null {
  const normalizedTarget = target.trim().toLocaleLowerCase('tr-TR');
  if (!normalizedTarget) return null;
  return (
    notes.find((note) => note.title.trim().toLocaleLowerCase('tr-TR') === normalizedTarget) ?? null
  );
}

/**
 * Computes word count, character count, and estimated reading time in minutes.
 */
export function computeNoteStats(markdown: string): NoteStats {
  const chars = markdown.length;
  const trimmed = markdown.trim();
  const words = trimmed ? trimmed.split(/\s+/).length : 0;
  const readingMinutes = words === 0 ? 0 : Math.max(1, Math.ceil(words / 200));
  return { words, chars, readingMinutes };
}

/**
 * Toggles a Markdown checklist line (`- [ ]` <-> `- [x]`) at the given 0-based line index.
 */
export function toggleMarkdownChecklistLine(markdown: string, lineIndex: number): string {
  const lines = markdown.split(/(\r?\n)/);
  const index = lineIndex * 2;
  if (!Number.isInteger(lineIndex) || index < 0 || index >= lines.length) {
    return markdown;
  }
  const line = lines[index];
  if (/^(\s*[-*]\s+)\[ \](\s+.*)$/.test(line)) {
    lines[index] = line.replace(/^(\s*[-*]\s+)\[ \](\s+.*)$/, '$1[x]$2');
  } else if (/^(\s*[-*]\s+)\[[xX]\](\s+.*)$/.test(line)) {
    lines[index] = line.replace(/^(\s*[-*]\s+)\[[xX]\](\s+.*)$/, '$1[ ]$2');
  }
  return lines.join('');
}

export const UNTITLED_NOTE_TITLE = 'Başlıksız not';

export function notePreviewText(markdown: string, maxChars = 160): string {
  const clean = markdown
    .replace(/^\s*```[^\n]*$/gm, '')
    .replace(/^\s*\|?[\s|:-]+\|[\s|:-]*$/gm, '')
    .replace(/^[\t ]*>[\t ]*(?:\[!\w+\][\t ]*)?/gm, '')
    .replace(/^[\t ]*(?:#{1,6}|[-*+]|\d+\.)[\t ]+(?:\[[ xX]\][\t ]+)?/gm, '')
    .replace(/\[\[([^\]|]+)(?:\|([^\]]+))?\]\]/g, (_, title, alias) => alias ?? title)
    .replace(/!?\[([^\]]+)\]\([^)]+\)/g, '$1')
    .replace(/<[^>]*>/g, '')
    .replace(/[*_`|]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
  const chars = Array.from(clean);
  return chars.length <= maxChars ? clean : `${chars.slice(0, Math.max(0, maxChars - 1)).join('').trimEnd()}…`;
}
