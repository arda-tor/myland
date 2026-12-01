<script lang="ts">
  import { createUid } from '../types.js';

  interface Props {
    id?: string;
    label: string;
    value?: string;
    name?: string;
    placeholder?: string;
    rows?: number;
    error?: string;
    hint?: string;
    disabled?: boolean;
    readonly?: boolean;
    required?: boolean;
    oninput?: (event: Event & { currentTarget: HTMLTextAreaElement }) => void;
    onchange?: (event: Event & { currentTarget: HTMLTextAreaElement }) => void;
    class?: string;
  }

  let {
    id,
    label,
    value = $bindable(''),
    name,
    placeholder,
    rows = 4,
    error,
    hint,
    disabled = false,
    readonly = false,
    required = false,
    oninput,
    onchange,
    class: className = ''
  }: Props = $props();

  const fallbackId = createUid('ml-textarea');
  const textareaId = $derived(id ?? fallbackId);
  const errorId = $derived(`${textareaId}-error`);
  const hintId = $derived(`${textareaId}-hint`);
  const describedBy = $derived.by(() => {
    const ids: string[] = [];
    if (error) ids.push(errorId);
    if (hint) ids.push(hintId);
    return ids.length > 0 ? ids.join(' ') : undefined;
  });
</script>

<div class="field {className}">
  <label class="field__label" for={textareaId}>
    {label}
    {#if required}
      <span class="field__required" aria-hidden="true">*</span>
    {/if}
  </label>

  <textarea
    id={textareaId}
    {name}
    {placeholder}
    {rows}
    {disabled}
    {readonly}
    {required}
    bind:value
    {oninput}
    {onchange}
    aria-invalid={error ? 'true' : undefined}
    aria-describedby={describedBy}
    class="field__control field__textarea {error ? 'field__control--error' : ''}"
  ></textarea>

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
    min-height: 112px;
    padding: var(--s-3);
    background-color: var(--surface);
    color: var(--ink);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    font-size: var(--t-body);
    line-height: var(--lh-body);
    resize: vertical;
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
