<script lang="ts">
  import { Button } from '@myland/ui';
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import type { Note } from '../../lib/api/client.js';
  import { groupNotes, type NoteListFilter, type NoteScope } from '../../lib/notes/noteList.js';
  import { notePreviewText, UNTITLED_NOTE_TITLE } from '../../lib/notes/noteText.js';
  import { formatDateTime, formatRelativeTime } from '../../lib/utils/dates.js';
  import FilterPopover from './FilterPopover.svelte';

  interface Props {
    notes: Note[];
    total: number;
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

  let { notes, total, selectedId, folders, tags, readOnly, creating, query = $bindable(),
    scope = $bindable(), filter = $bindable(), onSelect, onCreate, onClear }: Props = $props();
  const groups = $derived(groupNotes(notes));
  let search: HTMLInputElement;

  export function focusSearch() { search?.focus(); search?.select(); }
</script>

<aside class="note-list" aria-label="Not listesi">
  <header>
    <div class="heading">
      <h2>Notlar <span aria-label={`${total} not`}>{total}</span></h2>
      <Button variant="primary" onclick={onCreate} disabled={readOnly || creating}
        title={readOnly ? 'Çevrimdışıyken not oluşturulamaz' : undefined}>Yeni not</Button>
    </div>
    <div class="search">
      <ServiceIcon name="search" size={17} />
      <input bind:this={search} type="search" aria-label="Notlarda ara" placeholder="Notlarda ara" bind:value={query} />
    </div>
    <div class="filters" role="group" aria-label="Not filtreleri">
      <button type="button" aria-pressed={scope === 'all'} onclick={() => (scope = 'all')}>Tümü</button>
      <button type="button" aria-pressed={scope === 'pinned'} onclick={() => (scope = 'pinned')}>Sabitler</button>
      <FilterPopover label="Klasör" options={folders} value={filter?.kind === 'folder' ? filter.value : null}
        onSelect={(value) => (filter = value === null ? null : { kind: 'folder', value })} />
      <FilterPopover label="Etiket" options={tags} value={filter?.kind === 'tag' ? filter.value : null}
        onSelect={(value) => (filter = value === null ? null : { kind: 'tag', value })} />
    </div>
  </header>

  {#each groups as group (group.label)}
    <section aria-label={group.label}>
      <h3>{group.label}</h3>
      <ul>
        {#each group.notes as note (note.id)}
          {@const preview = notePreviewText(note.content_markdown)}
          <li>
            <button type="button" class="note-row" aria-current={note.id === selectedId ? 'true' : undefined}
              onclick={() => onSelect(note.id)}>
              <span class="title">{note.title.trim() || UNTITLED_NOTE_TITLE}</span>
              {#if preview}<span class="preview">{preview}</span>{/if}
              <span class="row-meta">
                <time datetime={note.updated_at} title={formatDateTime(note.updated_at)}>{formatRelativeTime(note.updated_at)}</time>
                {#if note.folder}<span aria-hidden="true">·</span><span class="folder" title={note.folder}>{note.folder.split('/').at(-1)}</span>{/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    <div class="no-match">
      <p role="status">Eşleşen not bulunamadı</p>
      <button type="button" onclick={onClear}>Filtreleri temizle</button>
    </div>
  {/each}
</aside>

<style>
  .note-list { min-width: 0; overflow: auto; background: var(--surface); border-inline-end: 1px solid var(--line); }
  header { position: relative; padding: var(--s-5) var(--s-3) var(--s-3); }
  .heading, .search { display: flex; align-items: center; gap: var(--s-2); }
  .heading { justify-content: space-between; padding-inline: var(--s-2); }
  h2 { font-size: var(--t-h3); font-weight: 650; letter-spacing: -0.02em; }
  h2 span { color: var(--muted); font-weight: 500; font-size: var(--t-small); font-variant-numeric: tabular-nums; margin-inline-start: var(--s-1); }
  .search { padding-inline: var(--s-2); margin-block: var(--s-3) var(--s-1); color: var(--muted); }
  .search input, button { font: inherit; color: inherit; min-height: var(--row-h); border: 0; background: transparent; border-radius: var(--r-btn); }
  .search input { flex: 1; min-width: 0; padding-inline: var(--s-2); font-size: var(--t-small); color: var(--ink); }
  input::placeholder { color: var(--muted); opacity: 1; }
  input:hover, button:hover { background: var(--hover-bg); }
  button { cursor: pointer; }
  .filters { display: flex; gap: 0; }
  .filters > button { padding-inline: var(--s-2); font-size: var(--t-label); color: var(--muted); }
  .filters > button[aria-pressed='true'] { background: var(--active-bg); color: var(--ink); }
  section { padding: 0 var(--s-3) var(--s-3); }
  h3 { position: sticky; inset-block-start: 0; z-index: 1; padding: var(--s-2) var(--s-3);
    background: var(--surface); font-size: var(--t-label); font-weight: 600; color: var(--muted); }
  ul { margin: 0; padding: 0; list-style: none; }
  .note-row { display: grid; width: 100%; gap: var(--s-1); min-width: 0; padding: var(--s-3);
    text-align: start; transition: background-color var(--m-in) var(--ease); }
  .note-row[aria-current] { background: var(--active-bg); }
  .title { font-size: var(--t-body); font-weight: 600; overflow-wrap: anywhere; }
  .title, .preview { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .preview { color: var(--muted); font-size: var(--t-small); overflow-wrap: anywhere; }
  .row-meta { display: flex; align-items: center; gap: var(--s-1); color: var(--muted); font-size: var(--t-label); font-variant-numeric: tabular-nums; }
  time { flex: none; }
  .folder { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .no-match { padding: var(--s-5); color: var(--muted); }
  .no-match button { padding-inline: var(--s-2); color: var(--ink); }
  @media (prefers-reduced-motion: reduce) { .note-row { transition: none; } }
</style>
