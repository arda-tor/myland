<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { BadgeTone } from '../types.js';

  interface Props {
    tone?: BadgeTone;
    label?: string;
    class?: string;
    children?: Snippet;
  }

  let {
    tone = 'neutral',
    label,
    class: className = '',
    children
  }: Props = $props();
</script>

<span class="badge badge--{tone} {className}">
  {#if children}
    {@render children()}
  {:else if label}
    {label}
  {/if}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    padding: var(--s-1) var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    font-size: var(--t-label);
    font-weight: 500;
    line-height: 1.3;
    white-space: nowrap;
    vertical-align: middle;
  }

  .badge--neutral {
    background-color: var(--surface);
    color: var(--muted);
    border-color: var(--line);
  }

  .badge--success {
    background-color: var(--status-success-bg);
    color: var(--status-success-ink);
    border-color: color-mix(in oklab, var(--status-success) 34%, transparent);
  }

  .badge--warning {
    background-color: var(--status-warning-bg);
    color: var(--status-warning-ink);
    border-color: color-mix(in oklab, var(--status-warning) 34%, transparent);
  }

  .badge--danger {
    background-color: var(--status-danger-bg);
    color: var(--status-danger-ink);
    border-color: color-mix(in oklab, var(--status-danger) 34%, transparent);
  }

  .badge--accent {
    background-color: var(--action-soft);
    color: var(--action-soft-ink);
    border-color: color-mix(in oklab, var(--action) 34%, transparent);
  }
</style>
