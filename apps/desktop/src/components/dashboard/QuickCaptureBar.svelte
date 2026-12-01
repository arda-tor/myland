<script lang="ts">
  import { Button } from '@myland/ui';
  import ServiceIcon from '../../lib/components/ServiceIcon.svelte';
  import type { MyLandAppStore } from '../../lib/state/appStore.svelte.js';
  import { todayIsoDate } from '../../lib/utils/dates.js';
  import { parseMinorUnits } from '../../lib/utils/money.js';

  type CaptureMode = 'task' | 'note' | 'expense';

  interface Props {
    store: MyLandAppStore;
  }

  let { store }: Props = $props();

  let mode = $state<CaptureMode>('task');
  let primaryText = $state('');
  let amountText = $state('');
  let category = $state('Market');
  let validationHint = $state<string | null>(null);
  let submitting = $state(false);
  let primaryInputEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (store.quickCaptureFocusTick > 0) {
      store.quickCaptureFocusTick = 0;
      queueMicrotask(() => {
        primaryInputEl?.focus();
      });
    }
  });

  const placeholderText = $derived(
    mode === 'task'
      ? 'Yeni görev yazın ve Enter ile ekleyin...'
      : mode === 'note'
        ? 'Hızlı not başlığı yazın ve Enter ile kaydedin...'
        : 'Harcama açıklaması (ör. Haftalık market)'
  );

  const primaryLabel = $derived(
    mode === 'task' ? 'Hızlı görev' : mode === 'note' ? 'Hızlı not başlığı' : 'Harcama açıklaması'
  );

  async function handleSubmit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    validationHint = null;

    if (store.isOfflineReadOnly) {
      validationHint = 'Çevrimdışı salt okunur modda yeni kayıt eklenemez.';
      return;
    }

    const trimmed = primaryText.trim();
    if (!trimmed) {
      validationHint =
        mode === 'task'
          ? 'Görev başlığı yazın.'
          : mode === 'note'
            ? 'Not başlığı yazın.'
            : 'Harcama açıklaması yazın.';
      return;
    }

    submitting = true;
    try {
      if (mode === 'task') {
        const created = await store.createTask({
          title: trimmed,
          status: 'todo',
          priority: 'medium',
          due_date: todayIsoDate(),
        });
        if (created) {
          primaryText = '';
        }
      } else if (mode === 'note') {
        const created = await store.createNote({
          title: trimmed,
          content_markdown: `# ${trimmed}\n\nAna panelden hızlı kayıt ile eklendi.`,
          tags: ['hızlı'],
          pinned: false,
        });
        if (created) {
          primaryText = '';
        }
      } else {
        const minor = parseMinorUnits(amountText);
        if (minor === null || minor <= 0) {
          validationHint = 'Geçerli bir TRY tutarı girin (ör. 345,50).';
          return;
        }
        const created = await store.createTransaction({
          kind: 'expense',
          amount: { minor_units: minor, currency: 'TRY' },
          category,
          description: trimmed,
          occurred_on: todayIsoDate(),
        });
        if (created) {
          primaryText = '';
          amountText = '';
        }
      }
    } finally {
      submitting = false;
    }
  }
</script>

