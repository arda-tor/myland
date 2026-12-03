<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import type { Note } from '../../lib/api/client.js';
  import type { SaveStatus } from '../../lib/notes/autosave.js';
  import type { NoteDraft } from '../../lib/notes/draft.js';
  import { applyFormat, type FormatKind } from '../../lib/notes/markdownEdit.js';
  import { UNTITLED_NOTE_TITLE } from '../../lib/notes/noteText.js';
  import { renderSafeMarkdown } from '../../lib/utils/markdown.js';
  import NoteFormatStrip from './NoteFormatStrip.svelte';
  import NoteMetaRow from './NoteMetaRow.svelte';
  import NoteMoreMenu from './NoteMoreMenu.svelte';

  interface Props {
    note: Note;
    draft: NoteDraft;
    folders: string[];
    existingTitles: ReadonlySet<string>;
    mode: 'write' | 'read';
    readOnly: boolean;
    busy: boolean;
    narrow: boolean;
    listHidden: boolean;
    formatStrip: boolean;
    status: SaveStatus;
    saveError?: string;
    onMode: (mode: 'write' | 'read') => void;
    onToggleList: () => void;
    onToggleFormat: () => void;
    onPin: () => void;
    onInfo: () => void;
    onDelete: () => void;
    onRetry: () => void;
    onChange: (patch: Partial<NoteDraft>) => void;
    onChecklist: (line: number) => void;
    onWikiLink: (title: string) => void;
  }

  let { note, draft, folders, existingTitles, mode, readOnly, busy, narrow, listHidden, formatStrip,
    status, saveError, onMode, onToggleList, onToggleFormat, onPin, onInfo, onDelete, onRetry,
    onChange, onChecklist, onWikiLink }: Props = $props();

  let titleInput = $state<HTMLInputElement>();
  let editor = $state<HTMLTextAreaElement>();
  let prose = $state<HTMLElement>();
  let metadata: NoteMetaRow;
  let copyTimer: ReturnType<typeof setTimeout>;
  let lastCopy: HTMLButtonElement | undefined;

  const canEdit = $derived(!readOnly && !busy);
  const writing = $derived(mode === 'write' && !readOnly);
  const statusLabel = $derived.by(() => {
    if (status === 'error' || status === 'readonly') return 'Kaydedilemedi';
    if (readOnly) return status === 'pending' || status === 'saving' ? 'Kaydedilemedi' : 'Salt okunur';
    if (status === 'pending' || status === 'saving') return 'Kaydediliyor…';
    return 'Kaydedildi';
  });
  const html = $derived(writing ? '' : renderSafeMarkdown(draft.content, { existingTitles, readOnly: !canEdit }));

  export function focusTitle() { titleInput?.focus(); }
  export function focusListToggle() { listToggle?.focus(); }
  let listToggle: HTMLButtonElement | undefined;

  async function format(kind: FormatKind) {
    if (!editor || !canEdit) return;
    const result = applyFormat(draft.content, editor.selectionStart, editor.selectionEnd, kind);
    onChange({ content: result.value });
    await tick();
    editor?.focus();
    editor?.setSelectionRange(result.selStart, result.selEnd);
  }

  async function copy(button: HTMLButtonElement) {
    const code = button.closest('.md-codeblock')?.querySelector('code');
    if (!code || !navigator.clipboard) return;
    try {
      await navigator.clipboard.writeText(code.textContent ?? '');
      clearTimeout(copyTimer);
      if (lastCopy) lastCopy.textContent = 'Kopyala';
      lastCopy = button;
      button.textContent = 'Kopyalandı';
      copyTimer = setTimeout(() => {
        button.textContent = 'Kopyala';
        lastCopy = undefined;
      }, 1500);
    } catch {
      // Clipboard access may be unavailable in the host webview.
    }
  }

  async function activatePreview(event: MouseEvent) {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest('button');
    if (button?.hasAttribute('data-copy-code')) {
      void copy(button);
    } else if (button?.dataset.resolved === 'true' && button.dataset.wikilink) {
      onWikiLink(button.dataset.wikilink);
    } else if (canEdit && event.target instanceof HTMLInputElement && event.target.dataset.taskLine) {
      const line = Number(event.target.dataset.taskLine);
      const hadFocus = document.activeElement === event.target;
      onChecklist(line);
      await tick();
      if (hadFocus) prose?.querySelector<HTMLElement>(`[data-task-line="${line}"]`)?.focus({ preventScroll: true });
    }
  }

  onDestroy(() => clearTimeout(copyTimer));
</script>

