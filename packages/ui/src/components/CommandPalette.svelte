<script lang="ts">
  import { createUid, type CommandItem } from '../types.js';

  interface Props {
    open?: boolean;
    query?: string;
    items: CommandItem[];
    label?: string;
    placeholder?: string;
    emptyText?: string;
    enableGlobalShortcut?: boolean;
    filterLocally?: boolean;
    onselect?: (item: CommandItem) => void;
    onquerychange?: (query: string) => void;
    onclose?: () => void;
  }

  let {
    open = $bindable(false),
    query = $bindable(''),
    items,
    label = 'Hızlı arama',
    placeholder = 'Hizmet, görev, not veya belge ara...',
    emptyText = 'Eşleşen sonuç bulunamadı.',
    enableGlobalShortcut = true,
    filterLocally = true,
    onselect,
    onquerychange,
    onclose
  }: Props = $props();

  const inputId = createUid('ml-cmd-input');
  const listboxId = createUid('ml-cmd-list');

  let inputEl = $state<HTMLInputElement | null>(null);
  let activeIndex = $state(0);
  let previousFocus: HTMLElement | null = null;

  const filteredItems = $derived.by(() => {
    if (!filterLocally) return items;
    const term = query.trim().toLocaleLowerCase('tr');
    if (!term) return items;
    return items.filter((item) => {
      const haystacks = [
        item.label,
        item.category ?? '',
        item.description ?? '',
        ...(item.keywords ?? [])
      ];
      return haystacks.some((value) => value.toLocaleLowerCase('tr').includes(term));
    });
  });

  const activeItem = $derived(filteredItems[activeIndex]);
  const activeOptionId = $derived(activeItem ? `${listboxId}-opt-${activeItem.id}` : undefined);

  function closePalette(): void {
    open = false;
    onclose?.();
  }

  function selectItem(item: CommandItem): void {
    if (item.disabled) return;
    onselect?.(item);
    closePalette();
  }

  function moveSelection(delta: 1 | -1): void {
    const count = filteredItems.length;
    if (count === 0) return;

    let candidate = activeIndex;
    for (let step = 0; step < count; step += 1) {
      candidate = (candidate + delta + count) % count;
      if (!filteredItems[candidate]?.disabled) {
        activeIndex = candidate;
        return;
      }
    }
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (
      enableGlobalShortcut &&
      (event.ctrlKey || event.metaKey) &&
      event.key.toLowerCase() === 'k'
    ) {
      event.preventDefault();
      if (open) {
        closePalette();
      } else {
        open = true;
      }
      return;
    }

    if (!open) return;

    if (event.key === 'Escape') {
      event.preventDefault();
      closePalette();
    } else if (event.key === 'ArrowDown') {
      event.preventDefault();
      moveSelection(1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      moveSelection(-1);
    } else if (event.key === 'Enter') {
      const current = filteredItems[activeIndex];
      if (current && !current.disabled) {
        event.preventDefault();
        selectItem(current);
      }
    }
  }

  function handleBackdropClick(event: MouseEvent): void {
    if (event.target === event.currentTarget) {
      closePalette();
    }
  }

  function handleQueryInput(event: Event & { currentTarget: HTMLInputElement }): void {
    query = event.currentTarget.value;
    activeIndex = 0;
    onquerychange?.(query);
  }

  $effect(() => {
    if (activeIndex >= filteredItems.length) {
      activeIndex = 0;
    }
  });

  $effect(() => {
    if (open) {
      previousFocus =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      activeIndex = 0;
      queueMicrotask(() => {
        inputEl?.focus();
      });
    } else if (previousFocus) {
      const target = previousFocus;
      previousFocus = null;
      target.focus();
    }
  });
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="cmd-backdrop" onclick={handleBackdropClick}>
    <div
      class="cmd-panel ml-dialog-panel"
      role="dialog"
      aria-modal="true"
      aria-label={label}
    >
      <div class="cmd-search">
        <label class="cmd-search__label" for={inputId}>{label}</label>
        <div class="cmd-search__row">
          <input
            bind:this={inputEl}
            id={inputId}
            type="search"
            role="combobox"
            aria-expanded="true"
            aria-autocomplete="list"
            aria-controls={listboxId}
            aria-activedescendant={activeOptionId}
            value={query}
            {placeholder}
            oninput={handleQueryInput}
            class="cmd-search__input"
          />
          <kbd class="cmd-kbd">Esc</kbd>
        </div>
      </div>

      <div id={listboxId} class="cmd-list" role="listbox" aria-label={label}>
        {#if filteredItems.length === 0}
          <p class="cmd-empty">{emptyText}</p>
        {:else}
          {#each filteredItems as item, index (item.id)}
            {@const isActive = index === activeIndex}
            <button
              id="{listboxId}-opt-{item.id}"
              type="button"
              role="option"
              aria-selected={isActive}
              disabled={item.disabled}
              class="cmd-item {isActive ? 'cmd-item--active' : ''}"
              onmouseenter={() => {
                if (!item.disabled) activeIndex = index;
              }}
              onclick={() => selectItem(item)}
            >
              <span class="cmd-item__main">
                <span class="cmd-item__label">{item.label}</span>
                {#if item.description}
                  <span class="cmd-item__desc">{item.description}</span>
                {/if}
              </span>
              <span class="cmd-item__meta">
                {#if item.category}
                  <span class="cmd-item__category">{item.category}</span>
                {/if}
                {#if item.badge}
                  <span class="cmd-item__badge">{item.badge}</span>
                {/if}
                {#if item.shortcut}
                  <kbd class="cmd-kbd">{item.shortcut}</kbd>
                {/if}
              </span>
            </button>
          {/each}
        {/if}
      </div>

      <div class="cmd-footer" aria-hidden="true">
        <span>Yukarı / Aşağı ile seç</span>
        <span>Enter ile aç</span>
        <span>Esc ile kapat</span>
      </div>
    </div>
  </div>
{/if}

<style>
  .cmd-backdrop {
    position: fixed;
    inset: 0;
    z-index: 70;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding: var(--s-8) var(--s-4) var(--s-4);
    background-color: var(--backdrop);
  }

  .cmd-panel {
    width: 100%;
    max-width: 640px;
    max-height: min(560px, calc(100vh - var(--s-8) - var(--s-5)));
    display: flex;
    flex-direction: column;
    background-color: var(--card-elevated);
    color: var(--ink);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-lg);
    overflow: hidden;
  }

  .cmd-search {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    padding: var(--s-4) var(--s-5);
    border-bottom: 1px solid var(--line);
  }

  .cmd-search__label {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .cmd-search__row {
    display: flex;
    align-items: center;
    gap: var(--s-3);
  }

  .cmd-search__input {
    width: 100%;
    min-height: var(--input-h);
    padding: var(--s-2) var(--s-3);
    background-color: var(--surface);
    color: var(--ink);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    font-size: var(--t-body);
    line-height: 1.4;
  }

  .cmd-search__input::placeholder {
    color: var(--muted);
  }

  .cmd-search__input:focus-visible {
    outline: 2px solid var(--action);
    outline-offset: 2px;
    border-color: var(--action);
  }

  .cmd-list {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    padding: var(--s-3);
    overflow-y: auto;
  }

  .cmd-empty {
    padding: var(--s-5);
    font-size: var(--t-body);
    color: var(--muted);
  }

  .cmd-item {
    width: 100%;
    min-height: var(--btn-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    padding: var(--s-3) var(--s-4);
    background-color: transparent;
    color: var(--ink);
    border: 1px solid transparent;
    border-radius: var(--r-md);
    text-align: left;
    cursor: pointer;
  }

  .cmd-item:hover:not(:disabled),
  .cmd-item--active {
    background-color: var(--hover-bg);
    border-color: var(--line-strong);
  }

  .cmd-item--active {
    border-color: var(--action);
  }

  .cmd-item:disabled {
    opacity: 0.46;
    cursor: not-allowed;
  }

  .cmd-item__main {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    min-width: 0;
  }

  .cmd-item__label {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .cmd-item__desc {
    font-size: var(--t-small);
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cmd-item__meta {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    flex-shrink: 0;
  }

  .cmd-item__category,
  .cmd-item__badge {
    font-size: var(--t-label);
    font-weight: 500;
    padding: var(--s-1) var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background-color: var(--surface);
    color: var(--muted);
  }

  .cmd-kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 26px;
    padding: 0 var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: var(--t-label);
    line-height: 1;
  }

  .cmd-footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s-4);
    padding: var(--s-3) var(--s-5);
    border-top: 1px solid var(--line);
    background-color: var(--surface);
    font-size: var(--t-label);
    color: var(--muted);
  }
</style>
