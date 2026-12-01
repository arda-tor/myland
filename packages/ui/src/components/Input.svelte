<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  import { createUid } from '../types.js';

  interface Props {
    id?: string;
    label: string;
    value?: string;
    type?: HTMLInputAttributes['type'];
    name?: string;
    placeholder?: string;
    error?: string;
    hint?: string;
    disabled?: boolean;
    readonly?: boolean;
    required?: boolean;
    autocomplete?: HTMLInputAttributes['autocomplete'];
    inputmode?: HTMLInputAttributes['inputmode'];
    min?: string | number;
    max?: string | number;
    step?: string | number;
    oninput?: (event: Event & { currentTarget: HTMLInputElement }) => void;
    onchange?: (event: Event & { currentTarget: HTMLInputElement }) => void;
    onkeydown?: (event: KeyboardEvent & { currentTarget: HTMLInputElement }) => void;
    class?: string;
  }

  let {
    id,
    label,
    value = $bindable(''),
    type = 'text',
    name,
    placeholder,
    error,
    hint,
    disabled = false,
    readonly = false,
    required = false,
    autocomplete,
    inputmode,
    min,
    max,
    step,
    oninput,
    onchange,
    onkeydown,
    class: className = ''
  }: Props = $props();

  const fallbackId = createUid('ml-input');
  const inputId = $derived(id ?? fallbackId);
  const errorId = $derived(`${inputId}-error`);
  const hintId = $derived(`${inputId}-hint`);
  const describedBy = $derived.by(() => {
    const ids: string[] = [];
    if (error) ids.push(errorId);
    if (hint) ids.push(hintId);
    return ids.length > 0 ? ids.join(' ') : undefined;
  });
</script>

<div class="field {className}">
  <label class="field__label" for={inputId}>
    {label}
    {#if required}
      <span class="field__required" aria-hidden="true">*</span>
    {/if}
  </label>

  <input
    id={inputId}
    {name}
    {type}
    {placeholder}
    {disabled}
    {readonly}
    {required}
    {autocomplete}
    {inputmode}
    {min}
    {max}
    {step}
    bind:value
    {oninput}
    {onchange}
    {onkeydown}
    aria-invalid={error ? 'true' : undefined}
    aria-describedby={describedBy}
    class="field__control {error ? 'field__control--error' : ''}"
  />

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

  .field__control::placeholder {
    color: var(--muted);
    opacity: 0.85;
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
