<script lang="ts">
  import { Badge, Card, EmptyState } from '@myland/ui';
  import type { MyLandAppStore } from '../../lib/state/appStore.svelte.js';
  import type { UrgentRadarItem } from '../../lib/utils/dashboard.js';
  import { formatIsoDate } from '../../lib/utils/dates.js';

  interface Props {
    store: MyLandAppStore;
    items: readonly UrgentRadarItem[];
  }

  let { store, items }: Props = $props();

  const visibleItems = $derived(items.slice(0, 7));

  function formatDaysLabel(days: number): string {
    if (days < 0) return `${Math.abs(days)} gün geçti`;
    if (days === 0) return 'Bugün';
    return `${days} gün`;
  }
</script>

<Card
  title="Kritik tarih radarı"
  subtitle="Önümüzdeki 45 gündeki görev, abonelik ve belgeler"
>
  {#snippet headerActions()}
    <Badge tone={items.length > 0 ? 'warning' : 'neutral'} label={`${items.length} kayıt`} />
  {/snippet}

  {#if visibleItems.length === 0}
    <EmptyState
      title="Yaklaşan kritik tarih yok"
      description="45 gün içinde vadesi dolan görev, yenileme veya belge bulunmuyor."
    />
  {:else}
    <ul class="radar-list">
      {#each visibleItems as item (`${item.module}:${item.id}`)}
        <li class="radar-entry">
          <button
            type="button"
            class="radar-row"
            onclick={() => store.navigate(item.module)}
          >
            <span class="radar-rail" aria-hidden="true">
              <span class="radar-dot radar-dot--{item.tone}"></span>
            </span>

            <span class="radar-body">
              <span class="radar-title">{item.title}</span>
              <span class="radar-meta tabular">
                {item.sourceLabel} · {item.meta} · {formatIsoDate(item.dueDate)}
              </span>
            </span>

            <Badge tone={item.tone} label={formatDaysLabel(item.daysRemaining)} />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</Card>

<style>
  .radar-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
  }

  .radar-entry {
    border-bottom: 1px solid var(--line);
  }

  .radar-entry:last-child {
    border-bottom: none;
  }

  .radar-row {
    width: 100%;
    min-height: var(--row-h, 44px);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: var(--s-2) var(--s-1);
    border: none;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }

  .radar-row:hover {
    background-color: var(--hover-bg);
  }

  .radar-rail {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 12px;
    flex-shrink: 0;
  }

  .radar-dot {
    width: 8px;
    height: 8px;
    border-radius: 999px;
  }

  .radar-dot--danger {
    background-color: var(--status-danger);
  }

  .radar-dot--warning {
    background-color: var(--status-warning);
  }

  .radar-dot--accent {
    background-color: var(--action);
  }

  .radar-dot--neutral {
    background-color: var(--muted);
  }

  .radar-body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1;
  }

  .radar-title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .radar-meta {
    font-size: var(--t-label);
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
