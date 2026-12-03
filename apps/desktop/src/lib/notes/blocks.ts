export type BlockKind = 'paragraph' | 'heading' | 'list' | 'quote' | 'callout' | 'code' | 'table' | 'blank';
export type BlockStyle = 'paragraph' | 'heading1' | 'heading2' | 'heading3' | 'bullet' | 'task' | 'quote' | 'code';

export interface MdBlock {
  id: string;
  kind: BlockKind;
  start: number;
  end: number;
  source: string;
  startLine: number;
}

export const headingPattern = /^(#{1,3})\s+(.+)$/;
export const calloutPattern = /^>\s*\[!(NOTE|TIP|WARNING|IMPORTANT)\](?:\s+(.*))?$/i;
export const bulletPattern = /^[-*]\s+/;
export const orderedPattern = /^\d+[.)]\s+(.+)$/;

export function isTableSeparator(line: string): boolean {
  const trimmed = line.trim();
  if (!trimmed.includes('|')) return false;
  const cells = trimmed.replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim());
  return cells.length >= 2 && cells.every((cell) => /^:?-{3,}:?$/.test(cell));
}

function kindAt(line: string, next?: string): BlockKind {
  if (!line) return 'blank';
  if (line.startsWith('```')) return 'code';
  if (headingPattern.test(line)) return 'heading';
  if (line.startsWith('>')) return calloutPattern.test(line) ? 'callout' : 'quote';
  if (line.includes('|') && next && isTableSeparator(next)) return 'table';
  if (bulletPattern.test(line) || orderedPattern.test(line)) return 'list';
  return 'paragraph';
}

/** Recognizes incomplete markers while a block is being typed. */
export function editableBlockKind(source: string): BlockKind {
  const [first, second] = source.split(/\r?\n/, 2);
  const line = first.trimStart();
  if (/^#{1,3}[\t ]/.test(line)) return 'heading';
  if (/^(?:[-*]|\d+[.)])[\t ]/.test(line)) return 'list';
  const kind = kindAt(line.trimEnd(), second?.trim());
  return kind === 'blank' ? 'paragraph' : kind;
}

export function splitBlocks(markdown: string): MdBlock[] {
  const lines = [...markdown.matchAll(/[^\n]*\n|[^\n]+$/g)].map((match) => ({
    start: match.index,
    text: match[0].trim(),
  }));
  const blocks: MdBlock[] = [];
  let i = 0;
  while (i < lines.length) {
    const first = i++;
    const line = lines[first].text;
    const kind = kindAt(line, lines[i]?.text);

    if (kind === 'code') {
      while (i < lines.length && !lines[i].text.startsWith('```')) i++;
      if (i < lines.length) i++;
    } else if (kind === 'quote' || kind === 'callout') {
      while (lines[i]?.text.startsWith('>')) i++;
    } else if (kind === 'table') {
      i++;
      while (lines[i]?.text.includes('|')) i++;
    } else if (kind === 'list') {
      const match = bulletPattern.test(line) ? bulletPattern : orderedPattern;
      while (i < lines.length && match.test(lines[i].text)) i++;
    } else if (kind === 'paragraph') {
      while (i < lines.length && kindAt(lines[i].text, lines[i + 1]?.text) === 'paragraph') i++;
    }

    while (i < lines.length && !lines[i].text) i++;
    const start = lines[first].start;
    const end = lines[i]?.start ?? markdown.length;
    blocks.push({ id: `${first}:${kind}`, kind, start, end, source: markdown.slice(start, end), startLine: first });
  }
  return blocks;
}

export function blockContent(source: string): string {
  return source.replace(/(?:\r?\n[^\S\r\n]*)+$/, '');
}

export function replaceBlock(markdown: string, block: MdBlock, source: string): string {
  return markdown.slice(0, block.start) + source + markdown.slice(block.end);
}

export function lineEnding(source: string): string {
  return /\r?\n/.exec(source)?.[0] ?? '\n';
}

export function insertBlockAfter(markdown: string, block: MdBlock, source: string) {
  const eol = lineEnding(markdown);
  const separator = eol.repeat(2);
  const before = markdown.slice(0, block.end);
  const trailingLines = before.slice(blockContent(before).length).match(/\n/g)?.length ?? 0;
  const prefix = eol.repeat(Math.max(0, 2 - trailingLines));
  const offset = before.length + prefix.length;
  const after = markdown.slice(block.end);
  return { md: before + prefix + source + (after ? separator : '') + after, offset };
}

export function removeBlock(markdown: string, block: MdBlock) {
  return {
    md: replaceBlock(markdown, block, ''),
    previousEnd: blockContent(markdown.slice(0, block.start)).length,
  };
}

const listMarker = /^(\s*)([-*]|\d+[.)])[\t ]+(?:\[([ xX])\](?:[\t ]+|$))?/;

