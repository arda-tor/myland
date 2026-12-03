<script lang="ts">
  import { tick } from 'svelte';
  import { createUid } from '@myland/ui';
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import { normalizeFolderPath, validateFolderPath } from '../../lib/notes/noteText.js';

  interface Props {
    folder: string;
    folders: string[];
    readOnly: boolean;
    onChange: (path: string) => void;
  }

  let { folder, folders, readOnly, onChange }: Props = $props();
  let root: HTMLDivElement;
  let trigger = $state<HTMLButtonElement>();
  let input = $state<HTMLInputElement>();
  let open = $state(false);
  let draft = $state('');
  let index = $state(-1);
  const id = createUid('note-folder');
  const error = $derived(validateFolderPath(draft));
  const results = $derived(folders.filter((path) =>
    path.toLocaleLowerCase('tr-TR').includes(draft.trim().toLocaleLowerCase('tr-TR'))));

  export async function show() {
    if (readOnly) return;
    draft = folder;
    open = true;
    index = -1;
    await tick();
    input?.focus();
    input?.select();
  }

  function close(restore = false) {
    open = false;
    if (restore) trigger?.focus();
  }

  function commit(value: string) {
    if (validateFolderPath(value)) return;
    onChange(normalizeFolderPath(value) ?? '');
    close(true);
  }

  function keys(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (event.key === 'Enter' && !event.isComposing) {
      event.preventDefault();
      commit(results[index] ?? draft);
    } else if (results.length && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
      event.preventDefault();
      if (index < 0) index = event.key === 'ArrowDown' ? 0 : results.length - 1;
      else index = (index + (event.key === 'ArrowDown' ? 1 : -1) + results.length) % results.length;
      document.getElementById(`${id}-${index}`)?.scrollIntoView({ block: 'nearest' });
    }
  }
</script>

{#snippet breadcrumb()}
  <ServiceIcon name="folder-archive" size={16} />
  {#if folder}
    <span class="path">{folder.split('/').join(' › ')}</span>
  {:else}
    <span class="path">Klasör ekle</span>
  {/if}
{/snippet}

<svelte:window onclick={(event) => {
  if (open && event.target instanceof Node && !root.contains(event.target)) {
    close(document.activeElement === document.body);
  }
}} />

<div class="folder" bind:this={root} onfocusout={(event) => {
  if (open && event.relatedTarget instanceof Node && !root.contains(event.relatedTarget)) close();
}}>
  {#if readOnly}
    {#if folder}<span class="breadcrumb">{@render breadcrumb()}</span>{/if}
  {:else}
    <button class="breadcrumb" type="button" bind:this={trigger} title={folder || 'Klasör ekle'}
      aria-label={folder ? `Klasörü değiştir: ${folder}` : 'Klasör ekle'} aria-expanded={open} aria-haspopup="dialog"
      onclick={() => open ? close(true) : void show()}>{@render breadcrumb()}</button>
    {#if open}
      <div role="dialog" aria-label="Not klasörü" class="popover">
        <input bind:this={input} role="combobox" aria-label="Klasör yolu" aria-expanded="true"
          aria-autocomplete="list" aria-controls={id} aria-activedescendant={index >= 0 ? `${id}-${index}` : undefined}
          aria-invalid={Boolean(error)} aria-describedby={error ? `${id}-error` : undefined}
          placeholder="Klasör yolu" bind:value={draft} oninput={() => (index = -1)} onkeydown={keys} />
        {#if error}<p id={`${id}-error`}>{error}</p>{/if}
        <div role="listbox" aria-label="Mevcut klasörler" {id} class="options">
          {#each results as path, position (path)}
            <button type="button" role="option" tabindex="-1" aria-selected={position === index}
              id={`${id}-${position}`} onclick={() => commit(path)}>{path}</button>
          {/each}
        </div>
        <div class="actions">
          {#if folder}<button type="button" onclick={() => commit('')}>Klasörü kaldır</button>{/if}
          <button type="button" disabled={Boolean(error)} onclick={() => commit(draft)}>Uygula</button>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .folder { position: relative; min-width: 0; }
  button, input { border: 0; background: transparent; color: var(--ink); font: inherit; font-size: var(--t-label);
    min-height: var(--btn-h); border-radius: var(--r-btn); }
  button { cursor: pointer; }
  button:hover, button[aria-selected='true'] { background: var(--hover-bg); }
  button:disabled { color: var(--muted); cursor: default; }
  .breadcrumb { display: flex; align-items: center; gap: var(--s-2); color: var(--muted);
    max-width: 100%; padding-inline: var(--s-2); font-size: var(--t-label); }
  .breadcrumb :global(svg) { flex-shrink: 0; }
  .path { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .popover { position: absolute; z-index: 3; inset-inline-start: 0; width: min(18rem, 72vw); padding: var(--s-2);
    background: var(--card-elevated); border: 1px solid var(--line-strong); border-radius: var(--r-md); }
  input { display: block; width: 100%; background: var(--hover-bg); padding-inline: var(--s-2); }
  .options { max-height: 12rem; overflow: auto; }
  .options button { display: block; width: 100%; text-align: start; padding: var(--s-2); overflow-wrap: anywhere; }
  .actions { display: flex; justify-content: flex-end; gap: var(--s-1); }
  .actions button { padding-inline: var(--s-2); }
  p { color: var(--status-danger-ink); padding: var(--s-2); font-size: var(--t-label); }
</style>
