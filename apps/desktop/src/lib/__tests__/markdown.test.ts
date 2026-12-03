import { describe, expect, it } from 'vitest';
import { splitBlocks } from '../notes/blocks.js';
import { renderMarkdownBlock, renderSafeMarkdown } from '../utils/markdown.js';

describe('XSS-safe Obsidian Markdown renderer', () => {
  it('escapes malicious HTML/script payloads before formatting', () => {
    const html = renderSafeMarkdown(
      '# <script>alert("xss")</script>\n\n<img src=x onerror=alert(1)> **güvenli**'
    );
    expect(html).not.toContain('<script>');
    expect(html).not.toContain('<img ');
    expect(html).toContain('&lt;script&gt;');
    expect(html).toContain('<strong>güvenli</strong>');
  });

  it('resolves a literal title containing an ampersand and escapes its markup', () => {
    const html = renderSafeMarkdown('[[Tasarım & Kod|<b>bağlantı</b>]]', {
      existingTitles: new Set(['tasarım & kod']),
    });
    expect(html).toContain('data-wikilink="Tasarım &amp; Kod" data-resolved="true"');
    expect(html).toContain('&lt;b&gt;bağlantı&lt;/b&gt;');
    expect(html).not.toContain('<b>');
  });

  it('renders ordered items with their starting number', () => {
    expect(renderSafeMarkdown('3. Üçüncü\n4. Dördüncü')).toBe(
      '<ol class="md-list" start="3"><li>Üçüncü</li><li>Dördüncü</li></ol>',
    );
  });

  it('renders wiki-links (resolved vs missing), checklists, callouts, tables, and code blocks', () => {
    const md = [
      '# Özet Başlık',
      '',
      '> [!TIP] İpucu Başlığı',
      '> Bkz. [[Mevcut Not|Kısa Ad]] ve [[Eksik Not]] #etiket',
      '',
      '- [ ] Açık görev',
      '- [x] Biten görev',
      '',
      '| Ad | Değer |',
      '| --- | --- |',
      '| A | 1 |',
      '',
      '```bash',
      'echo "<b>test</b>"',
      '```',
    ].join('\n');

    const existing = new Set(['mevcut not']);
    const html = renderSafeMarkdown(md, { existingTitles: existing, readOnly: false });

    expect(html).toContain('id="h-ozet-baslik"');
    expect(html).toContain('data-wikilink="Mevcut Not" data-resolved="true">Kısa Ad</button>');
    expect(html).toContain('data-wikilink="Eksik Not" data-resolved="false" disabled>Eksik Not</button>');
    expect(html).toContain('class="md-tag">#etiket</span>');
    expect(html).toContain('data-task-line="5"');
    expect(html).toContain('data-task-line="6" checked');
    expect(html).toContain('class="md-callout md-callout--tip"');
    expect(html).toContain('<table class="md-table">');
    expect(html).toContain('data-copy-code="true"');
    expect(html).toContain('&lt;b&gt;test&lt;/b&gt;');

    const readOnlyHtml = renderSafeMarkdown('- [ ] Salt okunur madde', { readOnly: true });
    expect(readOnlyHtml).toContain('disabled');
  });
  it('renders an individual block safely with absolute checklist line numbers', () => {
    const [, block] = splitBlocks('# Başlık\r\n\r\n- [ ] <img src=x>\r\n- [x] İkinci');
    const html = renderMarkdownBlock(block, { readOnly: true });
    expect(html).toContain('data-task-line="2" disabled');
    expect(html).toContain('data-task-line="3" checked disabled');
    expect(html).toContain('&lt;img src=x&gt;');
    expect(html).not.toContain('<img');
  });

});
