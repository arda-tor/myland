import type {
  CurrencyTotals,
  DocumentRecord,
  Habit,
  HabitLog,
  ModuleId,
  Subscription,
  Task,
  Transaction,
} from '../api/client.js';
import { daysUntil, formatShortDayMonth, lastNDays, toIsoDate, todayIsoDate } from './dates.js';
import type { Currency } from './money.js';

export interface TaskKpiMetrics {
  openCount: number;
  doneCount: number;
  totalCount: number;
  completedToday: number;
  highPriorityOpen: number;
  completionPercent: number;
}

export interface HabitDayBlock {
  iso: string;
  shortLabel: string;
  fullLabel: string;
  completedCount: number;
  level: 0 | 1 | 2 | 3;
}

export interface HabitKpiMetrics {
  activeCount: number;
  pendingTodayCount: number;
  completedTodayCount: number;
  longestCurrentStreak: number;
  last7Days: HabitDayBlock[];
}

export interface WeeklyCashflowBucket {
  key: string;
  label: string;
  rangeLabel: string;
  incomeMinor: number;
  expenseMinor: number;
}

export interface CategoryBreakdownItem {
  category: string;
  amountMinor: number;
  percent: number;
}

export interface CashflowMetrics {
  primaryTry: CurrencyTotals;
  secondaryCurrencies: CurrencyTotals[];
  spendPercent: number;
  savingsPercent: number;
  weeklyBuckets: WeeklyCashflowBucket[];
  expenseCategories: CategoryBreakdownItem[];
  monthlyFixedSubscriptionsTry: number;
  monthlyFixedSubscriptionsOther: Array<{ currency: Currency; minor_units: number }>;
}

export interface UrgentRadarItem {
  id: string;
  module: ModuleId;
  sourceLabel: 'Görev' | 'Abonelik' | 'Belge';
  title: string;
  meta: string;
  dueDate: string;
  daysRemaining: number;
  tone: 'danger' | 'warning' | 'accent' | 'neutral';
}

export interface HabitHeatmapCell {
  iso: string;
  shortLabel: string;
  fullLabel: string;
  done: boolean;
  level: 0 | 1 | 2 | 3;
}

export interface HabitHeatmapRow {
  habit: Habit;
  cells: HabitHeatmapCell[];
  completedThisWeek: number;
  doneToday: boolean;
  currentStreak: number;
}

