<script lang="ts">
  import { Badge, Button, Card, EmptyState } from '@myland/ui';
  import DashboardCharts from '../components/dashboard/DashboardCharts.svelte';
  import HabitHeatmapStrip from '../components/dashboard/HabitHeatmapStrip.svelte';
  import QuickCaptureBar from '../components/dashboard/QuickCaptureBar.svelte';
  import TaskQuickInspector from '../components/dashboard/TaskQuickInspector.svelte';
  import UrgentRadar from '../components/dashboard/UrgentRadar.svelte';
  import ServiceIcon from '../lib/components/ServiceIcon.svelte';
  import type { Task, TaskPriority, TaskStatus } from '../lib/api/index.js';
  import { defaultModuleRegistry } from '../lib/modules/registry.js';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import {
    buildUrgentRadar,
    computeCashflowMetrics,
    computeHabitKpi,
    computeTaskKpi,
    formatTaskCode,
    stripMarkdownExcerpt,
  } from '../lib/utils/dashboard.js';
  import {
    formatCountdown,
    formatDateTime,
    formatRelativeTime,
  } from '../lib/utils/dates.js';
  import { formatMoney } from '../lib/utils/money.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  type FocusTab = 'all' | 'tasks' | 'habits';
  let focusTab = $state<FocusTab>('all');

  let inspectorOpen = $state(false);
  let inspectedTaskId = $state<string | null>(null);

  const taskKpi = $derived(computeTaskKpi(store.tasks));
  const habitKpi = $derived(computeHabitKpi(store.habits, store.habitLogs));
  const cashflow = $derived(computeCashflowMetrics(store.transactions, store.subscriptions));
  const radar45 = $derived(buildUrgentRadar(store.tasks, store.subscriptions, store.documents, 45));
  const radar30 = $derived(radar45.filter((item) => item.daysRemaining <= 30));
  const radar14NonTask = $derived(
    radar45.filter((item) => item.module !== 'tasks' && item.daysRemaining <= 14)
  );
  const nearestRadar = $derived(radar30[0] ?? radar45[0] ?? null);

  const orderedTasks = $derived.by(() => {
    const priorityRank: Record<TaskPriority, number> = { high: 0, medium: 1, low: 2 };
    const statusRank: Record<TaskStatus, number> = { in_progress: 0, todo: 1, done: 2 };
    return [...store.tasks].sort((a, b) => {
      if (statusRank[a.status] !== statusRank[b.status]) {
        return statusRank[a.status] - statusRank[b.status];
      }
      if (priorityRank[a.priority] !== priorityRank[b.priority]) {
        return priorityRank[a.priority] - priorityRank[b.priority];
      }
      return (a.due_date ?? '9999-12-31').localeCompare(b.due_date ?? '9999-12-31');
    });
  });

  const taskCodeMap = $derived.by(() => {
    const map = new Map<string, string>();
    orderedTasks.forEach((task, idx) => {
      map.set(task.id, formatTaskCode(idx));
    });
    return map;
  });

  const focusTasks = $derived(
    orderedTasks.filter((t) => t.status !== 'done').slice(0, 6)
  );

  const inspectedTask = $derived(
    store.tasks.find((t) => t.id === inspectedTaskId) ?? null
  );

  const inspectedCode = $derived(
    inspectedTask ? taskCodeMap.get(inspectedTask.id) ?? 'ML-00' : 'ML-00'
  );

  const recentNotes = $derived(store.notes.slice(0, 3));
  const allServices = defaultModuleRegistry.listAll();
  const totalCachedRecords = $derived(
    store.tasks.length +
      store.habits.length +
      store.notes.length +
      store.transactions.length +
      store.subscriptions.length +
      store.documents.length
  );

  function nextTaskStatus(status: TaskStatus): TaskStatus {
    if (status === 'todo') return 'in_progress';
    if (status === 'in_progress') return 'done';
    return 'todo';
  }

  function statusAriaLabel(task: Task): string {
    if (task.status === 'todo') return `${task.title}: devam ediyor olarak işaretle`;
    if (task.status === 'in_progress') return `${task.title}: tamamlandı olarak işaretle`;
    return `${task.title}: yeniden aç`;
  }

  function priorityBars(priority: TaskPriority): number {
    if (priority === 'high') return 3;
    if (priority === 'medium') return 2;
    return 1;
  }

  function priorityTitle(priority: TaskPriority): string {
    if (priority === 'high') return 'Yüksek öncelik';
    if (priority === 'medium') return 'Orta öncelik';
    return 'Düşük öncelik';
  }

  async function advanceTaskInline(event: MouseEvent, task: Task): Promise<void> {
    event.stopPropagation();
    await store.updateTask(task.id, { status: nextTaskStatus(task.status) });
  }

  function openInspector(task: Task): void {
    inspectedTaskId = task.id;
    inspectorOpen = true;
  }

  function openNote(noteId: string): void {
    store.selectNote(noteId, true);
    store.navigate('notes');
  }
