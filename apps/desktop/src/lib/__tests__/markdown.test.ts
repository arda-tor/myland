import { describe, expect, it } from 'vitest';
import { renderSafeMarkdown } from '../utils/markdown.js';
import { extractOutline } from '../utils/vault.js';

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

    const outline = extractOutline(md);
    expect(html).toContain(`id="${outline[0].slug}"`);
    expect(html).toContain('data-wikilink="Mevcut Not" data-resolved="true">Kısa Ad</button>');
    expect(html).toContain('data-wikilink="Eksik Not" data-resolved="false">Eksik Not</button>');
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
});
