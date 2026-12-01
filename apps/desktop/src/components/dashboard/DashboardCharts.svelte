<script lang="ts">
  import { Button, Card, EmptyState } from '@myland/ui';
  import type { MyLandAppStore } from '../../lib/state/appStore.svelte.js';
  import type { CashflowMetrics } from '../../lib/utils/dashboard.js';
  import { formatMoney } from '../../lib/utils/money.js';

  interface Props {
    store: MyLandAppStore;
    cashflow: CashflowMetrics;
  }

  let { store, cashflow }: Props = $props();

  let hoveredIndex = $state<number | null>(null);

  const chartHeight = 152;
  const chartWidth = 360;
  const topPad = 14;
  const bottomPad = 28;
  const plotHeight = chartHeight - topPad - bottomPad;

  const maxWeeklyMinor = $derived.by(() => {
    let maxVal = 0;
    for (const bucket of cashflow.weeklyBuckets) {
      if (bucket.incomeMinor > maxVal) maxVal = bucket.incomeMinor;
      if (bucket.expenseMinor > maxVal) maxVal = bucket.expenseMinor;
    }
    return Math.max(maxVal, 100_000);
  });

  const activeBucket = $derived(
    hoveredIndex !== null
      ? cashflow.weeklyBuckets[hoveredIndex] ?? null
      : cashflow.weeklyBuckets[cashflow.weeklyBuckets.length - 1] ?? null
  );

  function barHeight(minorUnits: number): number {
    if (minorUnits <= 0) return 4;
    return Math.max(6, Math.round((minorUnits / maxWeeklyMinor) * plotHeight));
  }
</script>

<Card
  title="Aylık finans nabzı"
  subtitle="Son 4 haftalık TRY nakit akışı ve bu ayki kategori harcama dağılımı"
