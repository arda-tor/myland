import { slugifyHeading } from './vault.js';

export interface MarkdownRenderOptions {
  /** Set of lowercase Turkish note titles that currently exist in the vault. */
  existingTitles?: ReadonlySet<string>;
  /** When true, checklist checkboxes render disabled (offline read-only mode). */
  readOnly?: boolean;
}

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function renderInline(rawLine: string, existingTitles?: ReadonlySet<string>): string {
  // STRICT XSS SAFETY: Always escape raw HTML BEFORE applying any Markdown replacements.
  let out = escapeHtml(rawLine);

  // Inline code first so formatting inside backticks stays intact
  const codeSpans: string[] = [];
  out = out.replace(/`([^`]+)`/g, (_match, code: string) => {
    const idx = codeSpans.length;
    codeSpans.push(`<code>${code}</code>`);
    return `\u0000CODE${idx}\u0000`;
  });

  // Wiki-links: [[Target]] or [[Target|Alias]]
  out = out.replace(
    /\[\[([^\]|]+?)(?:\|([^\]]+?))?\]\]/g,
    (_match, rawTarget: string, rawAlias?: string) => {
      const target = rawTarget.trim();
      const label = (rawAlias ?? rawTarget).trim();
      const resolved = existingTitles
        ? existingTitles.has(target.toLocaleLowerCase('tr-TR'))
        : true;
      const cls = resolved ? 'md-wikilink md-wikilink--resolved' : 'md-wikilink md-wikilink--missing';
      return `<button type="button" class="${cls}" data-wikilink="${target}" data-resolved="${resolved ? 'true' : 'false'}">${label}</button>`;
    }
  );

  // Bold & italic
  out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  out = out.replace(/\*([^*]+)\*/g, '<em>$1</em>');

  // Inline #tags (preceded by start of line or whitespace)
  out = out.replace(/(^|[\s(])#([a-zA-Z0-9çğıöşüÇĞİÖŞÜ_-]{1,36})/g, '$1<span class="md-tag">#$2</span>');

  // Restore inline code spans
  out = out.replace(/\u0000CODE(\d+)\u0000/g, (_match, idxStr: string) => {
    return codeSpans[Number.parseInt(idxStr, 10)] ?? '';
  });

  return out;
}

const CALLOUT_LABELS: Record<string, { label: string; kind: string }> = {
  NOTE: { label: 'Not', kind: 'note' },
  TIP: { label: 'İpucu', kind: 'tip' },
  WARNING: { label: 'Uyarı', kind: 'warning' },
  IMPORTANT: { label: 'Önemli', kind: 'important' },
};

function isTableSeparator(line: string): boolean {
  const trimmed = line.trim();
  if (!trimmed.includes('|')) return false;
  const cells = trimmed
    .replace(/^\|/, '')
    .replace(/\|$/, '')
    .split('|')
    .map((c) => c.trim());
  return cells.length >= 2 && cells.every((c) => /^:?-{3,}:?$/.test(c));
}

function splitTableRow(line: string): string[] {
  return line
    .trim()
    .replace(/^\|/, '')
    .replace(/\|$/, '')
    .split('|')
    .map((cell) => cell.trim());
}

/**
 * Renders strictly XSS-safe HTML supporting Obsidian wiki-links, interactive checklists,
 * callouts (`> [!NOTE|TIP|WARNING|IMPORTANT]`), Markdown tables, fenced code blocks with
 * language badge + copy button, inline `#tag` chips, and deterministic heading anchor IDs.
 */