</script>

<div class="dashboard stack-lg">
  <header class="briefing">
    <div class="briefing__text">
      <h1 class="briefing__title">Kişisel komuta merkezi</h1>
      <p class="briefing__summary tabular">
        {taskKpi.openCount} açık odak görevi, bugün bekleyen {habitKpi.pendingTodayCount} alışkanlık
        ve 14 gün içinde {radar14NonTask.length} yaklaşan ödeme veya belge kaydı var.
      </p>
    </div>
    {#if store.showShortcutHints}
      <div class="briefing__shortcuts" aria-hidden="true">
        <span class="shortcut-chip"><kbd class="mono">C</kbd> Hızlı ekle</span>
        <span class="shortcut-chip"><kbd class="mono">[</kbd> Menü</span>
        <span class="shortcut-chip"><kbd class="mono">G T</kbd> Görevler</span>
        <span class="shortcut-chip"><kbd class="mono">M</kbd> Kısayolları gizle</span>
      </div>
    {/if}
  </header>

  <QuickCaptureBar {store} />

  <section class="grid-stats" aria-label="Temel göstergeler">
    <Card title="Görev odağı">
      <div class="kpi-block">
        <div class="kpi-headline">
          <span class="stat-value tabular">{taskKpi.openCount}</span>
          <span class="kpi-sub tabular">açık · %{taskKpi.completionPercent}</span>
        </div>
        <p class="text-label tabular">
          Bugün biten: {taskKpi.completedToday} · Yüksek öncelik: {taskKpi.highPriorityOpen}
        </p>
        <div class="kpi-bar" aria-hidden="true">
          <div
            class="kpi-bar__fill kpi-bar__fill--action"
            style:width={`${taskKpi.completionPercent}%`}
          ></div>
        </div>
      </div>
    </Card>

    <Card title="Alışkanlık disiplini">
      <div class="kpi-block">
        <div class="kpi-headline">
          <span class="stat-value tabular">{habitKpi.longestCurrentStreak}</span>
          <span class="kpi-sub">gün seri</span>
        </div>
        <p class="text-label tabular">
          Bugün: {habitKpi.completedTodayCount}/{habitKpi.activeCount} alışkanlık
        </p>
        <div class="kpi-heat-strip" role="img" aria-label="Son 7 gün alışkanlık aktivitesi">
          {#each habitKpi.last7Days as day (day.iso)}
            <span
              class="kpi-heat-block kpi-heat-block--{day.level}"
              title={`${day.fullLabel}: ${day.completedCount} alışkanlık`}
            ></span>
          {/each}
        </div>
      </div>
    </Card>

    <Card title="Aylık net nakit akışı">
      <div class="kpi-block">
        <div class="kpi-headline">
          <span class="stat-value tabular">
            {formatMoney({
              minor_units: cashflow.primaryTry.net_minor_units,
              currency: 'TRY',
            })}
          </span>
        </div>
        <p class="text-label tabular">
          Harcama oranı %{cashflow.spendPercent}
          {#if cashflow.secondaryCurrencies.length > 0}
            · {cashflow.secondaryCurrencies
              .map((c) => formatMoney({ minor_units: c.net_minor_units, currency: c.currency }))
              .join(' · ')}
          {/if}
        </p>
        <div class="kpi-bar kpi-bar--split" aria-hidden="true">
          <div
            class="kpi-bar__fill kpi-bar__fill--expense"
            style:width={`${cashflow.spendPercent}%`}
          ></div>
          <div
            class="kpi-bar__fill kpi-bar__fill--income"
            style:width={`${cashflow.savingsPercent}%`}
          ></div>
        </div>
      </div>
    </Card>

    <Card title="Kritik tarih radarı">
      <div class="kpi-block">
        <div class="kpi-headline">
          <span class="stat-value tabular">{radar30.length}</span>
          <span class="kpi-sub">30 gün içinde</span>
        </div>
        {#if nearestRadar}
          <div class="kpi-radar-foot">
            <span class="kpi-radar-name">{nearestRadar.title}</span>
            <Badge
              tone={nearestRadar.tone}
              label={nearestRadar.daysRemaining <= 0
                ? 'Bugün'
                : `${nearestRadar.daysRemaining} gün`}
            />
          </div>
        {:else}
          <p class="text-label">Yaklaşan kritik tarih bulunmuyor.</p>
        {/if}
      </div>
    </Card>
  </section>

  <section class="grid-command" aria-label="Operasyon ve takip panelleri">
    <div class="col-span-8 stack-lg">
      <Card
        title="Bugünün odak kuyruğu"
        subtitle="Satır içi durum ilerletme veya ayrıntı çekmecesi"
      >
        {#snippet headerActions()}
          <Button variant="secondary" onclick={() => store.navigate('tasks')}>
            Görevlere git
          </Button>
        {/snippet}

        <div class="stack-md">
          <div class="focus-toolbar">
            <div class="seg-tabs" role="tablist" aria-label="Odak görünümü">
              <button
                type="button"
                role="tab"
                aria-selected={focusTab === 'tasks'}
                class="seg-tab {focusTab === 'tasks' ? 'seg-tab--active' : ''}"
                onclick={() => (focusTab = 'tasks')}
              >
                Öncelikli Görevler
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={focusTab === 'habits'}
                class="seg-tab {focusTab === 'habits' ? 'seg-tab--active' : ''}"
                onclick={() => (focusTab = 'habits')}
              >
                Alışkanlıklar
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={focusTab === 'all'}
                class="seg-tab {focusTab === 'all' ? 'seg-tab--active' : ''}"
                onclick={() => (focusTab = 'all')}
              >
                Tümü
              </button>
            </div>
          </div>
          {#if focusTab === 'tasks' || focusTab === 'all'}
            {#if focusTasks.length === 0}
              <EmptyState
                title="Açık odak görevi bulunmuyor"
                description="Yukarıdaki hızlı yakalama çubuğundan yeni bir görev ekleyebilirsiniz."
              />
            {:else}
              <ul class="task-queue">
                {#each focusTasks as task (task.id)}
                  {@const code = taskCodeMap.get(task.id) ?? 'ML-00'}
                  {@const countdown = formatCountdown(task.due_date)}
                  {@const bars = priorityBars(task.priority)}
                  <li class="task-queue__item">
                    <div class="task-queue__row">
                      <button
                        type="button"
                        class="status-btn status-btn--{task.status}"
                        disabled={store.isOfflineReadOnly}
                        aria-label={statusAriaLabel(task)}
                        title={store.isOfflineReadOnly
                          ? 'Çevrimdışı salt okunur modda kapalı'
                          : statusAriaLabel(task)}
                        onclick={(e) => advanceTaskInline(e, task)}
                      >
                        <svg width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden="true">
                          {#if task.status === 'todo'}
                            <circle cx="9" cy="9" r="6.5" stroke="currentColor" stroke-width="1.6" />
                          {:else if task.status === 'in_progress'}
                            <circle cx="9" cy="9" r="6.5" stroke="currentColor" stroke-width="1.6" />
                            <path d="M9 2.5A6.5 6.5 0 0 1 15.5 9H9V2.5Z" fill="currentColor" />
                          {:else}
                            <circle cx="9" cy="9" r="6.5" fill="currentColor" />
                            <path
                              d="M6.2 9.2L8.1 11.1L12.1 7.1"
                              stroke="var(--card)"
                              stroke-width="1.8"
                              stroke-linecap="round"
                              stroke-linejoin="round"
                            />
                          {/if}
                        </svg>
                      </button>

                      <button
                        type="button"
                        class="task-select-btn"
                        onclick={() => openInspector(task)}
                      >
                        <span class="task-code mono">{code}</span>
                        <span class="task-title">{task.title}</span>

                        <span class="task-meta-right">
                          <span
                            class="priority-signal priority-signal--{task.priority}"
                            title={priorityTitle(task.priority)}
                            aria-label={priorityTitle(task.priority)}
                          >
                            <svg width="16" height="14" viewBox="0 0 16 14" aria-hidden="true">
                              <rect x="1" y="8" width="3" height="5" rx="1" fill="currentColor" opacity={bars >= 1 ? 1 : 0.25} />
                              <rect x="6" y="5" width="3" height="8" rx="1" fill="currentColor" opacity={bars >= 2 ? 1 : 0.25} />
                              <rect x="11" y="1" width="3" height="12" rx="1" fill="currentColor" opacity={bars >= 3 ? 1 : 0.25} />
                            </svg>
                          </span>
                          <Badge tone={countdown.tone} label={countdown.label} />
                        </span>
                      </button>
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
          {/if}

          {#if focusTab === 'all'}
            <div class="section-divider">
              <HabitHeatmapStrip {store} />
            </div>
          {:else if focusTab === 'habits'}
            <HabitHeatmapStrip {store} />
          {/if}
        </div>
      </Card>

      <DashboardCharts {store} {cashflow} />
    </div>

    <div class="col-span-4 stack-lg">
      <UrgentRadar {store} items={radar45} />

      <Card title="Bilgi kasasından" subtitle="Sabitlenen ve son güncellenen notlar">
        {#snippet headerActions()}
          <Button variant="secondary" onclick={() => store.navigate('notes')}>
            Notlara git
          </Button>
        {/snippet}

        {#if recentNotes.length === 0}
          <EmptyState
            title="Henüz not eklenmedi"
            description="Kişisel bilgi kasası notlarınızı Markdown biçiminde saklar."
          />
        {:else}
          <ul class="note-preview-list">
            {#each recentNotes as note (note.id)}
              <li class="note-preview-entry">
                <button
                  type="button"
                  class="note-preview-btn"
                  onclick={() => openNote(note.id)}
                >
                  <span class="note-preview__top">
                    <span class="note-preview__title">
                      {#if note.pinned}
                        <span class="pin-mark" aria-label="Sabitlenmiş not">
                          <ServiceIcon name="pin" size={14} />
                        </span>
                      {/if}
                      <span class="note-preview__title-text">{note.title}</span>
                    </span>
                    <span class="note-preview__age text-label tabular">
                      {formatRelativeTime(note.updated_at)}
                    </span>
                  </span>

                  <span class="note-preview__excerpt">
                    {stripMarkdownExcerpt(note.content_markdown, 118)}
                  </span>

                  {#if note.tags.length > 0}
                    <span class="note-preview__tags">
                      {#each note.tags.slice(0, 3) as tag (tag)}
                        <span class="tag-chip">#{tag}</span>
                      {/each}
                    </span>
                  {/if}
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </Card>

      <Card title="Sistem ve hızlı hizmetler">
        <div class="stack-md">
          <dl class="telemetry-list">
            <div class="telemetry-row">
              <dt>Yerel önbellek</dt>
              <dd class="tabular">{totalCachedRecords} kayıt</dd>
            </div>
            <div class="telemetry-row">
              <dt>Son eşitleme</dt>
              <dd class="tabular">{formatDateTime(store.syncStatus.last_synced_at)}</dd>
            </div>
            <div class="telemetry-row">
              <dt>Bağlantı modu</dt>
              <dd>{store.isOnline ? 'Çevrimiçi (Yazma açık)' : 'Çevrimdışı (Salt okunur)'}</dd>
            </div>
          </dl>

          <div class="service-chips">
            {#each allServices as service (service.id)}
              <button
                type="button"
                class="service-chip"
                onclick={() => store.navigate(service.route)}
              >
                <ServiceIcon name={service.icon} size={16} />
                <span>{service.name.split(' ')[0]}</span>
              </button>
            {/each}
          </div>
        </div>
      </Card>
    </div>
  </section>
</div>

<TaskQuickInspector
  {store}
  bind:open={inspectorOpen}
  task={inspectedTask}
  displayCode={inspectedCode}
/>

<style>
  .briefing {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-4);
  }

  .briefing__text {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    min-width: 0;
  }

  .briefing__title {
    font-size: var(--t-h2);
    font-weight: 600;
    line-height: var(--lh-tight);
    color: var(--ink);
  }

  .briefing__summary {
    font-size: var(--t-body);
    color: var(--muted);
  }

  .briefing__shortcuts {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s-3);
  }

  .shortcut-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    font-size: var(--t-label);
    color: var(--muted);
  }

  .shortcut-chip kbd {
    padding: 2px 6px;
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--ink);
    font-size: var(--t-label);
  }

  .kpi-block {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
  }

  .kpi-headline {
    display: flex;
    align-items: baseline;
    gap: var(--s-2);
    flex-wrap: wrap;
  }

  .kpi-sub {
    font-size: var(--t-small);
    color: var(--muted);
  }

  .kpi-bar {
    width: 100%;
    height: 6px;
    border-radius: 3px;
    background-color: var(--chart-bar-bg);
    overflow: hidden;
    display: flex;
  }

  .kpi-bar--split {
    gap: 2px;
  }

  .kpi-bar__fill {
    height: 100%;
    border-radius: 3px;
  }

  .kpi-bar__fill--action {
    background-color: var(--action);
  }

  .kpi-bar__fill--income {
    background-color: var(--chart-income);
  }

  .kpi-bar__fill--expense {
    background-color: var(--chart-expense);
  }

  .kpi-heat-strip {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 4px;
  }

  .kpi-heat-block {
    height: 12px;
    border-radius: 3px;
    border: 1px solid var(--line);
  }

  .kpi-heat-block--0 {
    background-color: var(--heat-0);
  }

  .kpi-heat-block--1 {
    background-color: var(--heat-1);
    border-color: transparent;
  }

  .kpi-heat-block--2 {
    background-color: var(--heat-2);
    border-color: transparent;
  }

  .kpi-heat-block--3 {
    background-color: var(--heat-3);
    border-color: transparent;
  }

  .kpi-radar-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    min-width: 0;
  }

  .kpi-radar-name {
    font-size: var(--t-small);
    color: var(--ink);
    font-weight: 500;
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .focus-toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    min-width: 0;
  }

  .seg-tabs {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    padding: 2px;
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    max-width: 100%;
  }

  .seg-tab {
    min-height: var(--btn-h);
    padding: 0 var(--s-3);
    border-radius: var(--r-sm);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .seg-tab:hover {
    color: var(--ink);
  }

  .seg-tab--active {
    background-color: var(--card-elevated);
    color: var(--ink);
    border-color: var(--line-strong);
  }

  .task-queue {
    list-style: none;
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
  }

  .task-queue__item {
    border-bottom: 1px solid var(--line);
  }

  .task-queue__item:last-child {
    border-bottom: none;
  }

  .task-queue__row {
    display: flex;
    align-items: center;
    gap: var(--s-1);
    min-height: var(--row-h, 44px);
    min-width: 0;
    max-width: 100%;
  }

  .status-btn {
    flex-shrink: 0;
    width: var(--btn-h);
    height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--r-sm);
    border: 1px solid transparent;
    background-color: transparent;
    cursor: pointer;
  }

  .status-btn--todo {
    color: var(--muted);
  }

  .status-btn--in_progress {
    color: var(--action);
  }

  .status-btn--done {
    color: var(--status-success);
  }

  .status-btn:hover:not(:disabled) {
    background-color: var(--hover-bg);
    border-color: var(--line);
  }

  .status-btn:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .task-select-btn {
    flex: 1;
    min-width: 0;
    min-height: var(--row-h, 44px);
    display: flex;
    align-items: center;
    gap: var(--s-3);
    padding: var(--s-1) var(--s-2);
    border: none;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }

  .task-select-btn:hover {
    background-color: var(--hover-bg);
  }

  .task-code {
    font-size: var(--t-label);
    color: var(--muted);
    flex-shrink: 0;
  }

  .task-title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .task-meta-right {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    flex-shrink: 0;
  }

  .priority-signal {
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .priority-signal--high {
    color: var(--status-danger-ink);
  }

  .priority-signal--medium {
    color: var(--status-warning-ink);
  }

  .priority-signal--low {
    color: var(--muted);
  }

  .section-divider {
    padding-top: var(--s-4);
    border-top: 1px solid var(--line);
  }

  .note-preview-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
  }

  .note-preview-entry {
    border-bottom: 1px solid var(--line);
  }

  .note-preview-entry:last-child {
    border-bottom: none;
  }

  .note-preview-btn {
    width: 100%;
    min-height: var(--btn-h);
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    padding: var(--s-3) var(--s-2);
    border: none;
    border-radius: var(--r-sm);
    background-color: transparent;
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }

  .note-preview-btn:hover {
    background-color: var(--hover-bg);
  }

  .note-preview__top {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
  }

  .note-preview__title {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
    flex: 1;
    min-width: 0;
  }

  .note-preview__title-text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .note-preview__age {
    white-space: nowrap;
    flex-shrink: 0;
  }

  .pin-mark {
    display: inline-flex;
    color: var(--action);
    flex-shrink: 0;
  }

  .note-preview__excerpt {
    font-size: var(--t-small);
    line-height: 1.45;
    color: var(--muted);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .note-preview__tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s-1);
    margin-top: 2px;
  }

  .tag-chip {
    font-size: var(--t-label);
    color: var(--muted);
    padding: 1px var(--s-2);
    border-radius: var(--r-sm);
    background-color: var(--surface);
    border: 1px solid var(--line);
  }

  .telemetry-list {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    margin: 0;
  }

  .telemetry-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding-bottom: var(--s-2);
    border-bottom: 1px solid var(--line);
    font-size: var(--t-small);
  }

  .telemetry-row:last-child {
    padding-bottom: 0;
    border-bottom: none;
  }

  .telemetry-row dt {
    color: var(--muted);
  }

  .telemetry-row dd {
    margin: 0;
    color: var(--ink);
    font-weight: 500;
  }

  .service-chips {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-2);
    padding-top: var(--s-3);
    border-top: 1px solid var(--line);
  }

  .service-chip {
    min-height: var(--btn-h);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s-2);
    padding: 0 var(--s-3);
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--ink);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
  }

  .service-chip:hover {
    background-color: var(--hover-bg);
    border-color: var(--action);
  }
</style>
