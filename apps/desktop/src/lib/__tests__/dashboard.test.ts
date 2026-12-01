import { describe, expect, it } from 'vitest';
import { WebFallbackMyLandClient } from '../api/index.js';
import {
  buildHabitHeatmapRows,
  buildUrgentRadar,
  computeCashflowMetrics,
  computeHabitKpi,
  computeTaskKpi,
  formatTaskCode,
  stripMarkdownExcerpt,
} from '../utils/dashboard.js';

describe('Dashboard derivation helpers and current-month seed data', () => {
  it('populates non-empty current-month TRY cashflow, weekly buckets, and categories', async () => {
    const client = new WebFallbackMyLandClient();
    const [transactions, subscriptions] = await Promise.all([
      client.listTransactions(),
      client.listSubscriptions(),
    ]);

    const cashflow = computeCashflowMetrics(transactions, subscriptions);
    expect(cashflow.primaryTry.income_minor_units).toBeGreaterThan(0);
    expect(cashflow.primaryTry.expense_minor_units).toBeGreaterThan(0);
    expect(cashflow.primaryTry.net_minor_units).toBe(
      cashflow.primaryTry.income_minor_units - cashflow.primaryTry.expense_minor_units
    );
    expect(cashflow.weeklyBuckets).toHaveLength(4);
    expect(cashflow.weeklyBuckets.every((b) => b.incomeMinor > 0 && b.expenseMinor > 0)).toBe(true);
    expect(cashflow.expenseCategories.length).toBeGreaterThanOrEqual(5);
    expect(cashflow.monthlyFixedSubscriptionsTry).toBeGreaterThan(0);
  });

  it('derives task KPIs, 14-day habit heatmap rows, and chronological urgent radar', async () => {
    const client = new WebFallbackMyLandClient();
    const [tasks, habits, habitLogs, subscriptions, documents] = await Promise.all([
      client.listTasks(),
      client.listHabits(),
      client.listHabitLogs(),
      client.listSubscriptions(),
      client.listDocuments(),
    ]);

    const taskKpi = computeTaskKpi(tasks);
    expect(taskKpi.totalCount).toBe(6);
    expect(taskKpi.openCount).toBe(4);
    expect(taskKpi.highPriorityOpen).toBe(2);
    expect(taskKpi.completionPercent).toBe(33);
    expect(formatTaskCode(0)).toBe('ML-01');

    const habitKpi = computeHabitKpi(habits, habitLogs);
    expect(habitKpi.activeCount).toBe(3);
    expect(habitKpi.longestCurrentStreak).toBeGreaterThanOrEqual(3);
    expect(habitKpi.last7Days).toHaveLength(7);

    const heatmapRows = buildHabitHeatmapRows(habits, habitLogs, 14);
    expect(heatmapRows).toHaveLength(3);
    expect(heatmapRows[0].cells).toHaveLength(14);

    const radar = buildUrgentRadar(tasks, subscriptions, documents, 45);
    expect(radar.length).toBeGreaterThanOrEqual(6);
    for (let i = 1; i < radar.length; i += 1) {
      expect(radar[i].daysRemaining).toBeGreaterThanOrEqual(radar[i - 1].daysRemaining);
    }
  });

  it('strips Markdown syntax and wiki-links cleanly for note excerpts', () => {
    const excerpt = stripMarkdownExcerpt(
      '# Başlık\n\n- PostgreSQL `pg_dump` için bkz. [[Kurtarma Planı|Kurtarma]] ve **test**.'
    );
    expect(excerpt).toBe('Başlık PostgreSQL pg_dump için bkz. Kurtarma ve test.');
  });
});
