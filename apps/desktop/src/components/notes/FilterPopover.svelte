<script lang="ts">
  import { tick } from 'svelte';
  import { createUid } from '@myland/ui';

  interface Props {
    label: string;
    value: string | null;
    options: string[];
    onSelect: (value: string | null) => void;
  }

  let { label, value, options, onSelect }: Props = $props();
  const id = createUid('note-filter');
  let root: HTMLDivElement;
  let trigger: HTMLButtonElement;
  let search = $state<HTMLInputElement>();
  let open = $state(false);
  let query = $state('');
  let index = $state(0);
  const results = $derived(options.filter((option) =>
    option.toLocaleLowerCase('tr-TR').includes(query.trim().toLocaleLowerCase('tr-TR'))));

  async function show() {
    query = '';
    index = 0;
    open = true;
    await tick();
    search?.focus();
  }

  function close(restore = false) {
    open = false;
    if (restore) trigger.focus();
  }

  function select(option: string) {
    onSelect(option);
    close(true);
  }

  function keys(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (event.key === 'Enter' && !event.isComposing && results[index]) {
      event.preventDefault();
      select(results[index]);
    } else if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && results.length) {
      event.preventDefault();
      index = (index + (event.key === 'ArrowDown' ? 1 : -1) + results.length) % results.length;
      document.getElementById(`${id}-${index}`)?.scrollIntoView({ block: 'nearest' });
    }
  }
</script>

<svelte:window onclick={(event) => {
  if (open && event.target instanceof Node && !root.contains(event.target)) {
    close(document.activeElement === document.body);
  }
}} />

<div class="filter" bind:this={root} onfocusout={(event) => {
  if (open && event.relatedTarget instanceof Node && !root.contains(event.relatedTarget)) close();
}}>
  <button type="button" class="chip" class:chosen={value} bind:this={trigger}
    aria-label={value ? `${label}: ${value}, filtreyi kaldır` : label} aria-haspopup="listbox" aria-expanded={open}
    onclick={() => value ? onSelect(null) : open ? close(true) : void show()}
    onkeydown={(event) => {
      if (event.key !== 'ArrowDown' || open) return;
      event.preventDefault();
      void show();
    }}>
    <span>{value?.split('/').at(-1) ?? label}</span><span aria-hidden="true">{value ? '×' : '⌄'}</span>
  </button>
  {#if open}
    <div class="popover">
      <input bind:this={search} role="combobox" aria-label={`${label} ara`} aria-expanded="true"
        aria-controls={id} aria-autocomplete="list" aria-activedescendant={results.length ? `${id}-${index}` : undefined}
        placeholder={`${label} ara`} bind:value={query} oninput={() => (index = 0)} onkeydown={keys} />
      <div role="listbox" aria-label={label} {id} class="options">
        {#each results as option, position (option)}
          <button type="button" role="option" tabindex="-1" id={`${id}-${position}`} aria-selected={position === index}
            onclick={() => select(option)}>{option}</button>
        {/each}
      </div>
      {#if !results.length}<p>Sonuç bulunamadı</p>{/if}
    </div>
  {/if}
</div>

<style>
  .filter { min-width: 0; }
  button, input {
    border: 0;
    background: transparent;
    color: var(--ink);
    font: inherit;
    font-size: var(--t-label);
    min-height: var(--btn-h);
    border-radius: var(--r-btn);
  }
  button { cursor: pointer; }
  .chip { display: flex; align-items: center; gap: var(--s-1); color: var(--muted); padding-inline: var(--s-2); max-width: 100%; }
  .chip span:first-child { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  button:hover, button[aria-selected='true'] { background: var(--hover-bg); }
  .chosen { background: var(--active-bg); color: var(--ink); }
  .popover {
    position: absolute;
    z-index: 3;
    inset-inline: var(--s-3);
    background: var(--card-elevated);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-md);
    padding: var(--s-1);
  }
  input { width: 100%; padding-inline: var(--s-2); background: var(--hover-bg); }
  .options { max-height: 16rem; overflow: auto; }
  .options button { display: block; width: 100%; text-align: start; padding: var(--s-2); overflow-wrap: anywhere; }
  p { color: var(--muted); padding: var(--s-2); font-size: var(--t-label); }
</style>
