<script lang="ts">
  import {
    Badge,
    Button,
    Card,
    EmptyState,
    Input,
    Modal,
    PageHeader,
    Select,
    Textarea,
  } from '@myland/ui';
  import type { Task, TaskPriority, TaskStatus } from '../lib/api/index.js';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatIsoDate, lastSevenDays } from '../lib/utils/dates.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let statusFilter = $state<'all' | TaskStatus>('all');
  let priorityFilter = $state<'all' | TaskPriority>('all');

  let taskModalOpen = $state(false);
  let newTaskTitle = $state('');
  let newTaskDescription = $state('');
  let newTaskPriority = $state<TaskPriority>('medium');
  let newTaskDueDate = $state('');
  let taskFormError = $state<string | undefined>(undefined);

  let habitModalOpen = $state(false);
  let newHabitName = $state('');
  let newHabitTarget = $state('5');
  let habitFormError = $state<string | undefined>(undefined);

  const weekDays = lastSevenDays();

  const filteredTasks = $derived(
    store.tasks.filter((task) => {
      if (statusFilter !== 'all' && task.status !== statusFilter) return false;
      if (priorityFilter !== 'all' && task.priority !== priorityFilter) return false;
      return true;
    })
  );

  function statusLabel(status: TaskStatus): string {
    if (status === 'in_progress') return 'Devam ediyor';
    if (status === 'done') return 'Tamamlandı';
    return 'Yapılacak';
  }

  function statusTone(status: TaskStatus): 'neutral' | 'accent' | 'success' {
    if (status === 'done') return 'success';
    if (status === 'in_progress') return 'accent';
    return 'neutral';
  }

  function priorityLabel(priority: TaskPriority): string {
    if (priority === 'high') return 'Yüksek';
    if (priority === 'low') return 'Düşük';
    return 'Orta';
  }

  function priorityTone(priority: TaskPriority): 'danger' | 'warning' | 'neutral' {
    if (priority === 'high') return 'danger';
    if (priority === 'medium') return 'warning';
    return 'neutral';
  }

  function nextStatus(status: TaskStatus): TaskStatus {
    if (status === 'todo') return 'in_progress';
    if (status === 'in_progress') return 'done';
    return 'todo';
  }

  function hasHabitLog(habitId: string, isoDate: string): boolean {
    return store.habitLogs.some(
      (log) => log.habit_id === habitId && log.logged_date === isoDate
    );
  }

  function countHabitLogsInWeek(habitId: string): number {
    const validDates = new Set(weekDays.map((d) => d.iso));
    return store.habitLogs.filter(
      (log) => log.habit_id === habitId && validDates.has(log.logged_date)
    ).length;
  }

  async function handleCreateTask(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!newTaskTitle.trim()) {
      taskFormError = 'Görev başlığı zorunludur.';
      return;
    }
    taskFormError = undefined;
    const created = await store.createTask({
      title: newTaskTitle.trim(),
      description: newTaskDescription.trim() || null,
      priority: newTaskPriority,
      due_date: newTaskDueDate || null,
      status: 'todo',
    });
    if (created) {
      newTaskTitle = '';
      newTaskDescription = '';
      newTaskPriority = 'medium';
      newTaskDueDate = '';
      taskModalOpen = false;
    }
  }

  async function handleCycleTask(task: Task): Promise<void> {
    await store.updateTask(task.id, { status: nextStatus(task.status) });
  }

  async function handleCreateHabit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const target = Number.parseInt(newHabitTarget, 10);
    if (!newHabitName.trim()) {
      habitFormError = 'Alışkanlık adı zorunludur.';
      return;
    }
    if (Number.isNaN(target) || target < 1 || target > 7) {
      habitFormError = 'Haftalık hedef 1 ile 7 arasında olmalıdır.';
      return;
    }
    habitFormError = undefined;
    const created = await store.createHabit({
      name: newHabitName.trim(),
      target_per_week: target,
      active: true,
    });
    if (created) {
      newHabitName = '';
      newHabitTarget = '5';
      habitModalOpen = false;
    }
  }
</script>

<PageHeader
  eyebrow="Verimlilik"
  title="Görevler ve alışkanlıklar"
  subtitle="Öncelikli işlerinizi yönetin ve son 7 günlük alışkanlık düzeninizi izleyin."
