use crate::domain::error::DomainError;
use crate::domain::ports::FinanceRepository;
use chrono::Utc;
use myland_core::{
    CreateSubscriptionRequest, CreateTransactionRequest, DomainValidate, EntityId, Subscription,
    Transaction, UpdateSubscriptionRequest, UpdateTransactionRequest,
};
use std::sync::Arc;

/// Application service managing personal finance transactions and recurring subscriptions.
#[derive(Debug, Clone)]
pub struct FinanceService {
    finance: Arc<dyn FinanceRepository>,
}

impl FinanceService {
    /// Creates a new `FinanceService`.
    pub fn new(finance: Arc<dyn FinanceRepository>) -> Self {
        Self { finance }
    }

    /// Lists all active transactions sorted by `occurred_on` descending.
    pub async fn list_transactions(&self) -> Result<Vec<Transaction>, DomainError> {
        let mut txs = self.finance.list_active_transactions().await?;
        txs.sort_by(|a, b| {
            b.occurred_on
                .cmp(&a.occurred_on)
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        Ok(txs)
    }

    /// Fetches a single active transaction by ID.
    pub async fn get_transaction(&self, id: EntityId) -> Result<Transaction, DomainError> {
        self.finance
            .find_transaction_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("transaction {id} not found")))
    }

    /// Validates and creates a new transaction.
    pub async fn create_transaction(
        &self,
        req: CreateTransactionRequest,
    ) -> Result<Transaction, DomainError> {
        req.validate_domain()?;
        let now = Utc::now();
        let tx = Transaction {
            id: EntityId::new(),
            kind: req.kind,
            amount: req.amount,
            category: req.category.trim().to_owned(),
            description: req.description.trim().to_owned(),
            occurred_on: req.occurred_on,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.finance.create_transaction(&tx).await?;
        Ok(tx)
    }

    /// Validates and updates an existing transaction.
    pub async fn update_transaction(
        &self,
        id: EntityId,
        req: UpdateTransactionRequest,
    ) -> Result<Transaction, DomainError> {
        req.validate_domain()?;
        let mut tx = self.get_transaction(id).await?;
        if let Some(kind) = req.kind {
            tx.kind = kind;
        }
        if let Some(amount) = req.amount {
            tx.amount = amount;
        }
        if let Some(category) = req.category {
            category.trim().clone_into(&mut tx.category);
        }
        if let Some(description) = req.description {
            description.trim().clone_into(&mut tx.description);
        }
        if let Some(occurred_on) = req.occurred_on {
            tx.occurred_on = occurred_on;
        }
        tx.updated_at = Utc::now();
        self.finance.update_transaction(&tx).await?;
        Ok(tx)
    }

    /// Soft-deletes a transaction.
    pub async fn delete_transaction(&self, id: EntityId) -> Result<(), DomainError> {
        let _ = self.get_transaction(id).await?;
        self.finance.soft_delete_transaction(id, Utc::now()).await
    }

    /// Lists all active subscriptions sorted by next renewal date ascending.
    pub async fn list_subscriptions(&self) -> Result<Vec<Subscription>, DomainError> {
        let mut subs = self.finance.list_active_subscriptions().await?;
        subs.sort_by_key(|a| a.next_renewal_date);
        Ok(subs)
    }

    /// Fetches a single active subscription by ID.
    pub async fn get_subscription(&self, id: EntityId) -> Result<Subscription, DomainError> {
        self.finance
            .find_subscription_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("subscription {id} not found")))
    }

    /// Validates and creates a new recurring subscription.
    pub async fn create_subscription(
        &self,
        req: CreateSubscriptionRequest,
    ) -> Result<Subscription, DomainError> {
        req.validate_domain()?;
        let now = Utc::now();
        let sub = Subscription {
            id: EntityId::new(),
            name: req.name.trim().to_owned(),
            amount: req.amount,
            billing_cycle: req.billing_cycle,
            next_renewal_date: req.next_renewal_date,
            active: req.active.unwrap_or(true),
            notes: req
                .notes
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.finance.create_subscription(&sub).await?;
        Ok(sub)
    }

    /// Validates and updates an existing subscription.
    pub async fn update_subscription(
        &self,
        id: EntityId,
        req: UpdateSubscriptionRequest,
    ) -> Result<Subscription, DomainError> {
        req.validate_domain()?;
        let mut sub = self.get_subscription(id).await?;
        if let Some(name) = req.name {
            name.trim().clone_into(&mut sub.name);
        }
        if let Some(amount) = req.amount {
            sub.amount = amount;
        }
        if let Some(billing_cycle) = req.billing_cycle {
            sub.billing_cycle = billing_cycle;
        }
        if let Some(next_renewal_date) = req.next_renewal_date {
            sub.next_renewal_date = next_renewal_date;
        }
        if let Some(active) = req.active {
            sub.active = active;
        }
        if req.clear_notes {
            sub.notes = None;
        } else if let Some(notes) = req.notes {
            let trimmed = notes.trim().to_owned();
            sub.notes = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
        }
        sub.updated_at = Utc::now();
        self.finance.update_subscription(&sub).await?;
        Ok(sub)
    }

    /// Soft-deletes a subscription.
    pub async fn delete_subscription(&self, id: EntityId) -> Result<(), DomainError> {
        let _ = self.get_subscription(id).await?;
        self.finance.soft_delete_subscription(id, Utc::now()).await
    }
}
