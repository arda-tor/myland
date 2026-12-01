<script lang="ts">
  import { Badge, Button, Card, EmptyState, PageHeader } from '@myland/ui';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatCountdown, formatIsoDate } from '../lib/utils/dates.js';
  import { formatMoney } from '../lib/utils/money.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  const summary = $derived(store.dashboard);
  const openTasks = $derived(
    store.tasks.filter((task) => task.status !== 'done').slice(0, 5)
  );
  const recentNotes = $derived(store.notes.slice(0, 4));
  const upcomingSubs = $derived(
    store.subscriptions.filter((sub) => sub.active).slice(0, 4)
  );
  const expiringDocs = $derived(
    store.documents.filter((doc) => doc.expires_on !== null).slice(0, 4)
  );

  function priorityLabel(priority: string): string {
    if (priority === 'high') return 'Yüksek';
    if (priority === 'low') return 'Düşük';
    return 'Orta';
  }

  function priorityTone(priority: string): 'danger' | 'warning' | 'neutral' {
    if (priority === 'high') return 'danger';
    if (priority === 'medium') return 'warning';
    return 'neutral';
  }
</script>

<PageHeader
  eyebrow="Ana Panel"
  title="Kişisel özet"
  subtitle="Görevler, notlar, aylık finans durumu ve yaklaşan belge tarihleri tek ekranda."
>
  {#snippet actions()}
    <Button variant="secondary" onclick={() => store.navigate('services')}>
      Tüm hizmetler
    </Button>
  {/snippet}
</PageHeader>

<section class="grid-stats" aria-label="Özet istatistikler">
  <Card title="Açık görevler">
    <p class="stat-value tabular">{summary?.open_tasks_count ?? 0}</p>
    <p class="stat-label tabular">
      Bugün tamamlanan: {summary?.completed_tasks_today ?? 0}
    </p>
  </Card>

  <Card title="Haftalık alışkanlık">
    <p class="stat-value tabular">{summary?.habit_logs_this_week ?? 0}</p>
    <p class="stat-label tabular">
      Aktif alışkanlık: {summary?.active_habits_count ?? 0}
    </p>
  </Card>

  <Card title="Bilgi kasası">
    <p class="stat-value tabular">{summary?.total_notes_count ?? 0}</p>
    <p class="stat-label tabular">
      Sabitlenmiş not: {summary?.pinned_notes_count ?? 0}
    </p>
  </Card>

  <Card title="Belge arşivi">
    <p class="stat-value tabular">{summary?.total_documents_count ?? 0}</p>
    <p class="stat-label tabular">
      30 gün içinde dolan: {summary?.expiring_documents_count ?? 0}
    </p>
  </Card>
</section>

<section class="grid-two" aria-label="Modül özetleri">
  <Card title="Bugünkü görevler ve alışkanlıklar">
    {#snippet headerActions()}
      <Button variant="secondary" onclick={() => store.navigate('tasks')}>Aç</Button>
    {/snippet}

    {#if openTasks.length === 0}
      <EmptyState
        title="Açık görev bulunmuyor"
        description="Yeni bir görev eklemek için Görevler hizmetini açabilirsiniz."
      />
    {:else}
      <ul class="list-plain">
        {#each openTasks as task (task.id)}
          <li class="list-row">
            <div class="stack-sm">
              <span class="item-title">{task.title}</span>
              <span class="text-label tabular">
                {task.due_date ? `Son tarih: ${formatIsoDate(task.due_date)}` : 'Son tarih yok'}
              </span>
            </div>
            <Badge tone={priorityTone(task.priority)} label={priorityLabel(task.priority)} />
          </li>
        {/each}
      </ul>
    {/if}
  </Card>

  <Card title="Bu ayki finans özeti ve abonelikler">
    {#snippet headerActions()}
      <Button variant="secondary" onclick={() => store.navigate('finance')}>Aç</Button>
    {/snippet}

    <div class="stack-md">
      {#if !summary || summary.monthly_finance.length === 0}
        <p class="text-muted">Bu ay için kayıtlı finans hareketi bulunmuyor.</p>
      {:else}
        <ul class="list-plain">
          {#each summary.monthly_finance as totals (totals.currency)}
            <li class="list-row">
              <div class="stack-sm">
                <span class="item-title">{totals.currency} Net bakiye</span>
                <span class="text-label tabular">
                  Gelir: {formatMoney({ minor_units: totals.income_minor_units, currency: totals.currency })}
                  · Gider: {formatMoney({ minor_units: totals.expense_minor_units, currency: totals.currency })}
                </span>
              </div>
              <span class="amount-strong tabular">
                {formatMoney({ minor_units: totals.net_minor_units, currency: totals.currency })}
              </span>
            </li>
          {/each}
        </ul>
      {/if}

      {#if upcomingSubs.length > 0}
        <div class="sub-divider">
          <p class="text-label">Yaklaşan abonelikler</p>
          <ul class="list-plain">
            {#each upcomingSubs as sub (sub.id)}
              <li class="list-row">
                <div class="stack-sm">
                  <span class="item-title">{sub.name}</span>
                  <span class="text-label tabular">
                    Yenileme: {formatIsoDate(sub.next_renewal_date)}
                  </span>
                </div>
                <span class="tabular">{formatMoney(sub.amount)}</span>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>
  </Card>

  <Card title="Son notlar">
    {#snippet headerActions()}
      <Button variant="secondary" onclick={() => store.navigate('notes')}>Aç</Button>
    {/snippet}

    {#if recentNotes.length === 0}
      <EmptyState
        title="Henüz not eklenmedi"
        description="Kişisel bilgi kasası notlarınızı Markdown biçiminde saklar."
      />
    {:else}
      <ul class="list-plain">
        {#each recentNotes as note (note.id)}
          <li class="list-row">
            <div class="stack-sm">
              <span class="item-title">{note.title}</span>
              <span class="text-label">
                {note.tags.length > 0 ? note.tags.join(' · ') : 'Etiketsiz'}
              </span>
            </div>
            {#if note.pinned}
              <Badge tone="accent" label="Sabit" />
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </Card>

  <Card title="Süresi yaklaşan belgeler">
    {#snippet headerActions()}
      <Button variant="secondary" onclick={() => store.navigate('documents')}>Aç</Button>
    {/snippet}

    {#if expiringDocs.length === 0}
      <EmptyState
        title="Süreli belge kaydı yok"
        description="Garanti, sözleşme veya kimlik belgelerinize geçerlilik tarihi ekleyebilirsiniz."
      />
    {:else}
      <ul class="list-plain">
        {#each expiringDocs as doc (doc.id)}
          {@const countdown = formatCountdown(doc.expires_on)}
          <li class="list-row">
            <div class="stack-sm">
              <span class="item-title">{doc.title}</span>
              <span class="text-label tabular">
                {doc.category} · {formatIsoDate(doc.expires_on)}
              </span>
            </div>
            <Badge tone={countdown.tone} label={countdown.label} />
          </li>
        {/each}
      </ul>
    {/if}
  </Card>
</section>

<style>
  .item-title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .amount-strong {
    font-size: var(--t-body);
    font-weight: 600;
    color: var(--ink);
  }

  .sub-divider {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    padding-top: var(--s-4);
    border-top: 1px solid var(--line);
  }
</style>