<section class="canvas" aria-label="Not tuvali">
  <header class="action-strip">
    <button type="button" class="list-toggle" bind:this={listToggle}
      aria-label={narrow ? 'Notlar' : listHidden ? 'Listeyi göster' : 'Listeyi gizle'}
      aria-pressed={narrow ? undefined : listHidden} onclick={onToggleList}>
      {#if narrow}
        <span class="list-mark" aria-hidden="true">←</span>
      {:else}
        <ServiceIcon name={listHidden ? 'panel-left-open' : 'panel-left-close'} size={18} />
      {/if}
      {#if narrow}<span>Notlar</span>{/if}
    </button>
    <div role="status" aria-live="polite" class="status" title={saveError}
      class:failed={statusLabel === 'Kaydedilemedi'}>
      {statusLabel}
    </div>
    {#if !readOnly && statusLabel === 'Kaydedilemedi'}
      <button type="button" class="retry" onclick={onRetry}>Tekrar dene</button>
    {/if}
    <div class="tools">
      <div class="modes" role="group" aria-label="Not görünümü">
        <button type="button" aria-pressed={writing} disabled={readOnly} onclick={() => onMode('write')}>Yaz</button>
        <button type="button" aria-pressed={!writing} onclick={() => onMode('read')}>Oku</button>
      </div>
      <button type="button" aria-label="Sabitle" aria-pressed={note.pinned}
        disabled={!canEdit} onclick={onPin}><ServiceIcon name="pin" size={18} /></button>
      {#if writing}
        <button type="button" aria-label="Biçimlendirme" aria-pressed={formatStrip} onclick={onToggleFormat}>Aa</button>
      {/if}
      <NoteMoreMenu readOnly={!canEdit} onFolder={() => metadata.focusFolder()} onTags={() => metadata.focusTags()}
        {onInfo} {onDelete} />
    </div>
  </header>

  <div class="page">
    {#if writing}
      <input class="title" bind:this={titleInput} aria-label="Not başlığı" placeholder={UNTITLED_NOTE_TITLE}
        value={draft.title} maxlength="200" disabled={!canEdit}
        oninput={(event) => onChange({ title: event.currentTarget.value })}
        onkeydown={(event) => {
          if (event.key === 'Enter' && !event.isComposing) {
            event.preventDefault();
            editor?.focus();
          }
        }} />
    {:else}
      <h1 class="title">{draft.title.trim() || UNTITLED_NOTE_TITLE}</h1>
    {/if}
    <NoteMetaRow bind:this={metadata} {draft} {folders} updated={note.updated_at} readOnly={!canEdit} {onChange} />

    <div class="body">
      {#if writing}
        {#if formatStrip}<NoteFormatStrip onFormat={(kind) => void format(kind)} />{/if}
        <div class="editor-sizing">
          <div class="editor-mirror" aria-hidden="true">{draft.content}{'\n '}</div>
          <textarea bind:this={editor} aria-label="Not içeriği" placeholder="Yazmaya başlayın…"
            value={draft.content} maxlength="200000" disabled={!canEdit}
            oninput={(event) => onChange({ content: event.currentTarget.value })}
            onkeydown={(event) => {
              if ((!event.ctrlKey && !event.metaKey) || event.altKey || event.isComposing) return;
              const key = event.key.toLowerCase();
              if (key !== 'b' && key !== 'i') return;
              event.preventDefault();
              void format(key === 'b' ? 'bold' : 'italic');
            }}></textarea>
        </div>
      {:else}
        <div class="note-prose" role="presentation" bind:this={prose} onclick={activatePreview}>
          {@html html}
          {#if !draft.content.trim()}<p class="empty-content">Bu not henüz boş.</p>{/if}
        </div>
      {/if}
    </div>
  </div>
</section>

<style>
  .canvas { min-width: 0; height: 100%; overflow: auto; background: var(--bg); }
  .action-strip {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0 var(--s-2);
    padding: var(--s-2) var(--s-4);
    border-bottom: 1px solid var(--line);
    position: sticky;
    inset-block-start: 0;
    z-index: 1;
    background: var(--bg);
  }
  .tools, .modes, .list-toggle { display: flex; align-items: center; }
  .tools { margin-inline-start: auto; }
  .modes { margin-inline-end: var(--s-2); }
  .action-strip button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s-1);
    min-height: var(--btn-h);
    min-width: var(--btn-h);
    border: 0;
    border-radius: var(--r-btn);
    background: transparent;
    color: var(--ink);
    cursor: pointer;
    font: inherit;
    font-size: var(--t-small);
    transition: background-color var(--m-in) var(--ease);
  }
  .action-strip button:hover:not(:disabled) { background: var(--hover-bg); }
  .action-strip button[aria-pressed='true'] { background: var(--active-bg); }
  .action-strip button:disabled { color: var(--muted); cursor: default; }
  .list-mark { font-size: var(--t-h3); }
  .status { color: var(--muted); font-size: var(--t-label); font-variant-numeric: tabular-nums; }
  .status.failed { color: var(--status-danger-ink); }
  .retry { text-decoration: underline; }
  .page {
    box-sizing: content-box;
    max-width: 70ch;
    margin-inline: auto;
    padding: var(--s-7) clamp(var(--s-4), 4vw, var(--s-8)) var(--s-8);
  }
  .title {
    display: block;
    box-sizing: border-box;
    width: 100%;
    margin: 0 0 var(--s-2);
    padding: 0;
    min-height: var(--row-h);
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--ink);
    font-family: var(--font-display);
    font-size: var(--t-h1);
    font-weight: 650;
    line-height: var(--lh-tight);
    letter-spacing: -0.035em;
    overflow-wrap: anywhere;
  }
  .body { margin-top: var(--s-5); min-width: 0; line-height: 1.7; font-size: var(--t-body); }
  .editor-sizing { display: grid; min-width: 0; min-height: 14rem; }
  textarea, .editor-mirror {
    grid-area: 1 / 1;
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--ink);
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  textarea { resize: none; overflow: hidden; border-radius: var(--r-sm); }
  textarea::placeholder, input::placeholder, .empty-content { color: var(--muted); opacity: 1; }
  .editor-mirror { visibility: hidden; }
  .note-prose { overflow-wrap: anywhere; }
  .note-prose :global(p) { margin-block: 0 var(--s-4); }
  .note-prose :global(.md-heading) { line-height: var(--lh-tight); margin-block: var(--s-5) var(--s-3); }
  .note-prose :global(.md-heading--1) { font-size: var(--t-h2); }
  .note-prose :global(.md-heading--2) { font-size: var(--t-h3); }
  .note-prose :global(.md-heading--3) { font-size: var(--t-lead); }
  .note-prose :global(.md-heading:first-child) { margin-top: 0; }
  .note-prose :global(.md-list) { padding-inline-start: var(--s-5); margin-block: 0 var(--s-4); }
  .note-prose :global(.md-task-item) { list-style: none; margin-inline-start: calc(-1 * var(--s-5)); }
  .note-prose :global(.md-task-label) { display: flex; gap: var(--s-2); align-items: center; min-height: var(--row-h); }
  .note-prose :global(.md-task-checkbox) { accent-color: var(--action); }
  .note-prose :global(.md-task-item--done span) { color: var(--muted); text-decoration: line-through; }
  .note-prose :global(.md-codeblock) {
    background: var(--surface);
    border-radius: var(--r-md);
    margin-block: var(--s-4);
  }
  .note-prose :global(.md-codeblock__head) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-inline: var(--s-4);
    color: var(--muted);
    font-size: var(--t-label);
    border-bottom: 1px solid var(--line);
  }
  .note-prose :global(.md-codeblock__lang) { min-width: 0; }
  .note-prose :global(pre) { overflow-x: auto; margin: 0; padding: var(--s-4); }
  .note-prose :global(code) { font-family: var(--font-mono); font-size: var(--t-small); }
  .note-prose :global(.md-copy-btn), .note-prose :global(.md-wikilink) {
    border: 0;
    border-radius: var(--r-btn);
    min-height: var(--btn-h);
    background: transparent;
    color: var(--action-soft-ink);
    font: inherit;
    cursor: pointer;
  }
  .note-prose :global(.md-copy-btn:hover), .note-prose :global(.md-wikilink:hover:not(:disabled)) {
    background: var(--hover-bg);
  }
  .note-prose :global(.md-wikilink) { text-decoration: underline; max-width: 100%; overflow-wrap: anywhere; }
  .note-prose :global(.md-wikilink--missing) { color: var(--muted); cursor: default; }
  .note-prose :global(.md-tag) { color: var(--muted); }
  .note-prose :global(.md-callout), .note-prose :global(.md-quote) {
    margin: var(--s-4) 0;
    padding: var(--s-2) var(--s-4);
    border-inline-start: 2px solid var(--line-strong);
  }
  .note-prose :global(.md-callout__title) { font-weight: 600; }
  .note-prose :global(.md-callout p:last-child), .note-prose :global(.md-quote p:last-child) { margin-bottom: 0; }
  .note-prose :global(.md-table-wrap) { overflow-x: auto; margin-block: var(--s-4); }
  .note-prose :global(.md-table) { width: 100%; border-collapse: collapse; }
  .note-prose :global(.md-table th), .note-prose :global(.md-table td) {
    border-bottom: 1px solid var(--line);
    padding: var(--s-2);
    text-align: start;
  }

  @media (prefers-reduced-motion: reduce) {
    .action-strip button { transition: none; }
  }

  @media (max-width: 900px) {
    .canvas { height: auto; overflow: visible; }
    .action-strip { padding-inline: var(--s-2); }
    .page { padding-top: var(--s-5); }
  }
  @media (max-width: 500px) {
    .action-strip { gap: 0 var(--s-1); }
    .list-toggle span + span { display: none; }
    .modes { margin-inline-end: 0; }
  }
</style>
