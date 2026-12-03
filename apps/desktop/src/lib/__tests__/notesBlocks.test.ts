import { describe, expect, it } from 'vitest';
import { WebFallbackMyLandClient } from '../api/index.js';
import {
  continueListLine, convertBlock, editableBlockKind, insertBlockAfter, mapRenderedOffsetToSource, removeBlock, replaceBlock,
  splitBlocks, updateTextWithLineEndings, type BlockStyle,
} from '../notes/blocks.js';
import { renderMarkdownBlock, renderSafeMarkdown } from '../utils/markdown.js';

function expectRoundTrip(markdown: string) {
  const blocks = splitBlocks(markdown);
  let offset = 0;
  for (const block of blocks) {
    expect(block.start).toBe(offset);
    expect(block.source).toBe(markdown.slice(block.start, block.end));
    expect(block.startLine).toBe(markdown.slice(0, offset).split('\n').length - 1);
    offset = block.end;
  }
  expect(offset).toBe(markdown.length);
  expect(blocks.map((block) => block.source).join('')).toBe(markdown);
  const stripIds = (html: string) => html.replace(/ id="h-[^"]+"/g, '');
  expect(stripIds(blocks.map((block) => renderMarkdownBlock(block)).filter(Boolean).join('\n')))
    .toBe(stripIds(renderSafeMarkdown(markdown)));
}

describe('Live Markdown blocks', () => {
  it('covers every persisted demo note exactly using the renderer grammar', async () => {
    const notes = await new WebFallbackMyLandClient().listNotes();
    expect(notes.length).toBeGreaterThan(0);
    for (const note of notes) expectRoundTrip(note.content_markdown);
  });

  it.each([
    '', ' \r\n\n', 'First line\nSecond line\n\n# Heading',
    ' \r\n# Heading\r\n\r\n> [!TIP] Advice\r\n> More\r\n',
    '| A | B |\n| --- | --- |\n| Value | Other |\n\n> Quote',
    '```ts\nconst first = 1;\n\nconst second = 2;\n```\n\n- [ ] Task\n* Item\n',
    '```txt\n\n# Unclosed code block', '3. Three\n4. Four\n- Item',
  ])('round-trips fixture %j', (markdown) => expectRoundTrip(markdown));

  it('replaces, inserts and removes only the intended block ranges', () => {
    const original = '# Başlık\r\n\r\nİkinci\r\n';
    const [heading, text] = splitBlocks(original);
    expect(replaceBlock(original, heading, '# Yeni\r\n\r\n')).toBe('# Yeni\r\n\r\nİkinci\r\n');
    expect(insertBlockAfter(original, heading, 'Ek')).toEqual({ md: '# Başlık\r\n\r\nEk\r\n\r\nİkinci\r\n', offset: heading.end });
    expect(removeBlock(original, text)).toEqual({ md: '# Başlık\r\n\r\n', previousEnd: 8 });
  });

  it.each([
    ['paragraph', 'Süt al\nEkmek al'],
    ['heading1', '# Süt al\nEkmek al'],
    ['heading2', '## Süt al\nEkmek al'],
    ['heading3', '### Süt al\nEkmek al'],
    ['bullet', '- Süt al\n- Ekmek al'],
    ['task', '- [ ] Süt al\n- [ ] Ekmek al'],
    ['quote', '> Süt al\n> Ekmek al'],
    ['code', '```\nSüt al\nEkmek al\n```'],
  ] satisfies [BlockStyle, string][])('converts source into %s preserving visible text', (kind, expected) => {
    expect(convertBlock('Süt al\nEkmek al\n\n', kind)).toBe(expected + '\n\n');
    expect(convertBlock(expected, 'paragraph')).toBe('Süt al\nEkmek al');
  });

  it.each([
    ['- Öğe', '- '], ['  * Öğe', '  * '], ['- [ ] Öğe', '- [ ] '], ['- [x] Öğe', '- [ ] '],
    ['1. Öğe', '2. '], ['3) Öğe', '4) '], ['- [ ] ', null], ['1. ', null], ['Metin', null],
  ])('continues %j only when it has list content', (line, marker) => {
    expect(continueListLine(line)).toBe(marker);
  });

  it('maps rendered words through headings, inline styles, wiki aliases and multi-line tasks', () => {
    expect(mapRenderedOffsetToSource('## Başlık', 'heading', 2)).toBe(5);
    expect(mapRenderedOffsetToSource('**Kalın** metin', 'paragraph', 2)).toBe(4);
    expect(mapRenderedOffsetToSource('[[Hedef|Kısa ad]]', 'paragraph', 2)).toBe(10);
    expect(mapRenderedOffsetToSource('- [x] İlk\n- [ ] Son', 'list', 4)).toBe(17);
    expect(mapRenderedOffsetToSource('```ts\n  const x = 1;\n```', 'code', 3)).toBe(9);
  });

  it('keeps mixed line endings outside edited textarea ranges', () => {
    expect(updateTextWithLineEndings('a\r\nb\nc\r\nd', 'a\nb\nc\nd')).toBe('a\r\nb\nc\r\nd');
    expect(updateTextWithLineEndings('a\r\nb\nc\r\nd', 'a\nb!\nextra\nc\nd')).toBe('a\r\nb!\r\nextra\nc\r\nd');
  });
  it('recognizes markers typed in an open editor before they have content', () => {
    expect(editableBlockKind('# ')).toBe('heading');
    expect(editableBlockKind('- [ ] ')).toBe('list');
    expect(editableBlockKind('3. ')).toBe('list');
    expect(editableBlockKind('```ts')).toBe('code');
    expect(editableBlockKind('')).toBe('paragraph');
  });

});
