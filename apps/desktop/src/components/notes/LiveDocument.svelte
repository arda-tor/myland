<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import {
    blockContent, continueListLine, convertBlock, editableBlockKind, lineEnding, mapRenderedOffsetToSource, removeBlock, splitBlocks,
    sourceIndex, updateTextWithLineEndings, type BlockKind, type BlockStyle, type MdBlock,
  } from '../../lib/notes/blocks.js';
  import { applyFormat } from '../../lib/notes/markdownEdit.js';
  import { renderMarkdownBlock } from '../../lib/utils/markdown.js';
  import BlockEditor from './BlockEditor.svelte';

  interface Props {
    content: string;
    existingTitles: ReadonlySet<string>;
    readOnly: boolean;
    onChange: (value: string) => void;
    onChecklist: (line: number) => void;
    onWikiLink: (title: string) => void;
  }

  let { content, existingTitles, readOnly, onChange, onChecklist, onWikiLink }: Props = $props();
  type Active = { start: number; end: number; kind: BlockKind };
  let editing = $state<Active | null>(null);
  const active = $derived(readOnly ? null : editing);
  let editor = $state<BlockEditor>();
  let doc: HTMLElement;
  let copyTimer: ReturnType<typeof setTimeout>;
  let lastCopy: HTMLButtonElement | undefined;
  let moving = false;
  const before = $derived(splitBlocks(content.slice(0, active?.start)).filter((block) => block.kind !== 'blank'));
  const after = $derived(active ? blocksAfter(content, active.end) : []);
  const displayBlocks = $derived(active ? [...before, null, ...after] : before);
  if (untrack(() => !readOnly && !content.length)) editing = { start: 0, end: 0, kind: 'paragraph' };

  $effect(() => {
    if (readOnly) editing = null;
  });

  function blocksAfter(value: string, offset: number): MdBlock[] {
    const lineOffset = value.slice(0, offset).match(/\n/g)?.length ?? 0;
    return splitBlocks(value.slice(offset)).filter((block) => block.kind !== 'blank').map((block) => ({
      ...block, start: block.start + offset, end: block.end + offset, startLine: block.startLine + lineOffset,
    }));
  }

  async function activate(next: Active, caret?: number, end = caret) {
    if (readOnly) return;
    moving = true;
    editing = next;
    await tick();
    await editor?.focus(caret, end);
    moving = false;
  }

  function editBlock(block: MdBlock, caret?: number) {
    const body = blockContent(block.source);
    const normalized = caret === undefined ? undefined : body.slice(0, caret).replace(/\r\n/g, '\n').length;
    void activate({ start: block.start, end: block.start + body.length, kind: block.kind }, normalized);
  }

  export function focusFirst() {
    if (readOnly) return;
    const first = splitBlocks(content).find((block) => block.kind !== 'blank');
    if (first) editBlock(first, 0);
    else void activate({ start: content.length, end: content.length, kind: 'paragraph' }, 0);
  }

  function exit(restore = false) {
    if (moving) return;
    const offset = editing?.start;
    editing = null;
    if (restore) void tick().then(() => {
      const blocks = Array.from(doc.querySelectorAll<HTMLElement>('[data-edit-start]'));
      const target = blocks.find((block) => Number(block.dataset.editStart) === offset) ?? blocks.at(-1);
      (target ?? doc.querySelector<HTMLElement>('.start-writing'))?.focus({ preventScroll: true });
    });
  }

  function replaceActive(source: string) {
    if (!active) return;
    const current = active;
    const next = content.slice(0, current.start) + source + content.slice(current.end);
    editing = { ...current, end: current.start + source.length, kind: editableBlockKind(source) };
    if (next !== content) onChange(next);
  }

  function update(value: string) {
    if (!active) return;
    const source = content.slice(active.start, active.end);
    replaceActive(updateTextWithLineEndings(source, value, lineEnding(content)));
  }

  function convert(style: BlockStyle) {
    if (!active) return;
    const source = convertBlock(content.slice(active.start, active.end), style);
    const target = { start: active.start, end: active.start + source.length, kind: editableBlockKind(source) };
    const closeFence = style === 'code' ? source.lastIndexOf(lineEnding(source) + '```') : -1;
    replaceActive(source);
    void activate(target, closeFence < 0 ? undefined : source.slice(0, closeFence).replace(/\r\n/g, '\n').length);
  }

  function split(left: string, right: string, empty = false) {
    if (!active) return;
    const eol = lineEnding(content).repeat(2);
    const start = active.start + left.length + eol.length;
    replaceActive(left + eol + (empty && right ? eol : '') + right);
    void activate({ start, end: start + (empty ? 0 : right.length), kind: 'paragraph' }, 0);
  }

  function deleteEmpty() {
    if (!active) return;
    const tail = splitBlocks(content.slice(active.end))[0];
    const end = active.end + (tail?.kind === 'blank' ? tail.end : 0);
    const previous = before.at(-1);
    // Keep the existing separator if more blocks follow this one.
    const start = !after.length && previous ? previous.start + blockContent(previous.source).length : active.start;
    const { md } = removeBlock(content, {
      id: '', kind: 'blank', source: content.slice(start, end), start, end, startLine: 0,
    });
    if (md !== content) onChange(md);
    if (previous) editBlock(previous);
    else if (after[0]) void activate({ start: 0, end: blockContent(after[0].source).length, kind: after[0].kind }, 0);
    else void activate({ start: md.length, end: md.length, kind: 'paragraph' }, 0);
  }

  function key(event: KeyboardEvent, field: HTMLTextAreaElement) {
    if (!active || event.isComposing || event.key === 'Process') return;
    const { value, selectionStart: start, selectionEnd: end } = field;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      exit(true);
      return;
    }

    if ((event.ctrlKey || event.metaKey) && !event.altKey) {
      const key = event.key.toLowerCase();
      const wrapper = key === 'b' ? '**' : key === 'i' ? '*' : key === 'e' ? '`' : '';
      if (!wrapper) return;
      event.preventDefault();
      const result = applyFormat(value, start, end, key === 'b' ? 'bold' : key === 'i' ? 'italic' : 'code', true);
      update(result.value);
      void editor?.focus(result.selStart, result.selEnd);
      return;
    }

    if (event.key === 'Backspace' && !value.length) {
      event.preventDefault();
      deleteEmpty();
    } else if (event.key === 'ArrowUp' && !value.slice(0, start).includes('\n') && start === end && !event.shiftKey && before.length) {
      event.preventDefault();
      editBlock(before[before.length - 1]);
    } else if (event.key === 'ArrowDown' && !value.slice(end).includes('\n') && start === end && !event.shiftKey && after.length) {
      event.preventDefault();
      editBlock(after[0], 0);
    } else if (event.key === 'Enter' && !event.shiftKey && active.kind !== 'code') {
      event.preventDefault();
      const raw = content.slice(active.start, active.end);
      if (active.kind === 'list') {
        const lineStart = value.lastIndexOf('\n', start - 1) + 1;
        const lineEnd = value.indexOf('\n', end);
        const line = value.slice(lineStart, lineEnd < 0 ? undefined : lineEnd);
        const marker = continueListLine(line);
        if (marker) {
          update(value.slice(0, start) + '\n' + marker + value.slice(end));
          void editor?.focus(start + marker.length + 1);
        } else {
          const left = blockContent(raw.slice(0, sourceIndex(raw, lineStart)));
          const right = lineEnd < 0 ? '' : raw.slice(sourceIndex(raw, lineEnd + 1));
          split(left, right, true);
        }
      } else {
        split(raw.slice(0, sourceIndex(raw, start)), raw.slice(sourceIndex(raw, end)));
      }
    }
  }

  function caretAt(event: MouseEvent, element: HTMLElement, block: MdBlock): number | undefined {
    const caret = document.caretPositionFromPoint?.(event.clientX, event.clientY);
    const fallback = caret ? null : document.caretRangeFromPoint?.(event.clientX, event.clientY);
    const node = caret?.offsetNode ?? fallback?.startContainer;
    const offset = caret?.offset ?? fallback?.startOffset;
    if (!node || offset === undefined || !element.contains(node)) return undefined;
    const scope = element.querySelector(block.kind === 'code' ? 'code' : '.rendered');
    if (!scope?.contains(node)) return undefined;
    const range = document.createRange();
    range.selectNodeContents(scope);
    range.setEnd(node, offset);
    let renderedOffset = range.toString().length;
    if (block.kind === 'callout') {
      const label = element.querySelector('.md-callout__title')?.textContent?.length ?? 0;
      const title = /^>\s*\[!\w+\]\s+\S/.test(block.source);
      if (!title) renderedOffset = Math.max(0, renderedOffset - label);
    }
    return mapRenderedOffsetToSource(block.source, block.kind, renderedOffset);
  }

  async function clickBlock(event: MouseEvent, block: MdBlock) {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest('button');
    if (button?.hasAttribute('data-copy-code')) {
      const code = button.closest('.md-codeblock')?.querySelector('code');
      if (!code || !navigator.clipboard) return;
      try {
        await navigator.clipboard.writeText(code.textContent ?? '');
        if (lastCopy) lastCopy.textContent = 'Kopyala';
        clearTimeout(copyTimer);
        lastCopy = button;
        button.textContent = 'Kopyalandı';
        copyTimer = setTimeout(() => { button.textContent = 'Kopyala'; lastCopy = undefined; }, 1500);
      } catch {
        // Clipboard permission depends on the host webview.
      }
    } else if (button?.dataset.resolved === 'true' && button.dataset.wikilink) {
      onWikiLink(button.dataset.wikilink);
    } else if (event.target instanceof HTMLInputElement && event.target.dataset.taskLine !== undefined) {
      if (readOnly) return;
      const line = Number(event.target.dataset.taskLine);
      const hadFocus = document.activeElement === event.target;
      onChecklist(line);
      await tick();
      if (hadFocus) doc.querySelector<HTMLElement>(`[data-task-line="${line}"]`)?.focus({ preventScroll: true });
    } else if (!readOnly && !event.target.closest('button, a, input, label') &&
      !window.getSelection()?.toString()) {
      editBlock(block, caretAt(event, event.currentTarget as HTMLElement, block));
    }
  }

  onDestroy(() => clearTimeout(copyTimer));
