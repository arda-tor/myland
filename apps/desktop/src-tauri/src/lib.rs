//! Thin Tauri v2 desktop shell exposing `#[tauri::command]` bindings
//! that delegate directly to [`myland_local::MyLandLocalEngine`].

use std::path::PathBuf;
use std::sync::Arc;

use myland_core::{
    AuthResponse, CreateDocumentRequest, CreateHabitLogRequest, CreateHabitRequest,
    CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest, CreateTransactionRequest,
    DashboardSummary, DocumentRecord, EntityId, Habit, HabitLog, LoginRequest, Note, SearchHit,
    SetupRequest, Subscription, Task, Transaction, UpdateDocumentRequest, UpdateHabitRequest,
    UpdateNoteRequest, UpdateSubscriptionRequest, UpdateTaskRequest, UpdateTransactionRequest,
    UserProfile,
};
use myland_local::{
    FileTokenStore, LocalErrorPayload, MyLandLocalEngine, ReqwestApiClient, SqliteCache,
    SyncStatus, TokenStore,
};
use tauri::{Manager, State};
use tracing::error;

const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:8080";

/// Managed Tauri state wrapping the thread-safe local engine.
#[derive(Debug)]
pub struct AppState {
    engine: Arc<MyLandLocalEngine>,
}

type CommandResult<T> = Result<T, LocalErrorPayload>;

