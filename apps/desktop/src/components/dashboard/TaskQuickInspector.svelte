<script lang="ts">
  import { Badge, Button, Drawer } from '@myland/ui';
  import type { Task, TaskPriority, TaskStatus } from '../../lib/api/index.js';
  import type { MyLandAppStore } from '../../lib/state/appStore.svelte.js';
  import { formatCountdown, formatDateTime, formatIsoDate } from '../../lib/utils/dates.js';

  interface Props {
    store: MyLandAppStore;
    open?: boolean;
    task: Task | null;
    displayCode: string;
  }

  let { store, open = $bindable(false), task, displayCode }: Props = $props();

  const statuses: Array<{ value: TaskStatus; label: string }> = [
    { value: 'todo', label: 'Yapılacak' },
    { value: 'in_progress', label: 'Devam ediyor' },
    { value: 'done', label: 'Tamamlandı' },
  ];

  const priorities: Array<{ value: TaskPriority; label: string }> = [
    { value: 'low', label: 'Düşük' },
    { value: 'medium', label: 'Orta' },
    { value: 'high', label: 'Yüksek' },
  ];

  async function setStatus(status: TaskStatus): Promise<void> {
    if (!task) return;
    await store.updateTask(task.id, { status });
  }

  async function setPriority(priority: TaskPriority): Promise<void> {
    if (!task) return;
    await store.updateTask(task.id, { priority });
  }

  async function handleDelete(): Promise<void> {
    if (!task) return;
    await store.deleteTask(task.id);
    open = false;
  }

  function openTasksView(): void {
    open = false;
    store.navigate('tasks');
  }
</script>

<Drawer
  bind:open
  title={task ? task.title : 'Görev ayrıntısı'}
  subtitle={task ? `${displayCode} · Görev inceleme` : undefined}
  width="440px"
>
  {#if task}
    {@const countdown = formatCountdown(task.due_date)}
    <div class="inspector stack-lg">
      <div class="inspector-badges row-inline">
        <span class="code-chip mono">{displayCode}</span>
        <Badge tone={countdown.tone} label={countdown.label} />
      </div>

      <section class="stack-sm" aria-label="Görev açıklaması">
        <h3 class="inspector-label">Açıklama</h3>
        <p class="inspector-desc">
          {task.description ?? 'Bu görev için ek açıklama girilmemiş.'}
        </p>
      </section>

      <section class="stack-sm" aria-label="Durum güncelleme">
        <h3 class="inspector-label">Durum</h3>
        <div class="option-row">
          {#each statuses as item (item.value)}
            <button
              type="button"
              class="option-btn {task.status === item.value ? 'option-btn--active' : ''}"
              disabled={store.isOfflineReadOnly}
              aria-pressed={task.status === item.value}
              onclick={() => setStatus(item.value)}
            >
              {item.label}
            </button>
          {/each}
        </div>
      </section>

      <section class="stack-sm" aria-label="Öncelik güncelleme">
        <h3 class="inspector-label">Öncelik</h3>
        <div class="option-row">
          {#each priorities as item (item.value)}
            <button
              type="button"
              class="option-btn {task.priority === item.value ? 'option-btn--active' : ''}"
              disabled={store.isOfflineReadOnly}
              aria-pressed={task.priority === item.value}
              onclick={() => setPriority(item.value)}
            >
              {item.label}
            </button>
          {/each}
        </div>
      </section>

      <dl class="meta-grid">
        <div class="meta-row">
          <dt>Son tarih</dt>
          <dd class="tabular">{formatIsoDate(task.due_date)}</dd>
        </div>
        <div class="meta-row">
          <dt>Son güncelleme</dt>
          <dd class="tabular">{formatDateTime(task.updated_at)}</dd>
        </div>
        <div class="meta-row">
          <dt>Oluşturulma</dt>
          <dd class="tabular">{formatDateTime(task.created_at)}</dd>
        </div>
      </dl>

      {#if store.isOfflineReadOnly}
        <p class="offline-note">
          Çevrimdışı salt okunur modda durum ve öncelik güncellemeleri kilitlidir.
        </p>
      {/if}
    </div>
  {/if}

  {#snippet footer()}
    {#if task}
      <Button
        variant="secondary"
        disabled={store.isOfflineReadOnly}
        onclick={handleDelete}
      >
        Sil
      </Button>
      <Button variant="primary" onclick={openTasksView}>
        Görevlere git
      </Button>
    {/if}
  {/snippet}
</Drawer>

<style>
  .code-chip {
    display: inline-flex;
    align-items: center;
    padding: 2px var(--s-2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-label);
    font-weight: 600;
  }

  .inspector-label {
    font-size: var(--t-label);
    font-weight: 600;
    color: var(--muted);
  }

  .inspector-desc {
    font-size: var(--t-body);
    line-height: var(--lh-body);
    color: var(--ink);
  }

  .option-row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--s-2);
  }

  .option-btn {
    min-height: var(--btn-h);
    padding: 0 var(--s-2);
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-small);
    font-weight: 500;
    cursor: pointer;
  }

  .option-btn:hover:not(:disabled) {
    color: var(--ink);
    background-color: var(--hover-bg);
  }

  .option-btn--active {
    background-color: var(--action-soft);
    color: var(--ink);
    border-color: var(--action);
  }

  .option-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .meta-grid {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    margin: 0;
    padding-top: var(--s-4);
    border-top: 1px solid var(--line);
  }

  .meta-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    font-size: var(--t-small);
  }

  .meta-row dt {
    color: var(--muted);
  }

  .meta-row dd {
    margin: 0;
    color: var(--ink);
    font-weight: 500;
  }

  .offline-note {
    font-size: var(--t-small);
    color: var(--status-warning-ink);
  }
</style>
