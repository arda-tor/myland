<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    interactive?: boolean;
    href?: string;
    onclick?: (event: MouseEvent) => void;
    title?: string;
    subtitle?: string;
    as?: 'section' | 'article' | 'div';
    ariaLabel?: string;
    class?: string;
    headerActions?: Snippet;
    children?: Snippet;
  }

  let {
    interactive = false,
    href,
    onclick,
    title,
    subtitle,
    as = 'section',
    ariaLabel,
    class: className = '',
    headerActions,
    children
  }: Props = $props();

  const isInteractive = $derived(interactive || Boolean(href) || Boolean(onclick));
  const cardClasses = $derived(
    `card ${isInteractive ? 'card--interactive' : 'm-nolift'} ${className}`.trim()
  );
</script>

{#if href}
  <a {href} aria-label={ariaLabel} class={cardClasses}>
    {#if title || subtitle || headerActions}
      <div class="card__header">
        <div class="card__heading">
          {#if title}
            <h3 class="card__title">{title}</h3>
          {/if}
          {#if subtitle}
            <p class="card__subtitle">{subtitle}</p>
          {/if}
        </div>
        {#if headerActions}
          <div class="card__actions">
            {@render headerActions()}
          </div>
        {/if}
      </div>
    {/if}
    {#if children}
      <div class="card__body">
        {@render children()}
      </div>
    {/if}
  </a>
{:else if onclick}
  <button type="button" {onclick} aria-label={ariaLabel} class="{cardClasses} card--button">
    {#if title || subtitle || headerActions}
      <div class="card__header">
        <div class="card__heading">
          {#if title}
            <h3 class="card__title">{title}</h3>
          {/if}
          {#if subtitle}
            <p class="card__subtitle">{subtitle}</p>
          {/if}
        </div>
        {#if headerActions}
          <div class="card__actions">
            {@render headerActions()}
          </div>
        {/if}
      </div>
    {/if}
    {#if children}
      <div class="card__body">
        {@render children()}
      </div>
    {/if}
  </button>
{:else}
  <svelte:element this={as} aria-label={ariaLabel} class={cardClasses}>
    {#if title || subtitle || headerActions}
      <div class="card__header">
        <div class="card__heading">
          {#if title}
            <h3 class="card__title">{title}</h3>
          {/if}
          {#if subtitle}
            <p class="card__subtitle">{subtitle}</p>
          {/if}
        </div>
        {#if headerActions}
          <div class="card__actions">
            {@render headerActions()}
          </div>
        {/if}
      </div>
    {/if}
    {#if children}
      <div class="card__body">
        {@render children()}
      </div>
    {/if}
  </svelte:element>
{/if}

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--s-4);
    background-color: var(--card);
    color: var(--ink);
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    padding: var(--card-pad);
    box-shadow: inset 0 1px 0 var(--c-hi);
    text-decoration: none;
    text-align: left;
  }

  .card--button {
    width: 100%;
    cursor: pointer;
    font: inherit;
  }

  .card--interactive {
    cursor: pointer;
  }

  .card__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
  }

  .card__heading {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    min-width: 0;
  }

  .card__title {
    font-size: var(--t-card);
    font-weight: 500;
    line-height: 1.3;
    color: var(--ink);
  }

  .card__subtitle {
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--muted);
  }

  .card__actions {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
  }

  .card__body {
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--ink);
  }
</style>
