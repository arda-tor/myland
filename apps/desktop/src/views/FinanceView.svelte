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
  import type { BillingCycle, TransactionKind } from '../lib/api/index.js';
  import type { MyLandAppStore } from '../lib/state/appStore.svelte.js';
  import { formatCountdown, formatIsoDate, todayIsoDate } from '../lib/utils/dates.js';
  import { formatMoney, parseMinorUnits, type Currency } from '../lib/utils/money.js';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let kindFilter = $state<'all' | TransactionKind>('all');
  let currencyFilter = $state<'all' | Currency>('all');

  let txModalOpen = $state(false);
  let txKind = $state<TransactionKind>('expense');
  let txCurrency = $state<Currency>('TRY');
  let txAmountInput = $state('');
  let txCategory = $state('');
  let txDescription = $state('');
  let txDate = $state(todayIsoDate());
  let txError = $state<string | undefined>(undefined);

  let subModalOpen = $state(false);
  let subName = $state('');
  let subCurrency = $state<Currency>('TRY');
  let subAmountInput = $state('');
  let subCycle = $state<BillingCycle>('monthly');
  let subRenewalDate = $state(todayIsoDate());
  let subNotes = $state('');
  let subError = $state<string | undefined>(undefined);

  const filteredTransactions = $derived(
    store.transactions.filter((tx) => {
      if (kindFilter !== 'all' && tx.kind !== kindFilter) return false;
      if (currencyFilter !== 'all' && tx.amount.currency !== currencyFilter) return false;
      return true;
    })
  );

  const monthlyTotals = $derived(store.dashboard?.monthly_finance ?? []);

  async function handleCreateTransaction(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const minor = parseMinorUnits(txAmountInput);
    if (minor === null || minor <= 0) {
      txError = 'Geçerli ve sıfırdan büyük bir tutar girin (ör. 1250,50).';
      return;
    }
    if (!txCategory.trim()) {
      txError = 'Kategori alanı zorunludur.';
      return;
    }
    txError = undefined;
    const created = await store.createTransaction({
      kind: txKind,
      amount: { minor_units: minor, currency: txCurrency },
      category: txCategory.trim(),
      description: txDescription.trim(),
      occurred_on: txDate || todayIsoDate(),
    });
    if (created) {
      txAmountInput = '';
      txCategory = '';
      txDescription = '';
      txDate = todayIsoDate();
      txModalOpen = false;
    }
  }

  async function handleCreateSubscription(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const minor = parseMinorUnits(subAmountInput);
    if (!subName.trim()) {
      subError = 'Abonelik adı zorunludur.';
      return;
    }
    if (minor === null || minor <= 0) {
      subError = 'Geçerli bir tutar girin (ör. 599,00).';
      return;
    }
    subError = undefined;
    const created = await store.createSubscription({
      name: subName.trim(),
      amount: { minor_units: minor, currency: subCurrency },
      billing_cycle: subCycle,
      next_renewal_date: subRenewalDate || todayIsoDate(),
      active: true,
      notes: subNotes.trim() || null,
    });
    if (created) {
      subName = '';
      subAmountInput = '';
      subNotes = '';
      subRenewalDate = todayIsoDate();
      subModalOpen = false;
    }
  }
</script>

<PageHeader
  eyebrow="Finansal Takip"
  title="Finans ve abonelikler"
  subtitle="TRY, USD ve EUR gelir-gider kayıtlarını kuruş hassasiyetinde izleyin, abonelik yenilemelerini kaçırmayın."
