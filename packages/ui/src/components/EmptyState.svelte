<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    description?: string;
    action?: Snippet;
    class?: string;
  }

  let {
    title,
    description,
    action,
    class: className = ''
  }: Props = $props();
</script>

<div class="empty-state {className}">
  <h2 class="empty-state__title">{title}</h2>
  {#if description}
    <p class="empty-state__description">{description}</p>
  {/if}
  {#if action}
    <div class="empty-state__action">
      {@render action()}
    </div>
  {/if}
</div>

<style>
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--s-3);
    padding: var(--s-6) var(--s-5);
    background-color: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
  }

  .empty-state__title {
    font-size: var(--t-card);
    font-weight: 500;
    line-height: 1.3;
    color: var(--ink);
  }

  .empty-state__description {
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--muted);
    max-width: 56ch;
  }

  .empty-state__action {
    margin-top: var(--s-2);
  }
</style>
