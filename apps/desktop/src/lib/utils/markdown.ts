function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function renderInline(line: string): string {
  let out = escapeHtml(line);
  out = out.replace(/`([^`]+)`/g, '<code>$1</code>');
  out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  out = out.replace(/\*([^*]+)\*/g, '<em>$1</em>');
  return out;
}

/**
 * Renders safe, escaped HTML for basic Markdown headings, lists, code, and paragraphs.
 */
export function renderSafeMarkdown(markdown: string): string {
  const lines = markdown.split(/\r?\n/);
  const blocks: string[] = [];
  let inList = false;

  const closeList = () => {
    if (inList) {
      blocks.push('</ul>');
      inList = false;
    }
  };

  for (const rawLine of lines) {
    const trimmed = rawLine.trim();
    if (trimmed.length === 0) {
      closeList();
      continue;
    }

    if (trimmed.startsWith('### ')) {
      closeList();
      blocks.push(`<h4>${renderInline(trimmed.slice(4))}</h4>`);
    } else if (trimmed.startsWith('## ')) {
      closeList();
      blocks.push(`<h3>${renderInline(trimmed.slice(3))}</h3>`);
    } else if (trimmed.startsWith('# ')) {
      closeList();
      blocks.push(`<h2>${renderInline(trimmed.slice(2))}</h2>`);
    } else if (trimmed.startsWith('- ') || trimmed.startsWith('* ')) {
      if (!inList) {
        blocks.push('<ul>');
        inList = true;
      }
      blocks.push(`<li>${renderInline(trimmed.slice(2))}</li>`);
    } else {
      closeList();
      blocks.push(`<p>${renderInline(trimmed)}</p>`);
    }
  }

  closeList();
  return blocks.join('\n');
}