</script>

<div class="doc" bind:this={doc} aria-label="Not belgesi">
  {#each displayBlocks as block (block?.start ?? 'editing')}
    {#if block}
      <div class="doc-block" data-kind={block.kind} role="presentation" class:editable={!readOnly}
        onclick={(event) => void clickBlock(event, block)}>
        {#if !readOnly}
          <button type="button" class="edit-block" data-edit-start={block.start} aria-label="Bloğu düzenle"
            onclick={() => editBlock(block, 0)}>Bloğu düzenle</button>
        {/if}
        <div class="rendered">{@html renderMarkdownBlock(block, { existingTitles, readOnly })}</div>
      </div>
    {:else if active}
      <BlockEditor bind:this={editor} source={content.slice(active.start, active.end)} kind={active.kind}
        onChange={update} onConvert={convert} onKey={key} onExit={exit} />
    {/if}
  {:else}
    {#if readOnly}<p class="empty-content">Bu not henüz boş.</p>
    {:else}<button type="button" class="start-writing" onclick={focusFirst}>Yazmaya başla…</button>{/if}
  {/each}
</div>

<style>
  .doc { display: grid; gap: .9em; min-width: 0; color: var(--ink); font-size: var(--t-lead); line-height: 1.75; overflow-wrap: anywhere; }
  .doc-block { position: relative; min-width: 0; border-radius: var(--r-sm); }
  .doc-block.editable { cursor: text; }
  .edit-block { position: absolute; z-index: 1; inset-block-start: 0; inset-inline-start: 0; min-height: var(--row-h);
    padding-inline: var(--s-3); border: 0; border-radius: var(--r-btn); background: var(--card-elevated);
    color: var(--ink); font: inherit; font-size: var(--t-small); opacity: 0; pointer-events: none; }
  .edit-block:focus-visible { opacity: 1; pointer-events: auto; }
  .doc-block :global(p) { margin: 0; }
  .doc-block :global(.md-heading) { line-height: 1.28; letter-spacing: -0.02em; margin: 0; font-weight: 650; }
  .doc-block :global(.md-heading--1) { font-size: var(--t-stat); }
  .doc-block :global(.md-heading--2) { font-size: var(--t-doc-h2); }
  .doc-block :global(.md-heading--3) { font-size: var(--t-doc-h3); }
  .doc-block + .doc-block[data-kind='heading'] { margin-block-start: var(--s-4); }
  .doc-block :global(.md-list) { padding-inline-start: 1.4em; margin: 0; }
  .doc-block :global(.md-list li::marker) { color: var(--muted); }
  .doc-block :global(.md-task-item) { list-style: none; margin-inline-start: -1.4em; }
  .doc-block :global(.md-task-label) { display: flex; align-items: baseline; gap: var(--s-3); min-height: var(--row-h); padding-block: var(--s-1); cursor: pointer; }
  .doc-block :global(.md-task-checkbox) { appearance: none; width: 1em; height: 1em; flex: none; border: 1px solid var(--line-strong);
    border-radius: var(--r-sm); font: inherit; vertical-align: middle; display: inline-grid; place-items: center; cursor: inherit; }
  .doc-block :global(.md-task-checkbox:checked) { background: var(--action); border-color: var(--action); color: var(--action-ink); }
  .doc-block :global(.md-task-checkbox:checked::after) { content: '✓'; font-size: var(--t-label); line-height: 1; font-weight: 700; }
  .doc-block :global(.md-task-item--done span) { color: var(--muted); }
  .doc-block :global(.md-codeblock) { background: var(--surface); border-radius: var(--r-md); border: 1px solid var(--line); }
  .doc-block :global(.md-codeblock__head) { display: flex; align-items: center; justify-content: space-between; gap: var(--s-2);
    padding-inline: var(--s-4); min-height: var(--row-h); color: var(--muted); font-size: var(--t-label); border-bottom: 1px solid var(--line); }
  .doc-block :global(pre) { overflow-x: auto; margin: 0; padding: var(--s-4); }
  .doc-block :global(code) { font-family: var(--font-mono); font-size: var(--t-code); }
  .doc-block :global(.md-copy-btn), .doc-block :global(.md-wikilink) {
    border: 0; border-radius: var(--r-btn); min-height: var(--btn-h); background: transparent; color: var(--action-soft-ink);
    font: inherit; cursor: pointer; }
  .doc-block :global(.md-wikilink) { display: inline; padding: 0; text-align: inherit; text-decoration: underline; text-underline-offset: 3px; overflow-wrap: anywhere; }
  .doc-block :global(.md-wikilink--missing) { color: var(--muted); cursor: default; }
  .doc-block :global(.md-copy-btn) { padding-inline: var(--s-2); opacity: 0; }
  .doc-block :global(.md-codeblock:hover .md-copy-btn), .doc-block :global(.md-copy-btn:focus-visible) { opacity: 1; }
  .doc-block :global(.md-copy-btn:hover) { background: var(--hover-bg); }
  .doc-block :global(.md-tag) { color: var(--muted); }
  .doc-block :global(.md-callout), .doc-block :global(.md-quote) {
    margin: 0; padding: var(--s-3) var(--s-4); border-inline-start: 3px solid var(--line-strong); }
  .doc-block :global(.md-quote) { color: var(--muted); }
  .doc-block :global(.md-callout) { border-radius: 0 var(--r-md) var(--r-md) 0; background: var(--action-soft); border-color: var(--action); }
  .doc-block :global(.md-callout--tip) { background: var(--status-success-bg); border-color: var(--status-success); }
  .doc-block :global(.md-callout--important), .doc-block :global(.md-callout--warning) {
    background: var(--status-warning-bg); border-color: var(--status-warning); }
  .doc-block :global(.md-callout__title) { margin-bottom: var(--s-1); font-size: var(--t-small); font-weight: 650; }
  .doc-block :global(.md-table-wrap) { overflow-x: auto; }
  .doc-block :global(.md-table) { width: 100%; border-collapse: collapse; }
  .doc-block :global(.md-table th), .doc-block :global(.md-table td) { border-bottom: 1px solid var(--line); padding: var(--s-2); text-align: start; overflow-wrap: normal; }
  .doc-block :global(.md-table th) { color: var(--muted); font-weight: 650; font-size: var(--t-small); }
  .empty-content, .start-writing { color: var(--muted); }
  .start-writing { border: 0; border-radius: var(--r-btn); background: transparent; font: inherit; cursor: text; min-height: var(--row-h); text-align: start; padding: 0; }
  @media (hover: none) { .doc-block :global(.md-copy-btn) { opacity: 1; } }
</style>
