<script lang="ts">
  import { tick } from 'svelte';

  interface Props {
    readOnly: boolean;
    onFolder: () => void;
    onTags: () => void;
    onInfo: () => void;
    onDelete: () => void;
  }

  let { readOnly, onFolder, onTags, onInfo, onDelete }: Props = $props();
  let open = $state(false);
  let root: HTMLDivElement;
  let trigger: HTMLButtonElement;
  let selected = $state(0);
  const items = $derived([
    { label: 'Klasör', disabled: readOnly, action: onFolder },
    { label: 'Etiketler', disabled: readOnly, action: onTags },
    { label: 'Not bilgileri', disabled: false, action: onInfo },
    { label: 'Sil', disabled: readOnly, action: onDelete },
  ]);

  function focusItem() {
    root.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')[selected]?.focus();
  }

  async function show(last = false) {
    selected = last ? items.length - 1 : 0;
    open = true;
    await tick();
    focusItem();
  }

  function close(restore = true) {
    open = false;
    if (restore) trigger.focus();
  }

  function keys(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    if (event.key === 'Tab') {
      close();
      return;
    }
    if (event.key === 'Home') selected = 0;
    else if (event.key === 'End') selected = items.length - 1;
    else if (event.key === 'ArrowDown') selected = (selected + 1) % items.length;
    else if (event.key === 'ArrowUp') selected = (selected + items.length - 1) % items.length;
    else return;
    event.preventDefault();
    focusItem();
  }
</script>

<svelte:window onclick={(event) => {
  if (open && event.target instanceof Node && !root.contains(event.target)) {
    close(document.activeElement === document.body || root.contains(document.activeElement));
  }
}} />

<div class="more" bind:this={root}>
  <button type="button" bind:this={trigger} aria-label="Diğer işlemler" aria-haspopup="menu" aria-expanded={open}
    onclick={() => open ? close() : void show()}
    onkeydown={(event) => {
      if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
      event.preventDefault();
      if (open) keys(event);
      else void show(event.key === 'ArrowUp');
    }}>⋯</button>
  {#if open}
    <div role="menu" tabindex="-1" aria-label="Diğer işlemler" class="menu" onkeydown={keys}>
      {#each items as item, index (item.label)}
        <button type="button" role="menuitem" tabindex={selected === index ? 0 : -1}
          aria-disabled={item.disabled} onclick={() => {
            if (item.disabled) return;
            close();
            item.action();
          }}>{item.label}</button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .more { position: relative; }
  button {
    min-height: var(--btn-h);
    min-width: var(--btn-h);
    border-radius: var(--r-btn);
    border: 0;
    background: transparent;
    color: var(--ink);
    font-size: var(--t-small);
    cursor: pointer;
  }
  .more > button { font-size: var(--t-h3); }
  button:hover { background: var(--hover-bg); }
  .menu {
    position: absolute;
    z-index: 1;
    inset-inline-end: 0;
    min-width: max-content;
    padding: var(--s-1);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-md);
    background: var(--card-elevated);
  }
  .menu button { display: block; width: 100%; padding-inline: var(--s-3); text-align: start; }
  button[aria-disabled='true'] { color: var(--muted); cursor: default; }
</style>