>
  {#snippet actions()}
    <div class="row-inline">
      <Button
        variant="secondary"
        disabled={store.isOfflineReadOnly}
        title={store.isOfflineReadOnly ? 'Çevrimdışı salt okunur modda kapalı' : 'Yeni alışkanlık ekle'}
        onclick={() => (habitModalOpen = true)}
      >
        Yeni alışkanlık
      </Button>
      <Button
        variant="primary"
        disabled={store.isOfflineReadOnly}
        title={store.isOfflineReadOnly ? 'Çevrimdışı salt okunur modda kapalı' : 'Yeni görev ekle'}
        onclick={() => (taskModalOpen = true)}
      >
        Yeni görev
      </Button>
    </div>
  {/snippet}
</PageHeader>

<div class="stack-lg">
  <Card title="Görev listesi">
    {#snippet headerActions()}
      <Badge tone="neutral" label={`${filteredTasks.length} kayıt`} />
    {/snippet}

    <div class="stack-md">
      <div class="filters">
        <Select
          label="Durum filtresi"
          bind:value={statusFilter}
          options={[
            { value: 'all', label: 'Tüm durumlar' },
            { value: 'todo', label: 'Yapılacak' },
            { value: 'in_progress', label: 'Devam ediyor' },
            { value: 'done', label: 'Tamamlandı' },
          ]}
        />
        <Select
          label="Öncelik filtresi"
          bind:value={priorityFilter}
          options={[
            { value: 'all', label: 'Tüm öncelikler' },
            { value: 'high', label: 'Yüksek' },
            { value: 'medium', label: 'Orta' },
            { value: 'low', label: 'Düşük' },
          ]}
        />
      </div>

      {#if filteredTasks.length === 0}
        <EmptyState
          title="Bu filtreyle eşleşen görev yok"
          description="Filtreleri sıfırlayabilir veya çevrimiçi modda yeni görev ekleyebilirsiniz."
        />
      {:else}
        <ul class="list-plain">
          {#each filteredTasks as task (task.id)}
            <li class="list-row task-row">
              <div class="stack-sm task-row__main">
                <div class="row-inline">
                  <span class="task-title {task.status === 'done' ? 'task-title--done' : ''}">
                    {task.title}
                  </span>
                  <Badge tone={statusTone(task.status)} label={statusLabel(task.status)} />
                  <Badge tone={priorityTone(task.priority)} label={priorityLabel(task.priority)} />
                </div>
                {#if task.description}
                  <p class="text-muted">{task.description}</p>
                {/if}
                <p class="text-label tabular">
                  {task.due_date ? `Son tarih: ${formatIsoDate(task.due_date)}` : 'Son tarih belirtilmedi'}
                </p>
              </div>

              <div class="row-inline">
                <Button
                  variant="secondary"
                  disabled={store.isOfflineReadOnly}
                  onclick={() => handleCycleTask(task)}
                >
                  {task.status === 'done' ? 'Yeniden aç' : 'Durumu ilerlet'}
                </Button>
                <Button
                  variant="secondary"
                  disabled={store.isOfflineReadOnly}
                  onclick={() => store.deleteTask(task.id)}
                >
                  Sil
                </Button>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </Card>

  <Card title="Haftalık alışkanlık takibi" subtitle="Son 7 gün içindeki günlük işaretlemeler">
    {#if store.habits.length === 0}
      <EmptyState
        title="Takip edilen alışkanlık yok"
        description="Düzenli tekrarlamak istediğiniz alışkanlıkları ekleyerek haftalık ilerlemenizi izleyin."
      />
    {:else}
      <div class="habit-table-wrap">
        <table class="habit-table">
          <thead>
            <tr>
              <th scope="col">Alışkanlık</th>
              <th scope="col" class="tabular">Hedef</th>
              {#each weekDays as day (day.iso)}
                <th scope="col" class="habit-day-head">
                  <span>{day.shortLabel}</span>
                  <span class="tabular">{day.dayNumber}</span>
                </th>
              {/each}
              <th scope="col">İşlem</th>
            </tr>
          </thead>
          <tbody>
            {#each store.habits as habit (habit.id)}
              {@const completedCount = countHabitLogsInWeek(habit.id)}
              <tr>
                <td class="habit-name">{habit.name}</td>
                <td class="tabular">
                  <Badge
                    tone={completedCount >= habit.target_per_week ? 'success' : 'neutral'}
                    label={`${completedCount} / ${habit.target_per_week}`}
                  />
                </td>
                {#each weekDays as day (day.iso)}
                  {@const checked = hasHabitLog(habit.id, day.iso)}
                  <td class="habit-cell">
                    <button
                      type="button"
                      class="habit-toggle {checked ? 'habit-toggle--done' : ''}"
                      disabled={store.isOfflineReadOnly || checked}
                      aria-label={`${habit.name} - ${formatIsoDate(day.iso)} ${checked ? 'tamamlandı' : 'işaretle'}`}
                      onclick={() => store.logHabit(habit.id, { logged_date: day.iso })}
                    >
                      {checked ? '✓' : '·'}
                    </button>
                  </td>
                {/each}
                <td>
                  <Button
                    variant="secondary"
                    disabled={store.isOfflineReadOnly}
                    onclick={() => store.deleteHabit(habit.id)}
                  >
                    Sil
                  </Button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </Card>
</div>

<Modal bind:open={taskModalOpen} title="Yeni görev ekle" description="Görev sunucuya kaydedilir ve yerel önbelleğe işlenir.">
  <form id="create-task-form" class="stack-md" onsubmit={handleCreateTask}>
    <Input
      label="Görev başlığı"
      placeholder="Örneğin: Pasaport randevusunu onayla"
      required
      error={taskFormError}
      bind:value={newTaskTitle}
    />
    <Textarea
      label="Açıklama"
      placeholder="İsteğe bağlı ayrıntılar..."
      rows={3}
      bind:value={newTaskDescription}
    />
    <div class="form-grid">
      <Select
        label="Öncelik"
        bind:value={newTaskPriority}
        options={[
          { value: 'low', label: 'Düşük' },
          { value: 'medium', label: 'Orta' },
          { value: 'high', label: 'Yüksek' },
        ]}
      />
      <Input label="Son tarih" type="date" bind:value={newTaskDueDate} />
    </div>
  </form>
  {#snippet footer()}
    <Button variant="secondary" onclick={() => (taskModalOpen = false)}>Vazgeç</Button>
    <Button variant="primary" type="submit" disabled={store.isOfflineReadOnly} onclick={() => {
      const form = document.getElementById('create-task-form') as HTMLFormElement | null;
      form?.requestSubmit();
    }}>
      Kaydet
    </Button>
  {/snippet}
</Modal>

<Modal bind:open={habitModalOpen} title="Yeni alışkanlık ekle" description="Haftalık hedef gün sayısını belirleyin.">
  <form id="create-habit-form" class="stack-md" onsubmit={handleCreateHabit}>
    <Input
      label="Alışkanlık adı"
      placeholder="Örneğin: 30 dakika yürüyüş"
      required
      error={habitFormError}
      bind:value={newHabitName}
    />
    <Select
      label="Haftalık hedef (gün)"
      bind:value={newHabitTarget}
      options={[
        { value: '1', label: 'Haftada 1 gün' },
        { value: '2', label: 'Haftada 2 gün' },
        { value: '3', label: 'Haftada 3 gün' },
        { value: '4', label: 'Haftada 4 gün' },
        { value: '5', label: 'Haftada 5 gün' },
        { value: '6', label: 'Haftada 6 gün' },
        { value: '7', label: 'Her gün (7)' },
      ]}
    />
  </form>
  {#snippet footer()}
    <Button variant="secondary" onclick={() => (habitModalOpen = false)}>Vazgeç</Button>
    <Button variant="primary" disabled={store.isOfflineReadOnly} onclick={() => {
      const form = document.getElementById('create-habit-form') as HTMLFormElement | null;
      form?.requestSubmit();
    }}>
      Kaydet
    </Button>
  {/snippet}
</Modal>

<style>
  .filters {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 260px));
    gap: var(--s-4);
  }

  .task-row {
    align-items: flex-start;
  }

  .task-row__main {
    min-width: 0;
    flex: 1;
  }

  .task-title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .task-title--done {
    text-decoration: line-through;
    color: var(--muted);
  }

  .habit-table-wrap {
    overflow-x: auto;
  }

  .habit-table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--t-body);
  }

  .habit-table th,
  .habit-table td {
    padding: var(--s-3) var(--s-2);
    border-bottom: 1px solid var(--line);
    text-align: left;
    vertical-align: middle;
  }

  .habit-table th {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .habit-day-head {
    text-align: center;
  }

  .habit-day-head span {
    display: block;
    text-align: center;
  }

  .habit-name {
    font-weight: 500;
    color: var(--ink);
  }

  .habit-cell {
    text-align: center;
  }

  .habit-toggle {
    min-width: var(--btn-h);
    min-height: var(--btn-h);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    color: var(--muted);
    font-size: var(--t-body);
    font-weight: 600;
    cursor: pointer;
  }

  .habit-toggle--done {
    background-color: var(--status-success-bg);
    color: var(--status-success-ink);
    border-color: color-mix(in oklab, var(--status-success) 40%, transparent);
  }

  .habit-toggle:disabled {
    cursor: not-allowed;
    opacity: 0.7;
  }

  @media (max-width: 640px) {
    .filters {
      grid-template-columns: 1fr;
    }
  }
</style>
