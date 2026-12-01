<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { ButtonVariant } from '../types.js';

  interface Props {
    variant?: ButtonVariant;
    type?: 'button' | 'submit' | 'reset';
    disabled?: boolean;
    fullWidth?: boolean;
    iconOnly?: boolean;
    ariaLabel?: string;
    ariaPressed?: boolean;
    title?: string;
    onclick?: (event: MouseEvent) => void;
    class?: string;
    children?: Snippet;
  }

  let {
    variant = 'primary',
    type = 'button',
    disabled = false,
    fullWidth = false,
    iconOnly = false,
    ariaLabel,
    ariaPressed,
    title,
    onclick,
    class: className = '',
    children
  }: Props = $props();
</script>

<button
  {type}
  {disabled}
  {title}
  {onclick}
  aria-label={ariaLabel}
  aria-pressed={ariaPressed}
  class="btn btn--{variant} {fullWidth ? 'btn--full' : ''} {iconOnly ? 'btn--icon' : ''} {className}"
>
  {#if children}
    {@render children()}
  {/if}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s-2);
    min-height: var(--btn-h);
    min-width: var(--btn-h);
    padding: 0 var(--s-5);
    border-radius: var(--r-btn);
    border: 1px solid transparent;
    font-family: var(--font-sans);
    font-size: var(--t-body);
    font-weight: 500;
    line-height: 1.2;
    letter-spacing: -0.005em;
    white-space: nowrap;
    cursor: pointer;
    user-select: none;
    text-decoration: none;
  }

  .btn--icon {
    padding: 0 var(--s-3);
  }

  .btn--full {
    width: 100%;
  }

  .btn--primary {
    background-color: var(--action);
    color: var(--action-ink);
    border-color: var(--action);
  }

  .btn--primary:hover:not(:disabled) {
    background-color: var(--action-hover);
    border-color: var(--action-hover);
  }

  .btn--secondary {
    background-color: transparent;
    color: var(--ink);
    border-color: var(--line-strong);
  }

  .btn--secondary:hover:not(:disabled) {
    background-color: var(--hover-bg);
    border-color: color-mix(in oklab, var(--ink) 36%, transparent);
  }

  .btn:disabled {
    opacity: 0.46;
    cursor: not-allowed;
  }
</style>
