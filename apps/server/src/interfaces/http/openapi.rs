use crate::interfaces::http::handlers::{auth, documents, finance, notes, sync, system, tasks};
use myland_core::{
    AuthResponse, AuthTokens, BillingCycle, CreateDocumentRequest, CreateHabitLogRequest,
    CreateHabitRequest, CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest,
    CreateTransactionRequest, Currency, CurrencyTotals, DashboardSummary, DocumentRecord,
    EntityDelta, EntityId, Habit, HabitLog, HealthResponse, LoginRequest, LogoutRequest, ModuleId,
    Money, Note, ProblemDetails, RefreshRequest, ReminderItem, ReminderKind, SearchHit,
    SetupRequest, Subscription, SyncCursor, SyncDeltaResponse, Task, TaskPriority, TaskStatus,
    Transaction, TransactionKind, UpdateDocumentRequest, UpdateHabitRequest, UpdateNoteRequest,
    UpdateSubscriptionRequest, UpdateTaskRequest, UpdateTransactionRequest, UserProfile,
};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

/// `OpenAPI` 3.1 specification for the `MyLand` VPS backend.
#[derive(Debug, OpenApi)]
#[openapi(
    info(
        title = "MyLand Personal Control Center API",
        version = "0.1.0",
        description = "Self-hosted single-user personal control center backend with Hexagonal Clean Architecture."
    ),
    modifiers(&SecurityAddon),
    paths(
        system::health,
        auth::setup,
        auth::login,
        auth::refresh,
        auth::logout,
        auth::me,
        sync::sync_delta,
        sync::dashboard_summary,
        tasks::list_tasks,
        tasks::get_task,
        tasks::create_task,
        tasks::update_task,
        tasks::delete_task,
        tasks::list_habits,
        tasks::get_habit,
        tasks::create_habit,
        tasks::update_habit,
        tasks::delete_habit,
        tasks::list_habit_logs,
        tasks::log_habit,
        tasks::delete_habit_log,
        notes::list_notes,
        notes::get_note,
        notes::create_note,
        notes::update_note,
        notes::delete_note,
        finance::list_transactions,
        finance::get_transaction,
        finance::create_transaction,
        finance::update_transaction,
        finance::delete_transaction,
        finance::list_subscriptions,
        finance::get_subscription,
        finance::create_subscription,
        finance::update_subscription,
        finance::delete_subscription,
        documents::list_documents,
        documents::get_document,
        documents::create_document,
        documents::update_document,
        documents::delete_document,
        documents::upload_document_file,
        documents::download_document_file,
    ),
    components(
        schemas(
            EntityId,
            Currency,
            Money,
            SyncCursor,
            ModuleId,
            TaskStatus,
            TaskPriority,
            Task,
            Habit,
            HabitLog,
            Note,
            TransactionKind,
            Transaction,
            BillingCycle,
            Subscription,
            DocumentRecord,
            SetupRequest,
            LoginRequest,
            RefreshRequest,
            LogoutRequest,
            AuthTokens,
            UserProfile,
            AuthResponse,
            CreateTaskRequest,
            UpdateTaskRequest,
            CreateHabitRequest,
            UpdateHabitRequest,
            CreateHabitLogRequest,
            CreateNoteRequest,
            UpdateNoteRequest,
            CreateTransactionRequest,
            UpdateTransactionRequest,
            CreateSubscriptionRequest,
            UpdateSubscriptionRequest,
            CreateDocumentRequest,
            UpdateDocumentRequest,
            EntityDelta<Task>,
            EntityDelta<Habit>,
            EntityDelta<HabitLog>,
            EntityDelta<Note>,
            EntityDelta<Transaction>,
            EntityDelta<Subscription>,
            EntityDelta<DocumentRecord>,
            SyncDeltaResponse,
            CurrencyTotals,
            ReminderKind,
            ReminderItem,
            DashboardSummary,
            SearchHit,
            HealthResponse,
            ProblemDetails,
        )
    ),
    tags(
        (name = "system", description = "Health and OpenAPI specification"),
        (name = "auth", description = "Single-user bootstrap and JWT authentication"),
        (name = "sync", description = "Incremental delta synchronization"),
        (name = "dashboard", description = "Cross-module summary and reminders"),
        (name = "tasks", description = "Personal tasks"),
        (name = "habits", description = "Recurring habits and completion logs"),
        (name = "notes", description = "Markdown knowledge vault"),
        (name = "finance", description = "Exact minor-unit transactions and subscriptions"),
        (name = "documents", description = "Document archive and binary file storage")
    )
)]
pub struct ApiDoc;

#[derive(Debug)]
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
