<script lang="ts">
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import { Button } from '@myland/ui';
  import type { Note } from '../../lib/api/client.js';
  import type { NoteListFilter, NoteScope } from '../../lib/notes/noteList.js';
  import { notePreviewText, UNTITLED_NOTE_TITLE } from '../../lib/notes/noteText.js';
  import { formatDateTime, formatRelativeTime } from '../../lib/utils/dates.js';

  interface Props {
    notes: Note[];
    selectedId: string | null;
    folders: string[];
    tags: string[];
    readOnly: boolean;
    creating: boolean;
    query: string;
    scope: NoteScope;
    filter: NoteListFilter;
    onSelect: (id: string) => void;
    onCreate: () => void;
    onClear: () => void;
  }

  let { notes, selectedId, folders, tags, readOnly, creating, query = $bindable(),
    scope = $bindable(), filter = $bindable(), onSelect, onCreate, onClear }: Props = $props();

  function changeFilter(event: Event) {
    const value = (event.currentTarget as HTMLSelectElement).value;
    if (!value) {
      filter = null;
      return;
    }
    const kind = value.startsWith('folder:') ? 'folder' : 'tag';
    filter = { kind, value: value.slice(kind.length + 1) };
  }
</script>

<aside class="note-list" aria-label="Not listesi">
  <header>
    <div class="list-heading">
      <h2>Notlar</h2>
      <Button variant="primary" onclick={onCreate} disabled={readOnly || creating}
        title={readOnly ? 'Çevrimdışıyken not oluşturulamaz' : undefined}>Yeni not</Button>
    </div>
    <input type="search" aria-label="Notlarda ara" placeholder="Notlarda ara" bind:value={query} />
    <div class="filters">
      <div class="scopes" aria-label="Not kapsamı" role="group">
        <button type="button" aria-pressed={scope === 'all'} onclick={() => (scope = 'all')}>Tümü</button>
        <button type="button" aria-pressed={scope === 'pinned'} onclick={() => (scope = 'pinned')}>Sabitler</button>
      </div>
      <select aria-label="Klasör ve etiket" value={filter ? `${filter.kind}:${filter.value}` : ''} onchange={changeFilter}>
        <option value="">Klasör / etiket</option>
        {#if folders.length}
          <optgroup label="Klasörler">
            {#each folders as folder (folder)}
              <option value={`folder:${folder}`}>{folder}</option>
            {/each}
          </optgroup>
        {/if}
        {#if tags.length}
          <optgroup label="Etiketler">
            {#each tags as tag (tag)}
              <option value={`tag:${tag}`}>{tag}</option>
            {/each}
          </optgroup>
        {/if}
      </select>
    </div>
  </header>

  {#if notes.length}
    <ul>
      {#each notes as note (note.id)}
        {@const preview = notePreviewText(note.content_markdown)}
        <li>
          <button type="button" class="note-row" aria-current={note.id === selectedId ? 'true' : undefined}
            onclick={() => onSelect(note.id)}>
            <span class="row-title">
              {#if note.pinned}<span class="pin" role="img" aria-label="Sabitlenmiş"><ServiceIcon name="pin" size={14} /></span>{/if}
              <span class="title">{note.title.trim() || UNTITLED_NOTE_TITLE}</span>
            </span>
            {#if preview}<span class="preview">{preview}</span>{/if}
            <span class="row-meta">
              <time datetime={note.updated_at} title={formatDateTime(note.updated_at)}>{formatRelativeTime(note.updated_at)}</time>
              {#each note.tags.slice(0, 2) as tag}
                <span class="tag">{tag}</span>
              {/each}
            </span>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <div class="no-match">
      <p role="status">Eşleşen not bulunamadı</p>
      <button type="button" onclick={onClear}>Filtreleri temizle</button>
    </div>
  {/if}
</aside>

<style>
  .note-list {
    min-width: 0;
    overflow: auto;
    background: var(--surface);
    border-inline-end: 1px solid var(--line);
  }
  header { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--s-3); padding: var(--s-4); border-bottom: 1px solid var(--line); }
  .list-heading, .filters, .scopes, .row-title, .row-meta { display: flex; align-items: center; gap: var(--s-2); }
  .list-heading, .filters { justify-content: space-between; }
  h2 { font-size: var(--t-h2); line-height: var(--lh-tight); letter-spacing: -0.02em; }
  input, select, button { font: inherit; color: inherit; min-height: var(--row-h); }
  input, select {
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-btn);
    min-width: 0;
    padding-inline: var(--s-2);
  }
  input::placeholder { color: var(--muted); }
  select { flex: 1; width: 0; font-size: var(--t-label); }
  select option, select optgroup { background: var(--surface); color: var(--ink); }
  button { border: 0; border-radius: var(--r-btn); background: transparent; cursor: pointer; }
  button:hover { background: var(--hover-bg); }
  .scopes { gap: 0; }
  .scopes button { padding-inline: var(--s-2); font-size: var(--t-label); color: var(--muted); }
  .scopes button[aria-pressed='true'] { background: var(--active-bg); color: var(--ink); }
  ul { margin: 0; padding: 0; list-style: none; }
  li + li { border-top: 1px solid var(--line); }
  .note-row {
    display: grid;
    gap: var(--s-1);
    width: 100%;
    padding: var(--s-3) var(--s-4);
    border-inline-start: 2px solid transparent;
    border-radius: 0;
    text-align: start;
    transition: background-color var(--m-in) var(--ease);
  }
  .note-row[aria-current] { border-inline-start-color: var(--action); background: var(--active-bg); }
  .note-row:focus-visible { outline-offset: -2px; }
  .row-title, .row-meta { min-width: 0; }
  .title, .tag { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .title { font-size: var(--t-body); font-weight: 600; }
  .pin { display: inline-flex; flex: none; color: var(--action-soft-ink); }
  .preview, .row-meta, .no-match { color: var(--muted); }
  .preview {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    overflow-wrap: anywhere;
    font-size: var(--t-small);
  }
  .row-meta { font-size: var(--t-label); font-variant-numeric: tabular-nums; }
  time { flex: none; }
  .tag { border-radius: var(--r-sm); padding-inline: var(--s-1); background: var(--hover-bg); }
  .no-match { padding: var(--s-5) var(--s-4); }
  .no-match button { padding-inline: var(--s-2); color: var(--ink); }
  @media (prefers-reduced-motion: reduce) {
    .note-row { transition: none; }
  }
</style>