#[tauri::command]
async fn bootstrap(state: State<'_, AppState>) -> CommandResult<SyncStatus> {
    state
        .engine
        .bootstrap()
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn sync_now(state: State<'_, AppState>) -> CommandResult<SyncStatus> {
    state
        .engine
        .sync_now()
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn get_sync_status(state: State<'_, AppState>) -> CommandResult<SyncStatus> {
    state.engine.sync_status().map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn set_server_url(state: State<'_, AppState>, server_url: String) -> CommandResult<SyncStatus> {
    state
        .engine
        .set_server_url(&server_url)
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn auth_setup(state: State<'_, AppState>, req: SetupRequest) -> CommandResult<AuthResponse> {
    state
        .engine
        .setup(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn auth_login(state: State<'_, AppState>, req: LoginRequest) -> CommandResult<AuthResponse> {
    state
        .engine
        .login(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn auth_logout(
    state: State<'_, AppState>,
    clear_local_cache: Option<bool>,
) -> CommandResult<()> {
    state
        .engine
        .logout(clear_local_cache.unwrap_or(false))
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn auth_me(state: State<'_, AppState>) -> CommandResult<UserProfile> {
    state.engine.me().await.map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn get_dashboard_summary(state: State<'_, AppState>) -> CommandResult<DashboardSummary> {
    state
        .engine
        .dashboard_summary()
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn universal_search(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> CommandResult<Vec<SearchHit>> {
    state
        .engine
        .universal_search(&query, limit.unwrap_or(20))
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_tasks(state: State<'_, AppState>) -> CommandResult<Vec<Task>> {
    state.engine.list_tasks().map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn create_task(state: State<'_, AppState>, req: CreateTaskRequest) -> CommandResult<Task> {
    state
        .engine
        .create_task(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn update_task(
    state: State<'_, AppState>,
    id: EntityId,
    req: UpdateTaskRequest,
) -> CommandResult<Task> {
    state
        .engine
        .update_task(id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn delete_task(state: State<'_, AppState>, id: EntityId) -> CommandResult<()> {
    state
        .engine
        .delete_task(id)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_habits(state: State<'_, AppState>) -> CommandResult<Vec<Habit>> {
    state.engine.list_habits().map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_habit_logs(
    state: State<'_, AppState>,
    habit_id: Option<EntityId>,
) -> CommandResult<Vec<HabitLog>> {
    state
        .engine
        .list_habit_logs(habit_id)
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn create_habit(state: State<'_, AppState>, req: CreateHabitRequest) -> CommandResult<Habit> {
    state
        .engine
        .create_habit(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn update_habit(
    state: State<'_, AppState>,
    id: EntityId,
    req: UpdateHabitRequest,
) -> CommandResult<Habit> {
    state
        .engine
        .update_habit(id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn delete_habit(state: State<'_, AppState>, id: EntityId) -> CommandResult<()> {
    state
        .engine
        .delete_habit(id)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn log_habit(
    state: State<'_, AppState>,
    habit_id: EntityId,
    req: CreateHabitLogRequest,
) -> CommandResult<HabitLog> {
    state
        .engine
        .log_habit(habit_id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_notes(state: State<'_, AppState>) -> CommandResult<Vec<Note>> {
    state.engine.list_notes().map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn create_note(state: State<'_, AppState>, req: CreateNoteRequest) -> CommandResult<Note> {
    state
        .engine
        .create_note(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn update_note(
    state: State<'_, AppState>,
    id: EntityId,
    req: UpdateNoteRequest,
) -> CommandResult<Note> {
    state
        .engine
        .update_note(id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn delete_note(state: State<'_, AppState>, id: EntityId) -> CommandResult<()> {
    state
        .engine
        .delete_note(id)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_transactions(state: State<'_, AppState>) -> CommandResult<Vec<Transaction>> {
    state
        .engine
        .list_transactions()
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn create_transaction(
    state: State<'_, AppState>,
    req: CreateTransactionRequest,
) -> CommandResult<Transaction> {
    state
        .engine
        .create_transaction(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn update_transaction(
    state: State<'_, AppState>,
    id: EntityId,
    req: UpdateTransactionRequest,
) -> CommandResult<Transaction> {
    state
        .engine
        .update_transaction(id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn delete_transaction(state: State<'_, AppState>, id: EntityId) -> CommandResult<()> {
    state
        .engine
        .delete_transaction(id)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_subscriptions(state: State<'_, AppState>) -> CommandResult<Vec<Subscription>> {
    state
        .engine
        .list_subscriptions()
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn create_subscription(
    state: State<'_, AppState>,
    req: CreateSubscriptionRequest,
) -> CommandResult<Subscription> {
    state
        .engine
        .create_subscription(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn update_subscription(
    state: State<'_, AppState>,
    id: EntityId,
    req: UpdateSubscriptionRequest,
) -> CommandResult<Subscription> {
    state
        .engine
        .update_subscription(id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn delete_subscription(state: State<'_, AppState>, id: EntityId) -> CommandResult<()> {
    state
        .engine
        .delete_subscription(id)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
fn list_documents(state: State<'_, AppState>) -> CommandResult<Vec<DocumentRecord>> {
    state
        .engine
        .list_documents()
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn create_document(
    state: State<'_, AppState>,
    req: CreateDocumentRequest,
) -> CommandResult<DocumentRecord> {
    state
        .engine
        .create_document(&req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn update_document(
    state: State<'_, AppState>,
    id: EntityId,
    req: UpdateDocumentRequest,
) -> CommandResult<DocumentRecord> {
    state
        .engine
        .update_document(id, &req)
        .await
        .map_err(|err| err.to_ipc_error())
}

#[tauri::command]
async fn delete_document(state: State<'_, AppState>, id: EntityId) -> CommandResult<()> {
    state
        .engine
        .delete_document(id)
        .await
        .map_err(|err| err.to_ipc_error())
}

fn build_engine(data_dir: PathBuf) -> Result<MyLandLocalEngine, String> {
    let cache_path = data_dir.join("myland-cache.sqlite");
    let token_path = data_dir.join("myland-session.json");

    let cache = Arc::new(SqliteCache::open(&cache_path).map_err(|e| e.to_string())?);
    let token_store: Arc<dyn TokenStore> = Arc::new(FileTokenStore::new(token_path));

    let configured_url = token_store
        .load()
        .ok()
        .flatten()
        .map(|session| session.server_url)
        .filter(|url| !url.trim().is_empty())
        .or_else(|| std::env::var("MYLAND_SERVER_URL").ok())
        .unwrap_or_else(|| DEFAULT_SERVER_URL.to_owned());

    let remote = Arc::new(
        ReqwestApiClient::new(configured_url, Arc::clone(&token_store))
            .map_err(|e| e.to_string())?,
    );

    Ok(MyLandLocalEngine::new(cache, token_store, remote))
}

/// Launches the Tauri v2 desktop application.
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();

    let builder = tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".myland-data"));
            let engine = build_engine(data_dir).map_err(|msg| std::io::Error::other(msg))?;
            app.manage(AppState {
                engine: Arc::new(engine),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            sync_now,
            get_sync_status,
            set_server_url,
            auth_setup,
            auth_login,
            auth_logout,
            auth_me,
            get_dashboard_summary,
            universal_search,
            list_tasks,
            create_task,
            update_task,
            delete_task,
            list_habits,
            list_habit_logs,
            create_habit,
            update_habit,
            delete_habit,
            log_habit,
            list_notes,
            create_note,
            update_note,
            delete_note,
            list_transactions,
            create_transaction,
            update_transaction,
            delete_transaction,
            list_subscriptions,
            create_subscription,
            update_subscription,
            delete_subscription,
            list_documents,
            create_document,
            update_document,
            delete_document,
        ]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        error!(error = %err, "failed to run MyLand desktop application");
    }
}
