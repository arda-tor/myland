<script lang="ts">
  import type { Snippet } from 'svelte';
  import { createUid } from '../types.js';

  interface Props {
    open?: boolean;
    title: string;
    description?: string;
    closeLabel?: string;
    maxWidth?: string;
    onclose?: () => void;
    children?: Snippet;
    footer?: Snippet;
  }

  let {
    open = $bindable(false),
    title,
    description,
    closeLabel = 'Kapat',
    maxWidth = '540px',
    onclose,
    children,
    footer
  }: Props = $props();

  const titleId = createUid('ml-modal-title');
  const descId = createUid('ml-modal-desc');

  let panelEl = $state<HTMLDivElement | null>(null);
  let previousFocus: HTMLElement | null = null;

  function closeModal(): void {
    open = false;
    onclose?.();
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      closeModal();
      return;
    }
    if (event.key !== 'Tab' || !panelEl) return;

    const focusable = Array.from(panelEl.querySelectorAll<HTMLElement>(
      'a[href], button, input, select, textarea, [tabindex], [contenteditable="true"]'
    )).filter((element) => element.tabIndex >= 0 && !element.matches(':disabled') && element.getClientRects().length);
    const first = focusable[0];
    const last = focusable.at(-1);
    const current = document.activeElement;
    if (!first || !last) {
      event.preventDefault();
      panelEl.focus();
    } else if (current === panelEl || !panelEl.contains(current) ||
        (event.shiftKey ? current === first : current === last)) {
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
    }
  }

  function handleBackdropClick(event: MouseEvent): void {
    if (event.target === event.currentTarget) {
      closeModal();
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
  <div class="modal-backdrop" onclick={handleBackdropClick}>
    <div
      bind:this={panelEl}
      class="modal ml-dialog-panel"
      style:max-width={maxWidth}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      aria-describedby={description ? descId : undefined}
      tabindex="-1"
    >
      <div class="modal__header">
        <div class="modal__heading">
          <h2 id={titleId} class="modal__title">{title}</h2>
          {#if description}
            <p id={descId} class="modal__description">{description}</p>
          {/if}
        </div>
        <button
          type="button"
          class="modal__close"
          aria-label={closeLabel}
          onclick={closeModal}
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

      {#if children}
        <div class="modal__body">
          {@render children()}
        </div>
      {/if}

      {#if footer}
        <div class="modal__footer">
          {@render footer()}
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--s-4);
    background-color: var(--backdrop);
  }

  .modal {
    width: 100%;
    max-height: calc(100vh - var(--s-7));
    display: flex;
    flex-direction: column;
    background-color: var(--card-elevated);
    color: var(--ink);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-lg);
    overflow: hidden;
  }

  .modal__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
    padding: var(--s-5);
    border-bottom: 1px solid var(--line);
  }

  .modal__heading {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    min-width: 0;
  }

  .modal__title {
    font-size: var(--t-h3);
    font-weight: 500;
    line-height: 1.3;
    color: var(--ink);
  }

  .modal__description {
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--muted);
  }

  .modal__close {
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

  .modal__close:hover {
    background-color: var(--hover-bg);
    border-color: var(--line-strong);
  }

  .modal__body {
    padding: var(--s-5);
    overflow-y: auto;
    font-size: var(--t-body);
    line-height: var(--lh-body);
  }

  .modal__footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--s-3);
    padding: var(--s-4) var(--s-5);
    border-top: 1px solid var(--line);
    background-color: var(--surface);
  }
</style>
