<script lang="ts">
  import type { Snippet } from 'svelte';
  import { createUid, type SelectOption } from '../types.js';

  interface Props {
    id?: string;
    label: string;
    value?: string;
    name?: string;
    options?: SelectOption[];
    placeholder?: string;
    error?: string;
    hint?: string;
    disabled?: boolean;
    required?: boolean;
    onchange?: (event: Event & { currentTarget: HTMLSelectElement }) => void;
    class?: string;
    children?: Snippet;
  }

  let {
    id,
    label,
    value = $bindable(''),
    name,
    options = [],
    placeholder,
    error,
    hint,
    disabled = false,
    required = false,
    onchange,
    class: className = '',
    children
  }: Props = $props();

  const fallbackId = createUid('ml-select');
  const selectId = $derived(id ?? fallbackId);
  const errorId = $derived(`${selectId}-error`);
  const hintId = $derived(`${selectId}-hint`);
  const describedBy = $derived.by(() => {
    const ids: string[] = [];
    if (error) ids.push(errorId);
    if (hint) ids.push(hintId);
    return ids.length > 0 ? ids.join(' ') : undefined;
  });
</script>

<div class="field {className}">
  <label class="field__label" for={selectId}>
    {label}
    {#if required}
      <span class="field__required" aria-hidden="true">*</span>
    {/if}
  </label>

  <select
    id={selectId}
    {name}
    {disabled}
    {required}
    bind:value
    {onchange}
    aria-invalid={error ? 'true' : undefined}
    aria-describedby={describedBy}
    class="field__control field__select {error ? 'field__control--error' : ''}"
  >
    {#if placeholder}
      <option value="" disabled={required}>{placeholder}</option>
    {/if}
    {#if options.length > 0}
      {#each options as option (option.value)}
        <option value={option.value} disabled={option.disabled}>{option.label}</option>
      {/each}
    {:else if children}
      {@render children()}
    {/if}
  </select>

  {#if error}
    <p id={errorId} class="field__error" role="alert">{error}</p>
  {/if}

  {#if hint}
    <p id={hintId} class="field__hint">{hint}</p>
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    width: 100%;
  }

  .field__label {
    font-size: var(--t-small);
    font-weight: 500;
    line-height: 1.4;
    color: var(--ink);
  }

  .field__required {
    color: var(--status-danger-ink);
    margin-left: var(--s-1);
  }

  .field__control {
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

  .field__control:focus-visible {
    outline: 2px solid var(--action);
    outline-offset: 2px;
    border-color: var(--action);
  }

  .field__control--error {
    border-color: var(--status-danger);
  }

  .field__control:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .field__error {
    font-size: var(--t-small);
    line-height: 1.4;
    color: var(--status-danger-ink);
  }

  .field__hint {
    font-size: var(--t-small);
    line-height: 1.4;
    color: var(--muted);
  }
</style>
