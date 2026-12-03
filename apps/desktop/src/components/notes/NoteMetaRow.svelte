<script lang="ts">
  import { tick } from 'svelte';
  import { createUid } from '@myland/ui';
  import { validateTag } from '../../lib/notes/draft.js';
  import { formatClockTime, formatShortDayMonth } from '../../lib/utils/dates.js';

  interface Props {
    tags: string[];
    updated: string;
    readOnly: boolean;
    onChange: (tags: string[]) => void;
  }

  let { tags, updated, readOnly, onChange }: Props = $props();
  let tagInput = $state<HTMLInputElement>();
  let add = $state<HTMLButtonElement>();
  let entering = $state(false);
  let tag = $state('');
  let error = $state<string | null>(null);
  const errorId = createUid('note-tag-error');

  export async function focusTags() {
    if (readOnly) return;
    entering = true;
    await tick();
    tagInput?.focus();
  }

  async function close(restore = false) {
    entering = false;
    tag = '';
    error = null;
    if (restore) {
      await tick();
      add?.focus();
    }
  }

  function keys(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      void close(true);
    } else if (event.key === 'Enter' || event.key === ',') {
      event.preventDefault();
      error = validateTag(tag, tags);
      if (!error) {
        onChange([...tags, tag.trim()]);
        void close(true);
      }
    }
  }
</script>

<div class="metadata">
  {#each tags as value, index}
    {#if readOnly}
      <span class="tag">#{value}</span>
    {:else}
      <button class="tag" type="button" aria-label={`${value} etiketini kaldır`}
        onclick={() => onChange(tags.filter((_, position) => position !== index))}>
        <span>#{value}</span><span class="remove" aria-hidden="true">×</span>
      </button>
    {/if}
  {/each}
  {#if !readOnly}
    {#if entering}
      <input bind:this={tagInput} aria-label="Etiket ekle" placeholder="Etiket ekle"
        aria-invalid={Boolean(error)} aria-describedby={error ? errorId : undefined}
        bind:value={tag} oninput={() => (error = null)} onkeydown={keys} onblur={() => void close()} />
    {:else}
      <button type="button" bind:this={add} class="tag add" onclick={() => void focusTags()}>Etiket ekle</button>
    {/if}
  {/if}
  <time datetime={updated}>Son düzenleme {formatShortDayMonth(updated)} {formatClockTime(updated)}</time>
</div>
{#if entering && error && !readOnly}<p class="error" id={errorId}>{error}</p>{/if}

<style>
  .metadata { display: flex; align-items: center; flex-wrap: wrap; column-gap: var(--s-2); color: var(--muted); font-size: var(--t-small); }
  .tag { min-width: 0; max-width: 100%; overflow-wrap: anywhere; }
  button, input { min-height: var(--row-h); color: inherit; background: transparent; border: 0;
    border-radius: var(--r-btn); font: inherit; }
  button { display: inline-flex; align-items: center; padding-inline: var(--s-1); text-align: start; cursor: pointer; }
  button:hover, input { background: var(--hover-bg); }
  button:focus-visible .remove, button:hover .remove { opacity: 1; }
  .remove { opacity: 0; margin-inline-start: var(--s-1); }
  .add { padding-inline: var(--s-2); }
  input { width: min(15ch, 100%); padding-inline: var(--s-2); color: var(--ink); }
  time { font-size: var(--t-label); font-variant-numeric: tabular-nums; }
  .error { color: var(--status-danger-ink); font-size: var(--t-small); }
  @media (hover: none) { .remove { opacity: 1; } }
</style>