export function renderSafeMarkdown(markdown: string, options: MarkdownRenderOptions = {}): string {
  const lines = markdown.split(/\r?\n/);
  const blocks: string[] = [];
  const slugCounts = new Map<string, number>();
  const existingTitles = options.existingTitles;
  const disabledAttr = options.readOnly ? ' disabled' : '';

  let i = 0;
  while (i < lines.length) {
    const rawLine = lines[i];
    const trimmed = rawLine.trim();

    if (trimmed.length === 0) {
      i += 1;
      continue;
    }

    // 1. Fenced code block ```lang
    if (trimmed.startsWith('```')) {
      const langRaw = trimmed.slice(3).trim();
      const lang = escapeHtml(langRaw || 'metin');
      const codeLines: string[] = [];
      i += 1;
      while (i < lines.length && !lines[i].trim().startsWith('```')) {
        codeLines.push(lines[i]);
        i += 1;
      }
      if (i < lines.length) i += 1; // skip closing fence
      const escapedCode = escapeHtml(codeLines.join('\n'));
      blocks.push(
        `<div class="md-codeblock"><div class="md-codeblock__head"><span class="md-codeblock__lang">${lang}</span><button type="button" class="md-copy-btn" data-copy-code="true">Kopyala</button></div><pre><code>${escapedCode}</code></pre></div>`
      );
      continue;
    }

    // 2. Headings (#, ##, ###) with deterministic slugs matching extractOutline
    const headingMatch = /^(#{1,3})\s+(.+)$/.exec(trimmed);
    if (headingMatch) {
      const level = headingMatch[1].length;
      const textRaw = headingMatch[2].trim();
      const baseSlug = slugifyHeading(textRaw);
      const seen = slugCounts.get(baseSlug) ?? 0;
      slugCounts.set(baseSlug, seen + 1);
      const id = seen === 0 ? `h-${baseSlug}` : `h-${baseSlug}-${seen + 1}`;
      const tag = level === 1 ? 'h2' : level === 2 ? 'h3' : 'h4';
      blocks.push(`<${tag} id="${id}" class="md-heading md-heading--${level}">${renderInline(textRaw, existingTitles)}</${tag}>`);
      i += 1;
      continue;
    }

    // 3. Callouts or Blockquotes (`> [!TIP] ...`)
    if (trimmed.startsWith('>')) {
      const calloutMatch = /^>\s*\[!(NOTE|TIP|WARNING|IMPORTANT)\](?:\s+(.*))?$/i.exec(trimmed);
      if (calloutMatch) {
        const key = calloutMatch[1].toUpperCase();
        const meta = CALLOUT_LABELS[key] ?? CALLOUT_LABELS.NOTE;
        const customTitle = calloutMatch[2]?.trim();
        const titleHtml = escapeHtml(customTitle || meta.label);
        const bodyLines: string[] = [];
        i += 1;
        while (i < lines.length && lines[i].trim().startsWith('>')) {
          bodyLines.push(lines[i].trim().replace(/^>\s?/, ''));
          i += 1;
        }
        const bodyHtml = bodyLines
          .filter((l) => l.length > 0)
          .map((l) => `<p>${renderInline(l, existingTitles)}</p>`)
          .join('');
        blocks.push(
          `<aside class="md-callout md-callout--${meta.kind}"><p class="md-callout__title">${titleHtml}</p><div class="md-callout__body">${bodyHtml}</div></aside>`
        );
        continue;
      }

      const quoteLines: string[] = [];
      while (i < lines.length && lines[i].trim().startsWith('>')) {
        quoteLines.push(lines[i].trim().replace(/^>\s?/, ''));
        i += 1;
      }
      blocks.push(
        `<blockquote class="md-quote">${quoteLines.map((l) => `<p>${renderInline(l, existingTitles)}</p>`).join('')}</blockquote>`
      );
      continue;
    }

    // 4. Markdown table (header + separator + body rows)
    if (trimmed.includes('|') && i + 1 < lines.length && isTableSeparator(lines[i + 1])) {
      const headerCells = splitTableRow(rawLine);
      i += 2; // skip header and separator
      const bodyRows: string[][] = [];
      while (i < lines.length && lines[i].trim().includes('|') && lines[i].trim().length > 0) {
        bodyRows.push(splitTableRow(lines[i]));
        i += 1;
      }
      const thead = `<thead><tr>${headerCells.map((c) => `<th>${renderInline(c, existingTitles)}</th>`).join('')}</tr></thead>`;
      const tbody = `<tbody>${bodyRows.map((row) => `<tr>${row.map((c) => `<td>${renderInline(c, existingTitles)}</td>`).join('')}</tr>`).join('')}</tbody>`;
      blocks.push(`<div class="md-table-wrap"><table class="md-table">${thead}${tbody}</table></div>`);
      continue;
    }

    // 5. Interactive checklist or bullet list
    if (/^[-*]\s+/.test(trimmed)) {
      const items: string[] = [];
      while (i < lines.length && /^[-*]\s+/.test(lines[i].trim())) {
        const lineText = lines[i].trim();
        const taskMatch = /^[-*]\s+\[([ xX])\]\s+(.*)$/.exec(lineText);
        if (taskMatch) {
          const checked = taskMatch[1].toLowerCase() === 'x';
          const checkedAttr = checked ? ' checked' : '';
          const textHtml = renderInline(taskMatch[2], existingTitles);
          items.push(
            `<li class="md-task-item ${checked ? 'md-task-item--done' : ''}"><label class="md-task-label"><input type="checkbox" class="md-task-checkbox" data-task-line="${i}"${checkedAttr}${disabledAttr} /><span>${textHtml}</span></label></li>`
          );
        } else {
          items.push(`<li>${renderInline(lineText.slice(2), existingTitles)}</li>`);
        }
        i += 1;
      }
      blocks.push(`<ul class="md-list">${items.join('')}</ul>`);
      continue;
    }

    // 6. Standard paragraph
    blocks.push(`<p>${renderInline(trimmed, existingTitles)}</p>`);
    i += 1;
  }

  return blocks.join('\n');
}
