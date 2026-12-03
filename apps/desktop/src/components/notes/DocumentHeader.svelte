<script lang="ts">
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import type { SaveStatus } from '../../lib/notes/autosave.js';
  import FolderPopover from './FolderPopover.svelte';
  import NoteMoreMenu from './NoteMoreMenu.svelte';

  interface Props {
    folder: string;
    folders: string[];
    status: SaveStatus;
    saveError?: string;
    readOnly: boolean;
    busy: boolean;
    pinned: boolean;
    narrow: boolean;
    listHidden: boolean;
    sourceMode: boolean;
    scrolled: boolean;
    onToggleList: () => void;
    onFolderChange: (value: string) => void;
    onTags: () => void;
    onSource: () => void;
    onPin: () => void;
    onInfo: () => void;
    onDelete: () => void;
    onRetry: () => void;
  }

  let { folder, folders, status, saveError, readOnly, busy, pinned, narrow, listHidden, sourceMode, scrolled,
    onToggleList, onFolderChange, onTags, onSource, onPin, onInfo, onDelete, onRetry }: Props = $props();
  let listToggle: HTMLButtonElement;
  let folderPopover: FolderPopover;
  export function focusListToggle() { listToggle?.focus(); }
  const statusLabel = $derived.by(() => {
    if (status === 'error' || status === 'readonly') return 'Kaydedilemedi';
    if (readOnly) return status === 'pending' || status === 'saving' ? 'Kaydedilemedi' : 'Salt okunur';
    if (status === 'pending' || status === 'saving') return 'Kaydediliyor…';
    return 'Kaydedildi';
  });
</script>

<header class:scrolled>
  <button type="button" class="ghost" bind:this={listToggle}
    aria-label={narrow ? 'Notlar' : listHidden ? 'Listeyi göster' : 'Listeyi gizle'}
    title={narrow ? 'Not listesine dön' : listHidden ? 'Listeyi göster' : 'Listeyi gizle'}
    aria-pressed={narrow ? undefined : listHidden} onclick={onToggleList}>
    {#if narrow}<span aria-hidden="true">←</span>
    {:else}<ServiceIcon name={listHidden ? 'panel-left-open' : 'panel-left-close'} />{/if}
  </button>
  <FolderPopover bind:this={folderPopover} {folder} {folders} readOnly={readOnly || busy} onChange={onFolderChange} />
  <div class="status" role="status" aria-live="polite" title={saveError} class:failed={statusLabel === 'Kaydedilemedi'}>
    {statusLabel}
  </div>
  {#if !readOnly && statusLabel === 'Kaydedilemedi'}
    <button class="ghost retry" type="button" onclick={onRetry}>Tekrar dene</button>
  {/if}
  <button type="button" class="ghost" aria-label="Sabitle" aria-pressed={pinned} title={pinned ? 'Sabitlemeyi kaldır' : 'Sabitle'}
    disabled={readOnly || busy} onclick={onPin}><ServiceIcon name="pin" filled={pinned} /></button>
  <NoteMoreMenu {sourceMode} readOnly={readOnly || busy} onFolder={() => void folderPopover.show()}
    {onTags} {onSource} {onInfo} {onDelete} />
</header>

<style>
  header { position: sticky; inset-block-start: 0; z-index: 4; display: flex; align-items: center; gap: var(--s-1);
    min-height: var(--topbar-h); padding-inline: var(--s-3); background: var(--bg); border-bottom: 1px solid transparent; }
  header.scrolled { border-bottom-color: var(--line); }
  .ghost { display: inline-grid; place-items: center; flex: none; border: 0; min-height: var(--btn-h); min-width: var(--btn-h);
    border-radius: var(--r-btn); background: transparent; color: var(--muted); font: inherit; cursor: pointer; }
  .ghost[aria-pressed='true'] { color: var(--action-soft-ink); }
  .ghost:hover:not(:disabled) { background: var(--hover-bg); color: var(--ink); }
  .ghost:disabled { opacity: 0.6; cursor: default; }
  .status { flex: 1 0 auto; text-align: end; padding-inline: var(--s-1); color: var(--muted); font-size: var(--t-label); font-variant-numeric: tabular-nums; }
  .status.failed { color: var(--status-danger-ink); }
  .retry { font-size: var(--t-label); text-decoration: underline; }
  @media (max-width: 500px) { header { padding-inline: var(--s-1); gap: 0; } }
</style>