>
  {#snippet headerActions()}
    <Button variant="secondary" onclick={() => store.navigate('finance')}>
      Finansa git
    </Button>
  {/snippet}

  <div class="charts-wrap">
    <div class="charts-grid">
    <div class="chart-pane">
      <div class="row-between">
        <div class="legend">
          <span class="legend__item">
            <span class="legend__swatch legend__swatch--income" aria-hidden="true"></span>
            <span>Gelir</span>
          </span>
          <span class="legend__item">
            <span class="legend__swatch legend__swatch--expense" aria-hidden="true"></span>
            <span>Gider</span>
          </span>
        </div>

        {#if activeBucket}
          <span class="text-label tabular">{activeBucket.rangeLabel}</span>
        {/if}
      </div>

      <svg
        class="bar-svg"
        viewBox={`0 0 ${chartWidth} ${chartHeight}`}
        role="img"
        aria-label="Son 4 haftalık TRY gelir ve gider sütun grafiği"
      >
        <!-- Subtle horizontal reference gridlines -->
        <line x1="0" y1={topPad} x2={chartWidth} y2={topPad} class="svg-grid" />
        <line
          x1="0"
          y1={topPad + plotHeight / 2}
          x2={chartWidth}
          y2={topPad + plotHeight / 2}
          class="svg-grid"
        />
        <line
          x1="0"
          y1={topPad + plotHeight}
          x2={chartWidth}
          y2={topPad + plotHeight}
          class="svg-axis"
        />

        {#each cashflow.weeklyBuckets as bucket, idx (bucket.key)}
          {@const groupWidth = chartWidth / cashflow.weeklyBuckets.length}
          {@const centerX = idx * groupWidth + groupWidth / 2}
          {@const barW = 20}
          {@const gap = 6}
          {@const incH = barHeight(bucket.incomeMinor)}
          {@const expH = barHeight(bucket.expenseMinor)}
          {@const incY = topPad + plotHeight - incH}
          {@const expY = topPad + plotHeight - expH}
          {@const isActive = hoveredIndex === idx}

          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <g
            class="bar-group {isActive ? 'bar-group--active' : ''}"
            onmouseenter={() => (hoveredIndex = idx)}
            onmouseleave={() => (hoveredIndex = null)}
          >
            <rect
              x={idx * groupWidth + 6}
              y={topPad - 4}
              width={groupWidth - 12}
              height={plotHeight + 8}
              rx="4"
              class="bar-hover-zone"
            />
            <rect
              x={centerX - barW - gap / 2}
              y={incY}
              width={barW}
              height={incH}
              rx="3"
              class="bar-income"
            >
              <title>
                {bucket.label} Gelir: {formatMoney({ minor_units: bucket.incomeMinor, currency: 'TRY' })}
              </title>
            </rect>
            <rect
              x={centerX + gap / 2}
              y={expY}
              width={barW}
              height={expH}
              rx="3"
              class="bar-expense"
            >
              <title>
                {bucket.label} Gider: {formatMoney({ minor_units: bucket.expenseMinor, currency: 'TRY' })}
              </title>
            </rect>
            <text
              x={centerX}
              y={chartHeight - 8}
              text-anchor="middle"
              class="svg-label"
            >
              {bucket.label}
            </text>
          </g>
        {/each}
      </svg>

      {#if activeBucket}
        <div class="chart-readout tabular">
          <div class="readout-pair">
            <span class="text-label">Gelir</span>
            <span class="readout-val readout-val--income">
              {formatMoney({ minor_units: activeBucket.incomeMinor, currency: 'TRY' })}
            </span>
          </div>
          <div class="readout-pair">
            <span class="text-label">Gider</span>
            <span class="readout-val readout-val--expense">
              {formatMoney({ minor_units: activeBucket.expenseMinor, currency: 'TRY' })}
            </span>
          </div>
        </div>
      {/if}
    </div>

    <div class="category-pane">
      <div class="row-between">
        <h4 class="pane-title">Kategori dağılımı (TRY)</h4>
        <span class="text-label tabular">
          {formatMoney({ minor_units: cashflow.primaryTry.expense_minor_units, currency: 'TRY' })}
        </span>
      </div>

      {#if cashflow.expenseCategories.length === 0}
        <EmptyState
          title="Bu ay gider kaydı yok"
          description="Hızlı yakalama alanından harcama eklediğinizde dağılım otomatik güncellenir."
        />
      {:else}
        <ul class="cat-list">
          {#each cashflow.expenseCategories as item (item.category)}
            <li class="cat-item">
              <div class="row-between">
                <span class="cat-name">{item.category}</span>
                <span class="cat-val tabular">
                  %{item.percent} · {formatMoney({ minor_units: item.amountMinor, currency: 'TRY' })}
                </span>
              </div>
              <div class="cat-track" aria-hidden="true">
                <div class="cat-fill" style:width={`${Math.max(4, item.percent)}%`}></div>
              </div>
            </li>
          {/each}
        </ul>
      {/if}

      <div class="sub-load-strip">
        <span class="text-label">Aylık sabit abonelik yükü</span>
        <span class="sub-load-val tabular">
          {formatMoney({ minor_units: cashflow.monthlyFixedSubscriptionsTry, currency: 'TRY' })}
          {#each cashflow.monthlyFixedSubscriptionsOther as other (other.currency)}
            {' '}+ {formatMoney(other)}
          {/each}
        </span>
      </div>
    </div>
  </div>
  </div>
</Card>

<style>
  .charts-wrap {
    container-type: inline-size;
    min-width: 0;
    max-width: 100%;
  }

  .charts-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: var(--s-5);
    min-width: 0;
  }

  .chart-pane {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    min-width: 0;
  }

  .category-pane {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    padding-left: var(--s-5);
    border-left: 1px solid var(--line);
    min-width: 0;
  }

  .pane-title {
    font-size: var(--t-small);
    font-weight: 600;
    color: var(--ink);
  }

  .legend {
    display: inline-flex;
    align-items: center;
    gap: var(--s-3);
    font-size: var(--t-label);
    color: var(--muted);
  }

  .legend__item {
    display: inline-flex;
    align-items: center;
    gap: var(--s-1);
  }

  .legend__swatch {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }

  .legend__swatch--income {
    background-color: var(--chart-income);
  }

  .legend__swatch--expense {
    background-color: var(--chart-expense);
  }

  .bar-svg {
    width: 100%;
    height: auto;
    display: block;
  }

  .svg-grid {
    stroke: var(--line);
    stroke-width: 1;
    stroke-dasharray: 3 3;
  }

  .svg-axis {
    stroke: var(--line-strong);
    stroke-width: 1;
  }

  .bar-hover-zone {
    fill: transparent;
  }

  .bar-group--active .bar-hover-zone {
    fill: var(--hover-bg);
  }

  .bar-income {
    fill: var(--chart-income);
  }

  .bar-expense {
    fill: var(--chart-expense);
  }

  .svg-label {
    fill: var(--muted);
    font-size: 13px;
    font-family: var(--font-sans);
  }

  .chart-readout {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    padding-top: var(--s-3);
    border-top: 1px solid var(--line);
  }

  .readout-pair {
    display: flex;
    align-items: baseline;
    gap: var(--s-2);
  }

  .readout-val {
    font-size: var(--t-small);
    font-weight: 600;
  }

  .readout-val--income {
    color: var(--status-success-ink);
  }

  .readout-val--expense {
    color: var(--status-danger-ink);
  }

  .cat-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    margin: 0;
    padding: 0;
  }

  .cat-item {
    display: flex;
    flex-direction: column;
    gap: var(--s-1);
  }

  .cat-name {
    font-size: var(--t-small);
    font-weight: 500;
    color: var(--ink);
  }

  .cat-val {
    font-size: var(--t-label);
    color: var(--muted);
  }

  .cat-track {
    width: 100%;
    height: 6px;
    border-radius: 3px;
    background-color: var(--chart-bar-bg);
    overflow: hidden;
  }

  .cat-fill {
    height: 100%;
    border-radius: 3px;
    background-color: var(--action);
  }

  .sub-load-strip {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
    margin-top: auto;
    padding-top: var(--s-3);
    border-top: 1px solid var(--line);
  }

  .sub-load-val {
    font-size: var(--t-small);
    font-weight: 600;
    color: var(--ink);
  }

  @container (max-width: 620px) {
    .charts-grid {
      grid-template-columns: 1fr;
    }

    .category-pane {
      padding-left: 0;
      padding-top: var(--s-4);
      border-left: none;
      border-top: 1px solid var(--line);
    }
  }
</style>
