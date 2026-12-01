use crate::domain::error::DomainError;
use crate::domain::ports::{
    DocumentRepository, FinanceRepository, HabitRepository, NoteRepository, TaskRepository,
};
use chrono::{Datelike, NaiveDate, Utc};
use myland_core::{
    Currency, CurrencyTotals, DashboardSummary, ModuleId, Money, ReminderItem, ReminderKind,
    TaskStatus, TransactionKind,
};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Application service aggregating the cross-module personal dashboard summary.
#[derive(Debug, Clone)]
pub struct DashboardService {
    tasks: Arc<dyn TaskRepository>,
    habits: Arc<dyn HabitRepository>,
    notes: Arc<dyn NoteRepository>,
    finance: Arc<dyn FinanceRepository>,
    documents: Arc<dyn DocumentRepository>,
}

impl DashboardService {
    /// Creates a new `DashboardService`.
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        habits: Arc<dyn HabitRepository>,
        notes: Arc<dyn NoteRepository>,
        finance: Arc<dyn FinanceRepository>,
        documents: Arc<dyn DocumentRepository>,
    ) -> Self {
        Self {
            tasks,
            habits,
            notes,
            finance,
            documents,
        }
    }

    /// Computes live dashboard statistics and upcoming reminders across all four modules.
    pub async fn get_summary(&self) -> Result<DashboardSummary, DomainError> {
        let now = Utc::now();
        let today = now.date_naive();
        let current_iso_week = today.iso_week();

        let (tasks, habits, habit_logs, notes, transactions, subscriptions, documents) = tokio::try_join!(
            self.tasks.list_active(),
            self.habits.list_active_habits(),
            self.habits.list_active_logs(),
            self.notes.list_active(),
            self.finance.list_active_transactions(),
            self.finance.list_active_subscriptions(),
            self.documents.list_active(),
        )?;

        let open_tasks_count = tasks
            .iter()
            .filter(|t| t.status != TaskStatus::Done)
            .count();
        let completed_tasks_today = tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Done && t.updated_at.date_naive() == today)
            .count();

        let active_habits_count = habits.iter().filter(|h| h.active).count();
        let habit_logs_this_week = habit_logs
            .iter()
            .filter(|log| log.logged_date.iso_week() == current_iso_week)
            .count();

        let total_notes_count = notes.len();
        let pinned_notes_count = notes.iter().filter(|n| n.pinned).count();

        let monthly_finance = compute_monthly_finance(&transactions, today)?;
        let active_subscriptions_count = subscriptions.iter().filter(|s| s.active).count();

        let total_documents_count = documents.len();
        let expiring_documents_count = documents
            .iter()
            .filter(|d| {
                d.expires_on
                    .is_some_and(|exp| (exp - today).num_days() <= 30)
            })
            .count();

        let upcoming_reminders =
            collect_upcoming_reminders(&tasks, &subscriptions, &documents, today);

        Ok(DashboardSummary {
            open_tasks_count,
            completed_tasks_today,
            active_habits_count,
            habit_logs_this_week,
            pinned_notes_count,
            total_notes_count,
            monthly_finance,
            active_subscriptions_count,
            total_documents_count,
            expiring_documents_count,
            upcoming_reminders,
            generated_at: now,
        })
    }
}

fn collect_upcoming_reminders(
    tasks: &[myland_core::Task],
    subscriptions: &[myland_core::Subscription],
    documents: &[myland_core::DocumentRecord],
    today: NaiveDate,
) -> Vec<ReminderItem> {
    let mut reminders = Vec::new();
    for task in tasks {
        if task.status != TaskStatus::Done
            && let Some(due_date) = task.due_date
        {
            let days = (due_date - today).num_days();
            if days <= 14 {
                reminders.push(ReminderItem {
                    id: task.id,
                    module: ModuleId::Tasks,
                    kind: ReminderKind::TaskDue,
                    title: task.title.clone(),
                    due_date,
                    days_remaining: days,
                });
            }
        }
    }
    for sub in subscriptions {
        if sub.active {
            let days = (sub.next_renewal_date - today).num_days();
            if days <= 14 {
                reminders.push(ReminderItem {
                    id: sub.id,
                    module: ModuleId::Finance,
                    kind: ReminderKind::SubscriptionRenewal,
                    title: sub.name.clone(),
                    due_date: sub.next_renewal_date,
                    days_remaining: days,
                });
            }
        }
    }
    for doc in documents {
        if let Some(expires_on) = doc.expires_on {
            let days = (expires_on - today).num_days();
            if days <= 30 {
                reminders.push(ReminderItem {
                    id: doc.id,
                    module: ModuleId::Documents,
                    kind: ReminderKind::DocumentExpiry,
                    title: doc.title.clone(),
                    due_date: expires_on,
                    days_remaining: days,
                });
            }
        }
    }
    reminders.sort_by_key(|a| a.due_date);
    reminders
}

fn compute_monthly_finance(
    transactions: &[myland_core::Transaction],
    today: NaiveDate,
) -> Result<Vec<CurrencyTotals>, DomainError> {
    let mut totals: BTreeMap<&'static str, (Currency, Money, Money)> = BTreeMap::new();

    for tx in transactions {
        if tx.occurred_on.year() != today.year() || tx.occurred_on.month() != today.month() {
            continue;
        }
        let currency = tx.amount.currency;
        let entry = totals
            .entry(currency.code())
            .or_insert_with(|| (currency, Money::zero(currency), Money::zero(currency)));

        match tx.kind {
            TransactionKind::Income => {
                entry.1 = entry.1.checked_add(tx.amount)?;
            }
            TransactionKind::Expense => {
                entry.2 = entry.2.checked_add(tx.amount)?;
            }
        }
    }

    let mut result = Vec::with_capacity(totals.len());
    for (_, (currency, income, expense)) in totals {
        let net = income.checked_sub(expense)?;
        result.push(CurrencyTotals {
            currency,
            income_minor_units: income.minor_units,
            expense_minor_units: expense.minor_units,
            net_minor_units: net.minor_units,
        });
    }
    Ok(result)
}