>
  {#snippet actions()}
    <div class="row-inline">
      <Button
        variant="secondary"
        disabled={store.isOfflineReadOnly}
        onclick={() => (subModalOpen = true)}
      >
        Yeni abonelik
      </Button>
      <Button
        variant="primary"
        disabled={store.isOfflineReadOnly}
        onclick={() => (txModalOpen = true)}
      >
        Yeni hareket
      </Button>
    </div>
  {/snippet}
</PageHeader>

<div class="stack-lg">
  <section class="finance-summary" aria-label="Aylık bakiye özeti">
    {#if monthlyTotals.length === 0}
      <Card title="Bu ayın özeti">
        <p class="text-muted">Bu ay için kayıtlı gelir veya gider bulunmuyor.</p>
      </Card>
    {:else}
      {#each monthlyTotals as total (total.currency)}
        <Card title={`${total.currency} aylık bakiye`}>
          <p class="stat-value tabular">
            {formatMoney({ minor_units: total.net_minor_units, currency: total.currency })}
          </p>
          <p class="stat-label tabular">
            Gelir: {formatMoney({ minor_units: total.income_minor_units, currency: total.currency })}
            · Gider: {formatMoney({ minor_units: total.expense_minor_units, currency: total.currency })}
          </p>
        </Card>
      {/each}
    {/if}
  </section>

  <Card title="Gelir ve gider hareketleri">
    {#snippet headerActions()}
      <Badge tone="neutral" label={`${filteredTransactions.length} hareket`} />
    {/snippet}

    <div class="stack-md">
      <div class="filters">
        <Select
          label="İşlem türü"
          bind:value={kindFilter}
          options={[
            { value: 'all', label: 'Tümü' },
            { value: 'income', label: 'Gelir' },
            { value: 'expense', label: 'Gider' },
          ]}
        />
        <Select
          label="Para birimi"
          bind:value={currencyFilter}
          options={[
            { value: 'all', label: 'Tüm para birimleri' },
            { value: 'TRY', label: 'TRY (₺)' },
            { value: 'USD', label: 'USD ($)' },
            { value: 'EUR', label: 'EUR (€)' },
          ]}
        />
      </div>

      {#if filteredTransactions.length === 0}
        <EmptyState
          title="Eşleşen finans hareketi yok"
          description="Filtreleri değiştirebilir veya çevrimiçi modda yeni gelir-gider kaydı ekleyebilirsiniz."
        />
      {:else}
        <ul class="list-plain">
          {#each filteredTransactions as tx (tx.id)}
            <li class="list-row">
              <div class="stack-sm">
                <div class="row-inline">
                  <span class="tx-title">{tx.category}</span>
                  <Badge
                    tone={tx.kind === 'income' ? 'success' : 'neutral'}
                    label={tx.kind === 'income' ? 'Gelir' : 'Gider'}
                  />
                </div>
                {#if tx.description}
                  <span class="text-muted">{tx.description}</span>
                {/if}
                <span class="text-label tabular">{formatIsoDate(tx.occurred_on)}</span>
              </div>

              <div class="row-inline">
                <span
                  class="tx-amount tabular {tx.kind === 'income' ? 'tx-amount--income' : ''}"
                >
                  {tx.kind === 'income' ? '+' : '-'}{formatMoney(tx.amount)}
                </span>
                <Button
                  variant="secondary"
                  disabled={store.isOfflineReadOnly}
                  onclick={() => store.deleteTransaction(tx.id)}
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

  <Card title="Düzenli abonelikler" subtitle="Yaklaşan yenileme tarihlerine göre sıralı">
    {#if store.subscriptions.length === 0}
      <EmptyState
        title="Kayıtlı abonelik bulunmuyor"
        description="Aylık veya yıllık düzenli ödemelerinizi buraya ekleyebilirsiniz."
      />
    {:else}
      <ul class="list-plain">
        {#each store.subscriptions as sub (sub.id)}
          {@const renewal = formatCountdown(sub.next_renewal_date)}
          <li class="list-row">
            <div class="stack-sm">
              <div class="row-inline">
                <span class="tx-title">{sub.name}</span>
                <Badge
                  tone="neutral"
                  label={sub.billing_cycle === 'monthly' ? 'Aylık' : 'Yıllık'}
                />
                <Badge tone={renewal.tone} label={renewal.label} />
              </div>
              <span class="text-label tabular">
                Sonraki yenileme: {formatIsoDate(sub.next_renewal_date)}
                {#if sub.notes}
                  · {sub.notes}
                {/if}
              </span>
            </div>

            <div class="row-inline">
              <span class="tx-amount tabular">{formatMoney(sub.amount)}</span>
              <Button
                variant="secondary"
                disabled={store.isOfflineReadOnly}
                onclick={() => store.deleteSubscription(sub.id)}
              >
                Sil
              </Button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </Card>
</div>

<Modal bind:open={txModalOpen} title="Yeni finans hareketi" description="Tutar tam kuruş olarak saklanır, ondalık kaybı yaşanmaz.">
  <form id="create-tx-form" class="stack-md" onsubmit={handleCreateTransaction}>
    <div class="form-grid">
      <Select
        label="İşlem türü"
        bind:value={txKind}
        options={[
          { value: 'expense', label: 'Gider' },
          { value: 'income', label: 'Gelir' },
        ]}
      />
      <Select
        label="Para birimi"
        bind:value={txCurrency}
        options={[
          { value: 'TRY', label: 'TRY (₺)' },
          { value: 'USD', label: 'USD ($)' },
          { value: 'EUR', label: 'EUR (€)' },
        ]}
      />
    </div>
    <div class="form-grid">
      <Input
        label="Tutar"
        placeholder="Örneğin: 1250,50"
        inputmode="decimal"
        required
        error={txError}
        bind:value={txAmountInput}
      />
      <Input label="Tarih" type="date" required bind:value={txDate} />
    </div>
    <Input
      label="Kategori"
      placeholder="Örneğin: Market, Kira, Maaş"
      required
      bind:value={txCategory}
    />
    <Input
      label="Açıklama"
      placeholder="İsteğe bağlı kısa açıklama"
      bind:value={txDescription}
    />
  </form>
  {#snippet footer()}
    <Button variant="secondary" onclick={() => (txModalOpen = false)}>Vazgeç</Button>
    <Button
      variant="primary"
      disabled={store.isOfflineReadOnly}
      onclick={() => {
        const form = document.getElementById('create-tx-form') as HTMLFormElement | null;
        form?.requestSubmit();
      }}
    >
      Kaydet
    </Button>
  {/snippet}
</Modal>

<Modal bind:open={subModalOpen} title="Yeni abonelik ekle" description="Düzenli ödeme tutarını ve yenileme tarihini kaydedin.">
  <form id="create-sub-form" class="stack-md" onsubmit={handleCreateSubscription}>
    <Input
      label="Hizmet veya sağlayıcı adı"
      placeholder="Örneğin: Bulut Sunucu"
      required
      error={subError}
      bind:value={subName}
    />
    <div class="form-grid">
      <Input
        label="Tutar"
        placeholder="Örneğin: 599,00"
        inputmode="decimal"
        required
        bind:value={subAmountInput}
      />
      <Select
        label="Para birimi"
        bind:value={subCurrency}
        options={[
          { value: 'TRY', label: 'TRY (₺)' },
          { value: 'USD', label: 'USD ($)' },
          { value: 'EUR', label: 'EUR (€)' },
        ]}
      />
    </div>
    <div class="form-grid">
      <Select
        label="Ödeme dönemi"
        bind:value={subCycle}
        options={[
          { value: 'monthly', label: 'Aylık' },
          { value: 'yearly', label: 'Yıllık' },
        ]}
      />
      <Input label="Sonraki yenileme tarihi" type="date" required bind:value={subRenewalDate} />
    </div>
    <Textarea label="Notlar" rows={2} placeholder="Paket veya iptal notu..." bind:value={subNotes} />
  </form>
  {#snippet footer()}
    <Button variant="secondary" onclick={() => (subModalOpen = false)}>Vazgeç</Button>
    <Button
      variant="primary"
      disabled={store.isOfflineReadOnly}
      onclick={() => {
        const form = document.getElementById('create-sub-form') as HTMLFormElement | null;
        form?.requestSubmit();
      }}
    >
      Kaydet
    </Button>
  {/snippet}
</Modal>

<style>
  .finance-summary {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--s-4);
  }

  .filters {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 260px));
    gap: var(--s-4);
  }

  .tx-title {
    font-size: var(--t-body);
    font-weight: 500;
    color: var(--ink);
  }

  .tx-amount {
    font-size: var(--t-body);
    font-weight: 600;
    color: var(--ink);
  }

  .tx-amount--income {
    color: var(--status-success-ink);
  }

  @media (max-width: 640px) {
    .filters {
      grid-template-columns: 1fr;
    }
  }
</style>
