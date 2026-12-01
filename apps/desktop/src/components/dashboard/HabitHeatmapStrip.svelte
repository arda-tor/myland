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
      <span class="heat-cell heat-cell--0"></span>
      <span class="heat-cell heat-cell--1"></span>
      <span class="heat-cell heat-cell--2"></span>
      <span class="heat-cell heat-cell--3"></span>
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
          <div class="habit-row__info">
            <span class="habit-row__name">{row.habit.name}</span>
            <span class="text-label tabular">
              {row.currentStreak > 0 ? `${row.currentStreak} gün seri` : 'Seri başlangıcı'}
            </span>
          </div>

          <div class="habit-row__grid" role="img" aria-label={`${row.habit.name} son 14 günlük tamamlanma grafiği`}>
            {#each row.cells as cell (cell.iso)}
              <span
                class="heat-cell heat-cell--{cell.level} {cell.iso === todayIso ? 'heat-cell--today' : ''}"
                title={`${cell.fullLabel} (${cell.shortLabel}): ${cell.done ? 'Tamamlandı' : 'İşaretlenmedi'}`}
              ></span>
            {/each}
          </div>

          <div class="habit-row__actions">
            <Badge
              tone={row.completedThisWeek >= row.habit.target_per_week ? 'success' : 'neutral'}
              label={`${row.completedThisWeek}/${row.habit.target_per_week}`}
            />
            <Button
              variant="secondary"
              disabled={store.isOfflineReadOnly || row.doneToday}
              title={store.isOfflineReadOnly
                ? 'Çevrimdışı salt okunur modda kapalı'
                : row.doneToday
                  ? 'Bugün tamamlandı'
                  : 'Bugünü tamamlandı olarak işaretle'}
              onclick={() => markToday(row.habit.id)}
            >
              {row.doneToday ? 'Tamamlandı' : 'Bugünü işaretle'}
            </Button>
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
  }

  .habit-row {
    display: grid;
    grid-template-columns: minmax(140px, 1fr) auto auto;
    align-items: center;
    gap: var(--s-4);
  }

  .habit-row__info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .habit-row__name {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .habit-row__grid {
    display: grid;
    grid-template-columns: repeat(14, 16px);
    gap: 4px;
    align-items: center;
  }

  .heat-cell {
    display: inline-block;
    width: 16px;
    height: 16px;
    border-radius: 3px;
    border: 1px solid var(--line);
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

  .habit-row__actions {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    justify-content: flex-end;
  }

  @media (max-width: 820px) {
    .habit-row {
      grid-template-columns: 1fr;
      align-items: flex-start;
      gap: var(--s-3);
    }

    .habit-row__grid {
      grid-template-columns: repeat(14, minmax(12px, 1fr));
      width: 100%;
    }

    .heat-cell {
      width: 100%;
      height: 14px;
    }

    .habit-row__actions {
      width: 100%;
      justify-content: space-between;
    }
  }
</style>
