import { bulletPattern, calloutPattern, headingPattern, isTableSeparator, orderedPattern, type MdBlock } from '../notes/blocks.js';
import { slugifyHeading } from '../notes/noteText.js';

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
  // Protect code and wiki links before applying formatting to the surrounding text.
  // Escape every raw fragment, including text and attribute values inside these tokens.
  const protectedSpans: string[] = [];
  let out = '';
  let offset = 0;
  const tokens = /`([^`]+)`|\[\[([^\]|]+?)(?:\|([^\]]+?))?\]\]/g;
  for (const match of rawLine.matchAll(tokens)) {
    const [source, code, rawTarget, alias] = match;
    out += escapeHtml(rawLine.slice(offset, match.index)).replace(/\u0000/g, '');
    offset = match.index + source.length;
    out += `\u0000SPAN${protectedSpans.length}\u0000`;
    if (code !== undefined) {
      protectedSpans.push(`<code>${escapeHtml(code)}</code>`);
      continue;
    }

    const target = rawTarget.trim();
    const label = escapeHtml((alias ?? rawTarget).trim());
    const resolved = existingTitles?.has(target.toLocaleLowerCase('tr-TR')) ?? true;
    const cls = resolved ? 'md-wikilink md-wikilink--resolved' : 'md-wikilink md-wikilink--missing';
    protectedSpans.push(
      `<button type="button" class="${cls}" data-wikilink="${escapeHtml(target)}" data-resolved="${resolved}"${resolved ? '' : ' disabled'}>${label}</button>`
    );
  }
  out += escapeHtml(rawLine.slice(offset)).replace(/\u0000/g, '');
  out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  out = out.replace(/\*([^*]+)\*/g, '<em>$1</em>');
  out = out.replace(/(^|[\s(])#([a-zA-Z0-9çğıöşüÇĞİÖŞÜ_-]{1,36})/g, '$1<span class="md-tag">#$2</span>');
  out = out.replace(/\u0000SPAN(\d+)\u0000/g, (_, index: string) => protectedSpans[Number(index)] ?? '');

  return out;
}

const CALLOUT_LABELS: Record<string, { label: string; kind: string }> = {
  NOTE: { label: 'Not', kind: 'note' },
  TIP: { label: 'İpucu', kind: 'tip' },
  WARNING: { label: 'Uyarı', kind: 'warning' },
  IMPORTANT: { label: 'Önemli', kind: 'important' },
};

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
export function renderSafeMarkdown(markdown: string, options: MarkdownRenderOptions = {}, lineOffset = 0): string {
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

    // 2. Headings (#, ##, ###) with deterministic slugs
    const headingMatch = headingPattern.exec(trimmed);
    if (headingMatch) {
      const level = headingMatch[1].length;
      const textRaw = headingMatch[2].trim();
      const baseSlug = slugifyHeading(textRaw);
      const seen = slugCounts.get(baseSlug) ?? 0;
      slugCounts.set(baseSlug, seen + 1);
      const id = lineOffset ? `h-${baseSlug}-line-${i + lineOffset}` : seen === 0 ? `h-${baseSlug}` : `h-${baseSlug}-${seen + 1}`;
      const tag = level === 1 ? 'h2' : level === 2 ? 'h3' : 'h4';
      blocks.push(`<${tag} id="${id}" class="md-heading md-heading--${level}">${renderInline(textRaw, existingTitles)}</${tag}>`);
      i += 1;
      continue;
    }

    // 3. Callouts or Blockquotes (`> [!TIP] ...`)
    if (trimmed.startsWith('>')) {
      const calloutMatch = calloutPattern.exec(trimmed);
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
    if (bulletPattern.test(trimmed)) {
      const items: string[] = [];
      while (i < lines.length && bulletPattern.test(lines[i].trim())) {
        const lineText = lines[i].trim();
        const taskMatch = /^[-*]\s+\[([ xX])\]\s+(.*)$/.exec(lineText);
        if (taskMatch) {
          const checked = taskMatch[1].toLowerCase() === 'x';
          const checkedAttr = checked ? ' checked' : '';
          const textHtml = renderInline(taskMatch[2], existingTitles);
          items.push(
            `<li class="md-task-item ${checked ? 'md-task-item--done' : ''}"><label class="md-task-label"><input type="checkbox" class="md-task-checkbox" data-task-line="${i + lineOffset}"${checkedAttr}${disabledAttr} /><span>${textHtml}</span></label></li>`
          );
        } else {
          items.push(`<li>${renderInline(lineText.replace(bulletPattern, ''), existingTitles)}</li>`);
        }
        i += 1;
      }
      blocks.push(`<ul class="md-list">${items.join('')}</ul>`);
      continue;
    }

    const firstItem = orderedPattern.exec(trimmed);
    if (firstItem) {
      const items: string[] = [];
      const start = Number.parseInt(trimmed, 10);
      let item: RegExpExecArray | null = firstItem;
      while (item) {
        items.push(`<li>${renderInline(item[1], existingTitles)}</li>`);
        i += 1;
        item = i < lines.length ? orderedPattern.exec(lines[i].trim()) : null;
      }
      blocks.push(`<ol class="md-list" start="${start}">${items.join('')}</ol>`);
      continue;
    }

    // 6. Standard paragraph
    blocks.push(`<p>${renderInline(trimmed, existingTitles)}</p>`);
    i += 1;
  }

  return blocks.join('\n');
}

export function renderMarkdownBlock(
  block: MdBlock,
  { lineOffset = block.startLine, ...options }: MarkdownRenderOptions & { lineOffset?: number } = {},
): string {
  return renderSafeMarkdown(block.source, options, lineOffset);
}
