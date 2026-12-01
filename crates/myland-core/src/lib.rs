//! Shared domain models, value objects, DTOs, and errors for `MyLand`.

pub mod dto;
pub mod error;
pub mod models;
pub mod value_objects;

pub use dto::{
    AuthResponse, AuthTokens, CreateDocumentRequest, CreateHabitLogRequest, CreateHabitRequest,
    CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest, CreateTransactionRequest,
    CurrencyTotals, DashboardSummary, DomainValidate, EntityDelta, HealthResponse, LoginRequest,
    LogoutRequest, ProblemDetails, RefreshRequest, ReminderItem, ReminderKind, SearchHit,
    SetupRequest, SyncDeltaResponse, UpdateDocumentRequest, UpdateHabitRequest, UpdateNoteRequest,
    UpdateSubscriptionRequest, UpdateTaskRequest, UpdateTransactionRequest, UserProfile,
};
pub use error::DomainError;
pub use models::{
    BillingCycle, DocumentRecord, Habit, HabitLog, Note, Subscription, Task, TaskPriority,
    TaskStatus, Transaction, TransactionKind,
};
pub use value_objects::{Currency, EntityId, ModuleId, Money, SyncCursor};

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, Utc};
    use std::error::Error;
    use std::str::FromStr;

    #[test]
    fn entity_id_generates_v7_and_roundtrips() -> Result<(), Box<dyn Error>> {
        let id = EntityId::new();
        assert_eq!(id.as_uuid().get_version_num(), 7);

        let serialized = serde_json::to_string(&id)?;
        let deserialized: EntityId = serde_json::from_str(&serialized)?;
        assert_eq!(id, deserialized);

        let parsed = EntityId::from_str(&id.to_string())?;
        assert_eq!(id, parsed);
        Ok(())
    }

    #[test]
    fn money_checked_arithmetic_and_guards() -> Result<(), Box<dyn Error>> {
        let a = Money::new(15_050, Currency::TRY);
        let b = Money::new(4_950, Currency::TRY);
        let sum = a.checked_add(b)?;
        assert_eq!(sum, Money::new(20_000, Currency::TRY));

        let diff = a.checked_sub(b)?;
        assert_eq!(diff, Money::new(10_100, Currency::TRY));

        let usd = Money::new(100, Currency::USD);
        assert_eq!(
            a.checked_add(usd),
            Err(DomainError::CurrencyMismatch {
                expected: Currency::TRY,
                actual: Currency::USD,
            })
        );
        assert_eq!(
            a.checked_sub(usd),
            Err(DomainError::CurrencyMismatch {
                expected: Currency::TRY,
                actual: Currency::USD,
            })
        );

        let max_try = Money::new(i64::MAX, Currency::TRY);
        let one_try = Money::new(1, Currency::TRY);
        assert_eq!(max_try.checked_add(one_try), Err(DomainError::Overflow));

        let min_try = Money::new(i64::MIN, Currency::TRY);
        assert_eq!(min_try.checked_sub(one_try), Err(DomainError::Overflow));
        assert_eq!(min_try.checked_neg(), Err(DomainError::Overflow));
        Ok(())
    }

    #[test]
    fn dto_validation_enforces_domain_rules() -> Result<(), Box<dyn Error>> {
        let empty_task = CreateTaskRequest {
            title: "   ".to_owned(),
            description: None,
            status: None,
            priority: None,
            due_date: None,
        };
        assert!(empty_task.validate_domain().is_err());

        let valid_task = CreateTaskRequest {
            title: "Vergi beyannamesini kontrol et".to_owned(),
            description: Some("Gelir idaresi portalından doğrula".to_owned()),
            status: Some(TaskStatus::Todo),
            priority: Some(TaskPriority::High),
            due_date: NaiveDate::from_ymd_opt(2026, 12, 15),
        };
        valid_task.validate_domain()?;

        let invalid_habit = CreateHabitRequest {
            name: "Koşu".to_owned(),
            target_per_week: 8,
            active: Some(true),
        };
        assert!(invalid_habit.validate_domain().is_err());

        let zero_tx = CreateTransactionRequest {
            kind: TransactionKind::Expense,
            amount: Money::zero(Currency::TRY),
            category: "Market".to_owned(),
            description: String::new(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 12, 1).ok_or("invalid test date")?,
        };
        assert!(zero_tx.validate_domain().is_err());

        let weak_setup = SetupRequest {
            email: "arda@example.com".to_owned(),
            display_name: "Arda".to_owned(),
            password: "short".to_owned(),
        };
        assert!(weak_setup.validate_domain().is_err());

        let valid_setup = SetupRequest {
            email: "arda@example.com".to_owned(),
            display_name: "Arda Tor".to_owned(),
            password: "super-secure-passphrase-123".to_owned(),
        };
        valid_setup.validate_domain()?;
        Ok(())
    }

    #[test]
    fn sync_delta_and_problem_details_serde_roundtrip() -> Result<(), Box<dyn Error>> {
        let now = Utc::now();
        let due = NaiveDate::from_ymd_opt(2026, 12, 20).ok_or("invalid test date")?;
        let task = Task {
            id: EntityId::new(),
            title: "Pasaport yenileme".to_owned(),
            description: None,
            status: TaskStatus::InProgress,
            priority: TaskPriority::High,
            due_date: Some(due),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        let deleted_id = EntityId::new();
        let delta = SyncDeltaResponse {
            server_cursor: now,
            tasks: EntityDelta {
                changed: vec![task],
                deleted: vec![deleted_id],
            },
            habits: EntityDelta::default(),
            habit_logs: EntityDelta::default(),
            notes: EntityDelta::default(),
            transactions: EntityDelta::default(),
            subscriptions: EntityDelta::default(),
            documents: EntityDelta::default(),
        };

        let json = serde_json::to_string(&delta)?;
        let parsed: SyncDeltaResponse = serde_json::from_str(&json)?;
        assert_eq!(delta, parsed);

        let problem = ProblemDetails::not_found("task not found").with_instance("/api/v1/tasks/1");
        let p_json = serde_json::to_string(&problem)?;
        assert!(p_json.contains("\"type\":\"https://myland.local/problems/not_found\""));
        let p_parsed: ProblemDetails = serde_json::from_str(&p_json)?;
        assert_eq!(problem, p_parsed);
        Ok(())
    }
}
