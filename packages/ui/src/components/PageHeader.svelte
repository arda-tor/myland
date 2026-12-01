<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    subtitle?: string;
    eyebrow?: string;
    actions?: Snippet;
    class?: string;
  }

  let {
    title,
    subtitle,
    eyebrow,
    actions,
    class: className = ''
  }: Props = $props();
</script>

<header class="page-header {className}">
  <div class="page-header__copy">
    {#if eyebrow}
      <p class="page-header__eyebrow">{eyebrow}</p>
    {/if}
    <h1 class="page-header__title">{title}</h1>
    {#if subtitle}
      <p class="page-header__subtitle">{subtitle}</p>
    {/if}
  </div>
  {#if actions}
    <div class="page-header__actions">
      {@render actions()}
    </div>
  {/if}
</header>

<style>
  .page-header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-4);
    padding-bottom: var(--s-5);
    border-bottom: 1px solid var(--line);
    margin-bottom: var(--s-5);
  }

  .page-header__copy {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    min-width: 0;
  }

  .page-header__eyebrow {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .page-header__title {
    font-size: var(--t-h1);
    font-weight: 500;
    line-height: var(--lh-tight);
    color: var(--ink);
  }

  .page-header__subtitle {
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--muted);
    max-width: 62ch;
  }

  .page-header__actions {
    display: inline-flex;
    align-items: center;
    gap: var(--s-3);
    flex-shrink: 0;
  }
</style>