export function continueListLine(line: string): string | null {
  const match = listMarker.exec(line);
  if (!match || !line.slice(match[0].length).trim()) return null;
  const [, indent, marker, task] = match;
  const next = /^\d/.test(marker) ? `${Number.parseInt(marker, 10) + 1}${marker.at(-1)}` : marker;
  return `${indent}${next} ${task === undefined ? '' : '[ ] '}`;
}

export function convertBlock(source: string, style: BlockStyle): string {
  const eol = lineEnding(source);
  const body = blockContent(source);
  const tail = source.slice(body.length);
  const lines = body.split(/\r?\n/);
  const fenced = lines[0].trim().startsWith('```');
  const content = fenced
    ? lines.slice(1, lines.length > 1 && lines.at(-1)?.trim().startsWith('```') ? -1 : undefined)
    : lines.map((line) => line.replace(/^\s*#{1,3}\s+|^\s*>\s?(?:\[!\w+\]\s*)?/, '').replace(listMarker, ''));
  if (!content.length) content.push('');
  if (style === 'code') return ['```', ...content, '```'].join(eol) + tail;
  const prefixes = {
    paragraph: '', heading1: '# ', heading2: '## ', heading3: '### ', bullet: '- ', task: '- [ ] ', quote: '> ',
  };
  return content.map((line, index) => style.startsWith('heading') && index > 0 ? line : prefixes[style] + line).join(eol) + tail;
}

const inlineMarkup = /\[\[([^\]|]+)(?:\|([^\]]+))?\]\]|`([^`]+)`|\*\*([^*]+)\*\*|\*([^*]+)\*/g;

/** Maps a caret in rendered text to the source code unit before the following character. */
export function mapRenderedOffsetToSource(source: string, kind: BlockKind, offset: number): number {
  const lines = [...blockContent(source).matchAll(/[^\n]*\n|[^\n]+$/g)];
  const positions: number[] = [];
  let lastEnd = source.length;

  function append(text: string, start: number, inline = true) {
    let cursor = 0;
    for (const match of inline ? text.matchAll(inlineMarkup) : []) {
      for (; cursor < match.index; cursor++) positions.push(start + cursor);
      const visible = match[2] ?? match[1] ?? match[3] ?? match[4] ?? match[5];
      const inner = match[0].indexOf(visible, match[2] !== undefined ? match[0].indexOf('|') + 1 : 0);
      const leading = match[1] === undefined ? 0 : visible.length - visible.trimStart().length;
      const length = match[1] === undefined ? visible.length : visible.trim().length;
      for (let j = 0; j < length; j++) positions.push(start + match.index + inner + leading + j);
      cursor = match.index + match[0].length;
    }
    for (; cursor < text.length; cursor++) positions.push(start + cursor);
    lastEnd = start + text.length;
  }

  for (const [i, line] of lines.entries()) {
    const raw = line[0].replace(/\r?\n$/, '');
    let text = raw.trim();
    let start = line.index + raw.length - raw.trimStart().length;
    if (kind === 'code') {
      if (i === 0 || text.startsWith('```')) continue;
      if (i > 1) positions.push(line.index - 1);
      append(raw, line.index, false);
      continue;
    }
    if (kind === 'table') {
      if (i === 1) continue;
      for (const cell of text.matchAll(/[^|]+/g)) {
        const value = cell[0].trim();
        if (value) append(value, start + cell.index + cell[0].indexOf(value));
      }
      continue;
    }
    const prefix = kind === 'heading' ? /^#{1,3}\s+/.exec(text)
      : kind === 'list' ? listMarker.exec(text)
      : kind === 'quote' || kind === 'callout' ? /^>\s?(?:\[!\w+\]\s*)?/.exec(text)
      : null;
    if (prefix) {
      start += prefix[0].length;
      text = text.slice(prefix[0].length);
    }
    if (i && kind === 'paragraph') positions.push(line.index - 1);
    append(text, start);
  }
  return positions[Math.max(0, offset)] ?? lastEnd;
}

export function sourceIndex(source: string, editorIndex: number): number {
  let index = 0;
  for (let i = 0; i < editorIndex && index < source.length; i++) {
    index += source.startsWith('\r\n', index) ? 2 : 1;
  }
  return index;
}

/** Preserve existing line endings outside the changed range of a normalized textarea value. */
export function updateTextWithLineEndings(source: string, value: string, fallback = '\n'): string {
  const previous = source.replace(/\r\n/g, '\n');
  if (previous === value) return source;
  let left = 0;
  while (left < previous.length && left < value.length && previous[left] === value[left]) left++;
  let right = 0;
  while (right < previous.length - left && right < value.length - left &&
    previous.at(-1 - right) === value.at(-1 - right)) right++;
  const eol = source.includes('\n') ? lineEnding(source) : fallback;
  const inserted = value.slice(left, value.length - right).replace(/\n/g, eol);
  return source.slice(0, sourceIndex(source, left)) + inserted + source.slice(sourceIndex(source, previous.length - right));
}
