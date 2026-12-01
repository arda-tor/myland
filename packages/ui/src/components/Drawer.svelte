<script lang="ts">
  import type { Snippet } from 'svelte';
  import { createUid } from '../types.js';

  interface Props {
    open?: boolean;
    title: string;
    subtitle?: string;
    width?: string;
    closeLabel?: string;
    onclose?: () => void;
    headerActions?: Snippet;
    children?: Snippet;
    footer?: Snippet;
  }

  let {
    open = $bindable(false),
    title,
    subtitle,
    width = '440px',
    closeLabel = 'Paneli kapat',
    onclose,
    headerActions,
    children,
    footer
  }: Props = $props();

  const titleId = createUid('ml-drawer-title');
  const subtitleId = createUid('ml-drawer-subtitle');

  let panelEl = $state<HTMLDivElement | null>(null);
  let previousFocus: HTMLElement | null = null;

  function closeDrawer(): void {
    open = false;
    onclose?.();
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      closeDrawer();
    }
  }

  function handleBackdropClick(event: MouseEvent): void {
    if (event.target === event.currentTarget) {
      closeDrawer();
    }
  }

  $effect(() => {
    if (open) {
      previousFocus =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      queueMicrotask(() => {
        panelEl?.focus();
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
  <div class="drawer-backdrop" onclick={handleBackdropClick}>
    <div
      bind:this={panelEl}
      class="drawer ml-drawer-panel"
      style:--drawer-w={width}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      aria-describedby={subtitle ? subtitleId : undefined}
      tabindex="-1"
    >
      <header class="drawer__header">
        <div class="drawer__heading">
          <h2 id={titleId} class="drawer__title">{title}</h2>
          {#if subtitle}
            <p id={subtitleId} class="drawer__subtitle">{subtitle}</p>
          {/if}
        </div>
        <div class="drawer__controls">
          {#if headerActions}
            {@render headerActions()}
          {/if}
          <button
            type="button"
            class="drawer__close"
            aria-label={closeLabel}
            onclick={closeDrawer}
          >
            <svg
              width="18"
              height="18"
              viewBox="0 0 18 18"
              fill="none"
              stroke="currentColor"
              stroke-width="1.75"
              stroke-linecap="round"
              aria-hidden="true"
            >
              <path d="M4 4l10 10M14 4L4 14" />
            </svg>
          </button>
        </div>
      </header>

      {#if children}
        <div class="drawer__body">
          {@render children()}
        </div>
      {/if}

      {#if footer}
        <footer class="drawer__footer">
          {@render footer()}
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .drawer-backdrop {
    position: fixed;
    inset: 0;
    z-index: 65;
    display: flex;
    justify-content: flex-end;
    background-color: var(--backdrop);
  }

  .drawer {
    width: min(100vw, var(--drawer-w, 440px));
    height: 100vh;
    display: flex;
    flex-direction: column;
    background-color: var(--card);
    color: var(--ink);
    border-left: 1px solid var(--line);
    overflow: hidden;
  }

  .drawer__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
    padding: var(--s-5);
    border-bottom: 1px solid var(--line);
    background-color: var(--g-alt);
  }

  .drawer__heading {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    min-width: 0;
  }

  .drawer__title {
    font-size: var(--t-h3);
    font-weight: 500;
    line-height: 1.3;
    color: var(--ink);
    word-break: break-word;
  }

  .drawer__subtitle {
    font-size: var(--t-small);
    line-height: 1.45;
    color: var(--muted);
  }

  .drawer__controls {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
  }

  .drawer__close {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--btn-h);
    height: var(--btn-h);
    border-radius: var(--r-btn);
    border: 1px solid var(--line);
    background-color: transparent;
    color: var(--ink);
    cursor: pointer;
  }

  .drawer__close:hover {
    background-color: var(--hover-bg);
    border-color: var(--line-strong);
  }

  .drawer__body {
    flex: 1;
    min-height: 0;
    padding: var(--s-5);
    overflow-y: auto;
    font-size: var(--t-body);
    line-height: var(--lh-body);
  }

  .drawer__footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--s-3);
    padding: var(--s-4) var(--s-5);
    border-top: 1px solid var(--line);
    background-color: var(--g-alt);
  }
</style>