export function stripMarkdownExcerpt(markdown: string, maxLength = 128): string {
  const plain = markdown
    .replace(/\[\[([^\]|]+)(?:\|([^\]]+))?\]\]/g, (_m, target: string, alias?: string) => alias ?? target)
    .replace(/^#{1,6}\s+/gm, '')
    .replace(/^[-*]\s+/gm, '')
    .replace(/`([^`]+)`/g, '$1')
    .replace(/\*\*([^*]+)\*\*/g, '$1')
    .replace(/\*([^*]+)\*/g, '$1')
    .replace(/\s+/g, ' ')
    .trim();

  if (plain.length <= maxLength) {
    return plain;
  }
  return `${plain.slice(0, maxLength - 1).trimEnd()}…`;
}

export function formatTaskCode(index: number): string {
  return `ML-${String(index + 1).padStart(2, '0')}`;
}

export function computeTaskKpi(tasks: readonly Task[], referenceIso: string = todayIsoDate()): TaskKpiMetrics {
  const totalCount = tasks.length;
  const doneCount = tasks.filter((t) => t.status === 'done').length;
  const openTasks = tasks.filter((t) => t.status !== 'done');
  const openCount = openTasks.length;
  const completedToday = tasks.filter(
    (t) => t.status === 'done' && t.updated_at.slice(0, 10) === referenceIso
  ).length;
  const highPriorityOpen = openTasks.filter((t) => t.priority === 'high').length;
  const completionPercent = totalCount === 0 ? 0 : Math.round((doneCount / totalCount) * 100);

  return {
    openCount,
    doneCount,
    totalCount,
    completedToday,
    highPriorityOpen,
    completionPercent,
  };
}

function computeStreakForHabit(
  habitId: string,
  logSet: Set<string>,
  referenceDate: Date
): number {
  let streak = 0;
  const cursor = new Date(referenceDate);
  cursor.setHours(0, 0, 0, 0);

  const todayKey = `${habitId}:${toIsoDate(cursor)}`;
  if (!logSet.has(todayKey)) {
    cursor.setDate(cursor.getDate() - 1);
  }

  for (let i = 0; i < 60; i += 1) {
    const key = `${habitId}:${toIsoDate(cursor)}`;
    if (!logSet.has(key)) {
      break;
    }
    streak += 1;
    cursor.setDate(cursor.getDate() - 1);
  }
  return streak;
}

export function computeHabitKpi(
  habits: readonly Habit[],
  habitLogs: readonly HabitLog[],
  referenceDate: Date = new Date()
): HabitKpiMetrics {
  const activeHabits = habits.filter((h) => h.active);
  const activeIds = new Set(activeHabits.map((h) => h.id));
  const todayIso = toIsoDate(referenceDate);

  const logSet = new Set<string>();
  const countByDate = new Map<string, number>();
  for (const log of habitLogs) {
    if (!activeIds.has(log.habit_id)) continue;
    const key = `${log.habit_id}:${log.logged_date}`;
    if (!logSet.has(key)) {
      logSet.add(key);
      countByDate.set(log.logged_date, (countByDate.get(log.logged_date) ?? 0) + 1);
    }
  }

  const completedTodayCount = activeHabits.filter((h) => logSet.has(`${h.id}:${todayIso}`)).length;
  const pendingTodayCount = Math.max(0, activeHabits.length - completedTodayCount);

  let longestCurrentStreak = 0;
  for (const habit of activeHabits) {
    const streak = computeStreakForHabit(habit.id, logSet, referenceDate);
    if (streak > longestCurrentStreak) {
      longestCurrentStreak = streak;
    }
  }

  const denom = Math.max(1, activeHabits.length);
  const last7Days: HabitDayBlock[] = lastNDays(7, referenceDate).map((slot) => {
    const count = countByDate.get(slot.iso) ?? 0;
    const ratio = count / denom;
    let level: 0 | 1 | 2 | 3 = 0;
    if (count > 0) {
      if (ratio >= 0.85) level = 3;
      else if (ratio >= 0.45) level = 2;
      else level = 1;
    }
    return {
      iso: slot.iso,
      shortLabel: slot.shortLabel,
      fullLabel: slot.fullLabel,
      completedCount: count,
      level,
    };
  });

  return {
    activeCount: activeHabits.length,
    pendingTodayCount,
    completedTodayCount,
    longestCurrentStreak,
    last7Days,
  };
}

export function buildHabitHeatmapRows(
  habits: readonly Habit[],
  habitLogs: readonly HabitLog[],
  days = 14,
  referenceDate: Date = new Date()
): HabitHeatmapRow[] {
  const slots = lastNDays(days, referenceDate);
  const last7Set = new Set(slots.slice(-7).map((s) => s.iso));
  const todayIso = toIsoDate(referenceDate);

  const logSet = new Set<string>();
  for (const log of habitLogs) {
    logSet.add(`${log.habit_id}:${log.logged_date}`);
  }

  return habits
    .filter((h) => h.active)
    .map((habit) => {
      let runningStreak = 0;
      const cells: HabitHeatmapCell[] = slots.map((slot) => {
        const done = logSet.has(`${habit.id}:${slot.iso}`);
        if (done) {
          runningStreak += 1;
        } else {
          runningStreak = 0;
        }
        let level: 0 | 1 | 2 | 3 = 0;
        if (done) {
          level = runningStreak >= 4 ? 3 : runningStreak >= 2 ? 2 : 1;
        }
        return {
          iso: slot.iso,
          shortLabel: slot.shortLabel,
          fullLabel: slot.fullLabel,
          done,
          level,
        };
      });

      const completedThisWeek = cells.filter((c) => c.done && last7Set.has(c.iso)).length;
      const doneToday = logSet.has(`${habit.id}:${todayIso}`);
      const currentStreak = computeStreakForHabit(habit.id, logSet, referenceDate);

      return {
        habit,
        cells,
        completedThisWeek,
        doneToday,
        currentStreak,
      };
    });
}

export function computeCashflowMetrics(
  transactions: readonly Transaction[],
  subscriptions: readonly Subscription[],
  referenceDate: Date = new Date()
): CashflowMetrics {
  const refIso = toIsoDate(referenceDate);
  const currentMonthPrefix = refIso.slice(0, 7);

  const totalsMap = new Map<Currency, CurrencyTotals>();
  const tryCategoryExpenses = new Map<string, number>();

  for (const tx of transactions) {
    if (!tx.occurred_on.startsWith(currentMonthPrefix)) continue;

    const existing = totalsMap.get(tx.amount.currency) ?? {
      currency: tx.amount.currency,
      income_minor_units: 0,
      expense_minor_units: 0,
      net_minor_units: 0,
    };

    if (tx.kind === 'income') {
      existing.income_minor_units += tx.amount.minor_units;
    } else {
      existing.expense_minor_units += tx.amount.minor_units;
      if (tx.amount.currency === 'TRY') {
        tryCategoryExpenses.set(
          tx.category,
          (tryCategoryExpenses.get(tx.category) ?? 0) + tx.amount.minor_units
        );
      }
    }
    existing.net_minor_units = existing.income_minor_units - existing.expense_minor_units;
    totalsMap.set(tx.amount.currency, existing);
  }

  const primaryTry: CurrencyTotals = totalsMap.get('TRY') ?? {
    currency: 'TRY',
    income_minor_units: 0,
    expense_minor_units: 0,
    net_minor_units: 0,
  };

  const secondaryCurrencies = Array.from(totalsMap.values()).filter((t) => t.currency !== 'TRY');

  const spendPercent =
    primaryTry.income_minor_units > 0
      ? Math.min(100, Math.round((primaryTry.expense_minor_units / primaryTry.income_minor_units) * 100))
      : primaryTry.expense_minor_units > 0
        ? 100
        : 0;

  const savingsPercent = Math.max(0, 100 - spendPercent);

  // Rolling 4-week buckets (each 7 days ending on referenceDate) in TRY
  const base = new Date(referenceDate);
  base.setHours(0, 0, 0, 0);
  const weeklyBuckets: WeeklyCashflowBucket[] = [];

  for (let weekIdx = 3; weekIdx >= 0; weekIdx -= 1) {
    const end = new Date(base);
    end.setDate(base.getDate() - weekIdx * 7);
    const start = new Date(end);
    start.setDate(end.getDate() - 6);

    const startIso = toIsoDate(start);
    const endIso = toIsoDate(end);

    let incomeMinor = 0;
    let expenseMinor = 0;
    for (const tx of transactions) {
      if (tx.amount.currency !== 'TRY') continue;
      if (tx.occurred_on >= startIso && tx.occurred_on <= endIso) {
        if (tx.kind === 'income') {
          incomeMinor += tx.amount.minor_units;
        } else {
          expenseMinor += tx.amount.minor_units;
        }
      }
    }

    weeklyBuckets.push({
      key: `${startIso}_${endIso}`,
      label: weekIdx === 0 ? 'Bu hafta' : `${weekIdx} hf önce`,
      rangeLabel: `${formatShortDayMonth(startIso)} – ${formatShortDayMonth(endIso)}`,
      incomeMinor,
      expenseMinor,
    });
  }

  const totalTryExpense = Array.from(tryCategoryExpenses.values()).reduce((acc, v) => acc + v, 0);
  const expenseCategories: CategoryBreakdownItem[] = Array.from(tryCategoryExpenses.entries())
    .sort((a, b) => b[1] - a[1])
    .slice(0, 6)
    .map(([category, amountMinor]) => ({
      category,
      amountMinor,
      percent: totalTryExpense > 0 ? Math.round((amountMinor / totalTryExpense) * 100) : 0,
    }));

  // Monthly equivalent fixed subscription load
  let monthlyFixedSubscriptionsTry = 0;
  const otherSubMap = new Map<Currency, number>();
  for (const sub of subscriptions) {
    if (!sub.active) continue;
    const monthlyUnits =
      sub.billing_cycle === 'yearly'
        ? Math.round(sub.amount.minor_units / 12)
        : sub.amount.minor_units;
    if (sub.amount.currency === 'TRY') {
      monthlyFixedSubscriptionsTry += monthlyUnits;
    } else {
      otherSubMap.set(
        sub.amount.currency,
        (otherSubMap.get(sub.amount.currency) ?? 0) + monthlyUnits
      );
    }
  }

  const monthlyFixedSubscriptionsOther = Array.from(otherSubMap.entries()).map(
    ([currency, minor_units]) => ({ currency, minor_units })
  );

  return {
    primaryTry,
    secondaryCurrencies,
    spendPercent,
    savingsPercent,
    weeklyBuckets,
    expenseCategories,
    monthlyFixedSubscriptionsTry,
    monthlyFixedSubscriptionsOther,
  };
}

export function buildUrgentRadar(
  tasks: readonly Task[],
  subscriptions: readonly Subscription[],
  documents: readonly DocumentRecord[],
  windowDays = 45,
  referenceIso: string = todayIsoDate()
): UrgentRadarItem[] {
  const items: UrgentRadarItem[] = [];

  const classifyTone = (days: number): 'danger' | 'warning' | 'accent' | 'neutral' => {
    if (days <= 5) return 'danger';
    if (days <= 14) return 'warning';
    if (days <= 30) return 'accent';
    return 'neutral';
  };

  for (const task of tasks) {
    if (task.status === 'done' || !task.due_date) continue;
    const diff = daysUntil(task.due_date, referenceIso);
    if (diff !== null && diff <= windowDays) {
      items.push({
        id: task.id,
        module: 'tasks',
        sourceLabel: 'Görev',
        title: task.title,
        meta: task.priority === 'high' ? 'Yüksek öncelik' : 'Görev son tarihi',
        dueDate: task.due_date,
        daysRemaining: diff,
        tone: classifyTone(diff),
      });
    }
  }

  for (const sub of subscriptions) {
    if (!sub.active) continue;
    const diff = daysUntil(sub.next_renewal_date, referenceIso);
    if (diff !== null && diff <= windowDays) {
      items.push({
        id: sub.id,
        module: 'finance',
        sourceLabel: 'Abonelik',
        title: sub.name,
        meta: sub.billing_cycle === 'monthly' ? 'Aylık yenileme' : 'Yıllık yenileme',
        dueDate: sub.next_renewal_date,
        daysRemaining: diff,
        tone: classifyTone(diff),
      });
    }
  }

  for (const doc of documents) {
    if (!doc.expires_on) continue;
    const diff = daysUntil(doc.expires_on, referenceIso);
    if (diff !== null && diff <= windowDays) {
      items.push({
        id: doc.id,
        module: 'documents',
        sourceLabel: 'Belge',
        title: doc.title,
        meta: doc.category,
        dueDate: doc.expires_on,
        daysRemaining: diff,
        tone: classifyTone(diff),
      });
    }
  }

  items.sort((a, b) => a.daysRemaining - b.daysRemaining || a.title.localeCompare(b.title, 'tr'));
  return items;
}
