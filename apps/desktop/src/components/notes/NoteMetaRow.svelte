<script lang="ts">
  import { createUid } from '@myland/ui';
  import type { NoteDraft } from '../../lib/notes/draft.js';
  import { validateTag } from '../../lib/notes/draft.js';
  import { validateFolderPath } from '../../lib/notes/noteText.js';
  import { formatRelativeTime } from '../../lib/utils/dates.js';

  interface Props {
    draft: NoteDraft;
    updated: string;
    folders: string[];
    readOnly: boolean;
    onChange: (patch: Partial<NoteDraft>) => void;
  }

  let { draft, updated, folders, readOnly, onChange }: Props = $props();
  let folderInput = $state<HTMLInputElement>();
  let tagInput = $state<HTMLInputElement>();
  let tag = $state('');
  let tagError = $state<string | null>(null);
  const foldersId = createUid('note-folders');
  const folderErrorId = createUid('note-folder-error');
  const tagErrorId = createUid('note-tag-error');
  const folderError = $derived(validateFolderPath(draft.folder));

  export function focusFolder() { folderInput?.focus(); }
  export function focusTags() { tagInput?.focus(); }

  function removeTag(index: number) {
    onChange({ tags: draft.tags.filter((_, position) => position !== index) });
  }

  function handleTagKey(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === 'Backspace' && !tag && draft.tags.length) {
      removeTag(draft.tags.length - 1);
    }
    if (event.key !== 'Enter' && event.key !== ',') return;
    event.preventDefault();
    tagError = validateTag(tag, draft.tags);
    if (!tagError) {
      onChange({ tags: [...draft.tags, tag.trim()] });
      tag = '';
    }
  }
</script>

<div class="metadata">
  {#if readOnly}
    {#if draft.folder}<span>{draft.folder}</span>{/if}
    {#each draft.tags as value}<span class="chip">{value}</span>{/each}
  {:else}
    <input bind:this={folderInput} aria-label="Klasör" placeholder="+ Klasör" list={foldersId}
      value={draft.folder} aria-invalid={Boolean(folderError)} aria-describedby={folderError ? folderErrorId : undefined}
      oninput={(event) => onChange({ folder: event.currentTarget.value })} />
    <datalist id={foldersId}>
      {#each folders as folder (folder)}<option value={folder}></option>{/each}
    </datalist>
    {#each draft.tags as value, index}
      <button class="chip" type="button" aria-label={`${value} etiketini kaldır`} onclick={() => removeTag(index)}>
        <span>{value}</span><span aria-hidden="true">×</span>
      </button>
    {/each}
    <input class="tag-input" bind:this={tagInput} aria-label="Etiket ekle" placeholder="+ Etiket"
      bind:value={tag} oninput={() => (tagError = null)} onkeydown={handleTagKey}
      aria-invalid={Boolean(tagError)} aria-describedby={tagError ? tagErrorId : undefined} />
  {/if}
  <time datetime={updated}>{formatRelativeTime(updated)}</time>
</div>
{#if folderError}<p class="error" id={folderErrorId}>{folderError}</p>{/if}
{#if tagError && !readOnly}<p class="error" id={tagErrorId}>{tagError}</p>{/if}

<style>
  .metadata { display: flex; flex-wrap: wrap; align-items: center; gap: 0 var(--s-2); }
  .metadata, .error { color: var(--muted); font-size: var(--t-small); overflow-wrap: anywhere; }
  time { font-variant-numeric: tabular-nums; }
  input, button {
    background: transparent;
    border: 0;
    border-radius: var(--r-btn);
    color: var(--ink);
    font: inherit;
    min-height: var(--row-h);
    padding-inline: var(--s-2);
  }
  input { width: 16ch; max-width: 100%; }
  .tag-input { width: 10ch; }
  input::placeholder { color: var(--muted); opacity: 1; }
  input:hover, button:hover { background: var(--hover-bg); }
  input[aria-invalid='true'] { box-shadow: inset 0 -1px var(--status-danger); }
  .chip { max-width: 100%; }
  button.chip { display: inline-flex; gap: var(--s-2); align-items: center; cursor: pointer; }
  button.chip span:first-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .error { color: var(--status-danger-ink); }
</style>
