<script lang="ts">
  import { Badge, Button, EmptyState } from '@myland/ui';
  import type { MyLandAppStore } from '../../lib/state/appStore.svelte.js';
  import { buildHabitHeatmapRows } from '../../lib/utils/dashboard.js';
  import { todayIsoDate } from '../../lib/utils/dates.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  const todayIso = todayIsoDate();
  const rows = $derived(buildHabitHeatmapRows(store.habits, store.habitLogs, 14));

  async function markToday(habitId: string): Promise<void> {
    await store.logHabit(habitId, { logged_date: todayIso });
  }
</script>

<div class="heatmap-section">
  <div class="row-between">
    <div class="row-inline">
      <h4 class="heatmap-heading">Alışkanlık ısısı</h4>
      <span class="text-label">Son 14 gün</span>
    </div>
    <div class="heatmap-legend" aria-hidden="true">
      <span class="text-label">Az</span>
      <span class="legend-cell heat-cell--0"></span>
      <span class="legend-cell heat-cell--1"></span>
      <span class="legend-cell heat-cell--2"></span>
      <span class="legend-cell heat-cell--3"></span>
      <span class="text-label">Seri</span>
    </div>
  </div>

  {#if rows.length === 0}
    <EmptyState
      title="Aktif alışkanlık bulunmuyor"
      description="Görevler ve Alışkanlıklar bölümünden düzenli takip etmek istediğiniz alışkanlıkları ekleyebilirsiniz."
    />
  {:else}
    <ul class="list-plain">
      {#each rows as row (row.habit.id)}
        <li class="list-row habit-row">
          <div class="habit-row__top">
            <div class="habit-row__info">
              <span class="habit-row__name">{row.habit.name}</span>
              <span class="text-label tabular">
                {row.currentStreak > 0 ? `${row.currentStreak} gün seri` : 'Seri başlangıcı'}
              </span>
            </div>

            <div class="habit-row__actions">
              <Badge
                tone={row.completedThisWeek >= row.habit.target_per_week ? 'success' : 'neutral'}
                label={`${row.completedThisWeek}/${row.habit.target_per_week}`}
              />
              <Button
                variant="secondary"
                class="habit-action-btn"
                disabled={store.isOfflineReadOnly || row.doneToday}
                title={store.isOfflineReadOnly
                  ? 'Çevrimdışı salt okunur modda kapalı'
                  : row.doneToday
                    ? 'Bugün tamamlandı'
                    : 'Bugünü tamamlandı olarak işaretle'}
                onclick={() => markToday(row.habit.id)}
              >
                {row.doneToday ? 'Tamamlandı' : 'İşaretle'}
              </Button>
            </div>
          </div>

          <div
            class="habit-row__grid"
            role="img"
            aria-label={`${row.habit.name} son 14 günlük tamamlanma grafiği`}
          >
            {#each row.cells as cell (cell.iso)}
              <span
                class="heat-cell heat-cell--{cell.level} {cell.iso === todayIso ? 'heat-cell--today' : ''}"
                title={`${cell.fullLabel} (${cell.shortLabel}): ${cell.done ? 'Tamamlandı' : 'İşaretlenmedi'}`}
              ></span>
            {/each}
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .heatmap-section {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    min-width: 0;
    max-width: 100%;
  }

  .heatmap-heading {
    font-size: var(--t-small);
    font-weight: 600;
    color: var(--ink);
  }

  .heatmap-legend {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    flex-shrink: 0;
  }

  .legend-cell {
    display: inline-block;
    width: 12px;
    height: 12px;
    border-radius: 3px;
    border: 1px solid var(--line);
  }

  .habit-row {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--s-2);
    min-width: 0;
  }

  .habit-row__top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    min-width: 0;
  }

  .habit-row__info {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--s-2);
    min-width: 0;
    flex: 1 1 160px;
  }

  .habit-row__name {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .habit-row__actions {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    flex-shrink: 0;
  }

  .habit-row__actions :global(.habit-action-btn) {
    padding: 0 var(--s-3);
    font-size: var(--t-small);
    white-space: nowrap;
  }

  .habit-row__grid {
    display: grid;
    grid-template-columns: repeat(14, minmax(0, 1fr));
    gap: 5px;
    width: 100%;
    min-width: 0;
  }

  .heat-cell {
    display: block;
    width: 100%;
    height: 14px;
    border-radius: 3px;
    border: 1px solid var(--line);
    min-width: 0;
  }

  .heat-cell--0 {
    background-color: var(--heat-0);
  }

  .heat-cell--1 {
    background-color: var(--heat-1);
    border-color: transparent;
  }

  .heat-cell--2 {
    background-color: var(--heat-2);
    border-color: transparent;
  }

  .heat-cell--3 {
    background-color: var(--heat-3);
    border-color: transparent;
  }

  .heat-cell--today {
    outline: 2px solid var(--action);
    outline-offset: 1px;
  }
</style>