<section class="capture-bar" aria-label="Hızlı yakalama">
  <form class="capture-form" onsubmit={handleSubmit}>
    <div class="capture-modes" role="group" aria-label="Kayıt türü">
      <button
        type="button"
        class="mode-btn {mode === 'task' ? 'mode-btn--active' : ''}"
        aria-pressed={mode === 'task'}
        onclick={() => {
          mode = 'task';
          validationHint = null;
        }}
      >
        Görev
      </button>
      <button
        type="button"
        class="mode-btn {mode === 'note' ? 'mode-btn--active' : ''}"
        aria-pressed={mode === 'note'}
        onclick={() => {
          mode = 'note';
          validationHint = null;
        }}
      >
        Hızlı Not
      </button>
      <button
        type="button"
        class="mode-btn {mode === 'expense' ? 'mode-btn--active' : ''}"
        aria-pressed={mode === 'expense'}
        onclick={() => {
          mode = 'expense';
          validationHint = null;
        }}
      >
        Harcama
      </button>
    </div>

    <div class="capture-fields">
      <div class="capture-field capture-field--grow">
        <label class="capture-label" for="qc-primary">{primaryLabel}</label>
        <input
          bind:this={primaryInputEl}
          id="qc-primary"
          type="text"
          class="capture-input"
          placeholder={placeholderText}
          disabled={store.isOfflineReadOnly || submitting}
          bind:value={primaryText}
        />
      </div>

      {#if mode === 'expense'}
        <div class="capture-field capture-field--amount">
          <label class="capture-label" for="qc-amount">Tutar (TRY)</label>
          <input
            id="qc-amount"
            type="text"
            inputmode="decimal"
            class="capture-input tabular"
            placeholder="450,00"
            disabled={store.isOfflineReadOnly || submitting}
            bind:value={amountText}
          />
        </div>

        <div class="capture-field capture-field--cat">
          <label class="capture-label" for="qc-category">Kategori</label>
          <select
            id="qc-category"
            class="capture-input"
            disabled={store.isOfflineReadOnly || submitting}
            bind:value={category}
          >
            <option value="Market">Market</option>
            <option value="Faturalar">Faturalar</option>
            <option value="Ulaşım">Ulaşım</option>
            <option value="Sunucu & Yazılım">Sunucu & Yazılım</option>
            <option value="Sağlık">Sağlık</option>
            <option value="Kira">Kira</option>
            <option value="Diğer">Diğer</option>
          </select>
        </div>
      {/if}

      <div class="capture-submit">
        <Button
          variant="primary"
          type="submit"
          disabled={store.isOfflineReadOnly || submitting}
        >
          <ServiceIcon name="plus" size={16} />
          <span>Ekle</span>
        </Button>
      </div>
    </div>
  </form>

  {#if store.isOfflineReadOnly}
    <p class="capture-status capture-status--offline">
      <ServiceIcon name="lock" size={14} />
      <span>Çevrimdışı salt okunur moddasınız; hızlı kayıt sunucu bağlantısı kurulduğunda açılır.</span>
    </p>
  {:else if validationHint}
    <p class="capture-status capture-status--error" role="alert">{validationHint}</p>
  {/if}
</section>

<style>
  .capture-bar {
    display: flex;
    flex-direction: column;
    gap: var(--s-2);
    padding: var(--s-4);
    background-color: var(--card);
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    box-shadow: inset 0 1px 0 var(--c-hi);
    min-width: 0;
    max-width: 100%;
  }

  .capture-form {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--s-3);
    min-width: 0;
  }

  .capture-modes {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    padding: 2px;
    border-radius: var(--r-md);
    border: 1px solid var(--line-strong);
    background-color: var(--surface);
    flex-shrink: 0;
    max-width: 100%;
  }

  .mode-btn {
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

  .mode-btn:hover {
    color: var(--ink);
  }

  .mode-btn--active {
    background-color: var(--card-elevated);
    color: var(--ink);
    border-color: var(--line-strong);
  }

  .capture-fields {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--s-3);
    flex: 1 1 280px;
    min-width: 0;
  }

  .capture-field {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
    min-width: 0;
  }

  .capture-field--grow {
    flex: 1 1 240px;
  }

  .capture-field--amount {
    flex: 0 1 140px;
  }

  .capture-field--cat {
    flex: 0 1 180px;
  }

  .capture-label {
    font-size: var(--t-label);
    font-weight: 500;
    color: var(--muted);
  }

  .capture-input {
    width: 100%;
    min-height: var(--input-h);
    padding: var(--s-2) var(--s-3);
    background-color: var(--surface);
    color: var(--ink);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    font-size: var(--t-body);
    line-height: 1.4;
  }

  .capture-input::placeholder {
    color: var(--muted);
  }

  .capture-input:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .capture-submit {
    flex-shrink: 0;
  }

  .capture-status {
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    font-size: var(--t-label);
  }

  .capture-status--offline {
    color: var(--status-warning-ink);
  }

  .capture-status--error {
    color: var(--status-danger-ink);
  }
</style>
