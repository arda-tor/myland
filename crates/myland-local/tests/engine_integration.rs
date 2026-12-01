//! Integration and unit tests for `myland-local` covering SQLite WAL + FTS5,
//! delta sync, token refresh, and strict offline read-only write guards.

use std::error::Error;
use std::sync::Arc;

use chrono::{NaiveDate, Utc};
use myland_core::{
    AuthTokens, BillingCycle, CreateDocumentRequest, CreateHabitLogRequest, CreateHabitRequest,
    CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest, CreateTransactionRequest,
    Currency, DocumentRecord, EntityDelta, EntityId, Habit, HabitLog, ModuleId, Money, Note,
    Subscription, SyncDeltaResponse, Task, TaskPriority, TaskStatus, Transaction, TransactionKind,
    UpdateDocumentRequest, UpdateHabitRequest, UpdateNoteRequest, UpdateSubscriptionRequest,
    UpdateTaskRequest, UpdateTransactionRequest,
};
use myland_local::{
    ConnectivityState, FileTokenStore, LocalError, MemoryTokenStore, MyLandLocalEngine,
    ReqwestApiClient, SqliteCache, StoredSession, TokenStore,
};
use tempfile::TempDir;
use wiremock::matchers::{header, header_exists, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn sample_date(y: i32, m: u32, d: u32) -> Result<NaiveDate, Box<dyn Error>> {
    NaiveDate::from_ymd_opt(y, m, d).ok_or_else(|| "invalid test date".into())
}

fn sample_session(server_url: &str) -> StoredSession {
    StoredSession {
        server_url: server_url.to_owned(),
        access_token: "initial-access-token".to_owned(),
        refresh_token: "initial-refresh-token".to_owned(),
        access_expires_at: None,
    }
}

#[allow(clippy::too_many_lines)]
fn sample_delta() -> Result<SyncDeltaResponse, Box<dyn Error>> {
    let now = Utc::now();
    let habit_id = EntityId::new();

    Ok(SyncDeltaResponse {
        server_cursor: now,
        tasks: EntityDelta {
            changed: vec![Task {
                id: EntityId::new(),
                title: "Pasaport yenileme randevusu".to_owned(),
                description: Some("Nüfus müdürlüğü biyometrik fotoğraf".to_owned()),
                status: TaskStatus::InProgress,
                priority: TaskPriority::High,
                due_date: Some(sample_date(2026, 12, 10)?),
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
        habits: EntityDelta {
            changed: vec![Habit {
                id: habit_id,
                name: "Sabah yürüyüşü".to_owned(),
                target_per_week: 5,
                active: true,
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
        habit_logs: EntityDelta {
            changed: vec![HabitLog {
                id: EntityId::new(),
                habit_id,
                logged_date: now.date_naive(),
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
        notes: EntityDelta {
            changed: vec![Note {
                id: EntityId::new(),
                title: "VPS Yedekleme Prosedürü".to_owned(),
                content_markdown: "# Yedekleme\nPostgreSQL pg_dump ile günlük arşiv.".to_owned(),
                tags: vec!["sunucu".to_owned(), "yedek".to_owned()],
                folder: Some("Altyapı/Sunucu".to_owned()),
                pinned: true,
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
        transactions: EntityDelta {
            changed: vec![Transaction {
                id: EntityId::new(),
                kind: TransactionKind::Expense,
                amount: Money::new(145_000, Currency::TRY),
                category: "Market".to_owned(),
                description: "Haftalık mutfak alışverişi".to_owned(),
                occurred_on: now.date_naive(),
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
        subscriptions: EntityDelta {
            changed: vec![Subscription {
                id: EntityId::new(),
                name: "Hetzner Bulut Sunucu".to_owned(),
                amount: Money::new(899, Currency::EUR),
                billing_cycle: BillingCycle::Monthly,
                next_renewal_date: sample_date(2026, 12, 18)?,
                active: true,
                notes: Some("MyLand VPS barındırma".to_owned()),
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
        documents: EntityDelta {
            changed: vec![DocumentRecord {
                id: EntityId::new(),
                title: "Kira Sözleşmesi 2026".to_owned(),
                category: "Sözleşme".to_owned(),
                file_name: "kira-2026.pdf".to_owned(),
                mime_type: "application/pdf".to_owned(),
                size_bytes: 248_120,
                sha256: "abc123def456".to_owned(),
                expires_on: Some(sample_date(2026, 12, 25)?),
                notes: Some("Yıllık yenileme takibi".to_owned()),
                created_at: now,
                updated_at: now,
                deleted_at: None,
            }],
            deleted: Vec::new(),
        },
    })
}

#[test]
fn sqlite_wal_mode_and_file_token_store_permissions() -> Result<(), Box<dyn Error>> {
    let dir = TempDir::new()?;
    let db_path = dir.path().join("cache.sqlite");
    let cache = SqliteCache::open(&db_path)?;
    assert_eq!(cache.journal_mode()?.to_ascii_lowercase(), "wal");

    let token_path = dir.path().join("session.json");
    let store = FileTokenStore::new(&token_path);
    assert!(store.load()?.is_none());

    let session = sample_session("https://myland.example.com");
    store.save(&session)?;
    assert_eq!(store.load()?, Some(session));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&token_path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    store.clear()?;
    assert!(store.load()?.is_none());
    Ok(())
}

#[test]
fn legacy_sqlite_cache_without_folder_column_migrates_cleanly() -> Result<(), Box<dyn Error>> {
    let dir = TempDir::new()?;
    let db_path = dir.path().join("legacy-cache.sqlite");

    // Simulate pre-v2 SQLite schema without `notes.folder`.
    {
        let conn = rusqlite::Connection::open(&db_path)?;
        conn.execute_batch(
            "CREATE TABLE notes (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                content_markdown TEXT NOT NULL,
                tags_json TEXT NOT NULL,
                pinned INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                deleted_at TEXT
            );",
        )?;
    }

    let cache = SqliteCache::open(&db_path)?;
    let now = Utc::now();
    let note = Note {
        id: EntityId::new(),
        title: "Eski DB Notu".to_owned(),
        content_markdown: "Klasör göçü doğrulaması.".to_owned(),
        tags: vec!["migrasyon".to_owned()],
        folder: Some("Altyapı/Sunucu".to_owned()),
        pinned: false,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    };
    cache.upsert_note(&note)?;

    let loaded = cache.list_notes()?;
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].folder.as_deref(), Some("Altyapı/Sunucu"));
    assert_eq!(cache.universal_search("Altyapı", 10)?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn delta_sync_populates_cache_and_fts5_search_works() -> Result<(), Box<dyn Error>> {
    let server = MockServer::start().await;
    let delta = sample_delta()?;

    Mock::given(method("GET"))
        .and(path("/api/v1/sync"))
        .and(header("authorization", "Bearer initial-access-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&delta))
        .expect(1)
        .mount(&server)
        .await;

    let cache = Arc::new(SqliteCache::open_in_memory()?);
    let tokens: Arc<dyn TokenStore> = Arc::new(MemoryTokenStore::with_session(sample_session(
        &server.uri(),
    )));
    let remote = Arc::new(ReqwestApiClient::new(server.uri(), Arc::clone(&tokens))?);
    let engine = MyLandLocalEngine::new(Arc::clone(&cache), tokens, remote);

    let status = engine.bootstrap().await?;
    assert_eq!(status.connectivity, ConnectivityState::Online);
    assert!(status.last_cursor.is_some());
    assert!(status.last_synced_at.is_some());

    assert_eq!(engine.list_tasks()?.len(), 1);
    assert_eq!(engine.list_habits()?.len(), 1);
    assert_eq!(engine.list_habit_logs(None)?.len(), 1);
    let notes = engine.list_notes()?;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].folder.as_deref(), Some("Altyapı/Sunucu"));
    assert_eq!(engine.list_transactions()?.len(), 1);
    assert_eq!(engine.list_subscriptions()?.len(), 1);
    assert_eq!(engine.list_documents()?.len(), 1);

    let task_hits = engine.universal_search("Pasaport", 10)?;
    assert_eq!(task_hits.len(), 1);
    assert_eq!(task_hits[0].module, ModuleId::Tasks);

    let note_hits = engine.universal_search("pg_dump", 10)?;
    assert_eq!(note_hits.len(), 1);
    assert_eq!(note_hits[0].module, ModuleId::Notes);

    let folder_hits = engine.universal_search("Altyapı", 10)?;
    assert_eq!(folder_hits.len(), 1);
    assert_eq!(folder_hits[0].module, ModuleId::Notes);

    let sub_hits = engine.universal_search("Hetzner", 10)?;
    assert_eq!(sub_hits.len(), 1);
    assert_eq!(sub_hits[0].module, ModuleId::Finance);

    let doc_hits = engine.universal_search("Sözleşmesi", 10)?;
    assert_eq!(doc_hits.len(), 1);
    assert_eq!(doc_hits[0].module, ModuleId::Documents);

    // Special characters must never trigger FTS5 syntax errors.
    let weird_hits = engine.universal_search("AND \"OR\" (***) :::", 10)?;
    assert_eq!(weird_hits.len(), 0);

    let summary = engine.dashboard_summary()?;
    assert_eq!(summary.open_tasks_count, 1);
    assert_eq!(summary.active_habits_count, 1);
    assert_eq!(summary.pinned_notes_count, 1);
    assert_eq!(summary.active_subscriptions_count, 1);
    assert_eq!(summary.total_documents_count, 1);
    assert_eq!(summary.monthly_finance.len(), 1);
    assert_eq!(summary.monthly_finance[0].expense_minor_units, 145_000);

    Ok(())
}

#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn offline_read_only_serves_reads_and_blocks_every_write() -> Result<(), Box<dyn Error>> {
    let server = MockServer::start().await;
    let delta = sample_delta()?;
    let existing_task_id = delta.tasks.changed[0].id;
    let existing_habit_id = delta.habits.changed[0].id;
    let existing_note_id = delta.notes.changed[0].id;
    let existing_tx_id = delta.transactions.changed[0].id;
    let existing_sub_id = delta.subscriptions.changed[0].id;
    let existing_doc_id = delta.documents.changed[0].id;

    Mock::given(method("GET"))
        .and(path("/api/v1/sync"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&delta))
        .mount(&server)
        .await;

    let server_uri = server.uri();
    let cache = Arc::new(SqliteCache::open_in_memory()?);
    let tokens: Arc<dyn TokenStore> =
        Arc::new(MemoryTokenStore::with_session(sample_session(&server_uri)));
    let remote = Arc::new(ReqwestApiClient::new(server_uri, Arc::clone(&tokens))?);
    let engine = MyLandLocalEngine::new(Arc::clone(&cache), tokens, remote);

    // 1. Sync while online.
    let online_status = engine.sync_now().await?;
    assert_eq!(online_status.connectivity, ConnectivityState::Online);

    // 2. Shut down the VPS mock server and point to a guaranteed-closed port to simulate outage.
    drop(server);
    let closed_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let closed_addr = closed_listener.local_addr()?;
    drop(closed_listener);
    engine.set_server_url(&format!("http://{closed_addr}"))?;

    // 3. Sync transitions cleanly into OfflineReadOnly without losing cache.
    let offline_status = engine.sync_now().await?;
    assert_eq!(
        offline_status.connectivity,
        ConnectivityState::OfflineReadOnly
    );

    // 4. All reads and FTS5 universal search still succeed offline.
    assert_eq!(engine.list_tasks()?.len(), 1);
    assert_eq!(engine.list_habits()?.len(), 1);
    assert_eq!(engine.list_notes()?.len(), 1);
    assert_eq!(engine.list_transactions()?.len(), 1);
    assert_eq!(engine.list_subscriptions()?.len(), 1);
    assert_eq!(engine.list_documents()?.len(), 1);
    assert_eq!(engine.universal_search("Pasaport", 10)?.len(), 1);
    assert_eq!(engine.dashboard_summary()?.open_tasks_count, 1);

    // 5. EVERY write operation must return Err(LocalError::OfflineReadOnly) and leave cache untouched.
    let today = Utc::now().date_naive();

    assert_eq!(
        engine
            .create_task(&CreateTaskRequest {
                title: "Çevrimdışı görev".to_owned(),
                description: None,
                status: None,
                priority: None,
                due_date: None,
            })
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .update_task(
                existing_task_id,
                &UpdateTaskRequest {
                    status: Some(TaskStatus::Done),
                    ..UpdateTaskRequest::default()
                },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine.delete_task(existing_task_id).await,
        Err(LocalError::OfflineReadOnly)
    );

    assert_eq!(
        engine
            .create_habit(&CreateHabitRequest {
                name: "Kitap okuma".to_owned(),
                target_per_week: 5,
                active: Some(true),
            })
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .update_habit(
                existing_habit_id,
                &UpdateHabitRequest {
                    active: Some(false),
                    ..UpdateHabitRequest::default()
                },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine.delete_habit(existing_habit_id).await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .log_habit(
                existing_habit_id,
                &CreateHabitLogRequest { logged_date: today },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );

    assert_eq!(
        engine
            .create_note(&CreateNoteRequest {
                title: "Çevrimdışı not".to_owned(),
                content_markdown: "Deneme".to_owned(),
                tags: Vec::new(),
                folder: Some("Kişisel".to_owned()),
                pinned: Some(false),
            })
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .update_note(
                existing_note_id,
                &UpdateNoteRequest {
                    pinned: Some(false),
                    ..UpdateNoteRequest::default()
                },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine.delete_note(existing_note_id).await,
        Err(LocalError::OfflineReadOnly)
    );

    assert_eq!(
        engine
            .create_transaction(&CreateTransactionRequest {
                kind: TransactionKind::Expense,
                amount: Money::new(5_000, Currency::TRY),
                category: "Ulaşım".to_owned(),
                description: "Metro".to_owned(),
                occurred_on: today,
            })
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .update_transaction(
                existing_tx_id,
                &UpdateTransactionRequest {
                    category: Some("Yeni".to_owned()),
                    ..UpdateTransactionRequest::default()
                },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine.delete_transaction(existing_tx_id).await,
        Err(LocalError::OfflineReadOnly)
    );

    assert_eq!(
        engine
            .create_subscription(&CreateSubscriptionRequest {
                name: "Alan Adı".to_owned(),
                amount: Money::new(1_200, Currency::USD),
                billing_cycle: BillingCycle::Yearly,
                next_renewal_date: today,
                active: Some(true),
                notes: None,
            })
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .update_subscription(
                existing_sub_id,
                &UpdateSubscriptionRequest {
                    active: Some(false),
                    ..UpdateSubscriptionRequest::default()
                },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine.delete_subscription(existing_sub_id).await,
        Err(LocalError::OfflineReadOnly)
    );

    assert_eq!(
        engine
            .create_document(&CreateDocumentRequest {
                title: "Yeni Fatura".to_owned(),
                category: "Garanti".to_owned(),
                file_name: None,
                mime_type: None,
                expires_on: None,
                notes: None,
            })
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine
            .update_document(
                existing_doc_id,
                &UpdateDocumentRequest {
                    title: Some("Değiştirildi".to_owned()),
                    ..UpdateDocumentRequest::default()
                },
            )
            .await,
        Err(LocalError::OfflineReadOnly)
    );
    assert_eq!(
        engine.delete_document(existing_doc_id).await,
        Err(LocalError::OfflineReadOnly)
    );

    // Cache remains completely unchanged after every rejected offline write.
    assert_eq!(engine.list_tasks()?.len(), 1);
    assert_eq!(engine.list_tasks()?[0].status, TaskStatus::InProgress);
    assert_eq!(engine.list_habits()?.len(), 1);
    assert_eq!(engine.list_habit_logs(None)?.len(), 1);
    assert_eq!(engine.list_notes()?.len(), 1);
    assert_eq!(engine.list_transactions()?.len(), 1);
    assert_eq!(engine.list_subscriptions()?.len(), 1);
    assert_eq!(engine.list_documents()?.len(), 1);

    Ok(())
}

#[tokio::test]
async fn online_recovery_writes_update_cache_and_refresh_tokens_on_401()
-> Result<(), Box<dyn Error>> {
    let cache = Arc::new(SqliteCache::open_in_memory()?);
    let tokens: Arc<dyn TokenStore> = Arc::new(MemoryTokenStore::with_session(sample_session(
        "http://127.0.0.1:9",
    )));
    let remote = Arc::new(ReqwestApiClient::new(
        "http://127.0.0.1:9",
        Arc::clone(&tokens),
    )?);
    let engine = MyLandLocalEngine::new(Arc::clone(&cache), Arc::clone(&tokens), remote);

    // Starts unreachable -> enters OfflineReadOnly.
    let status = engine.sync_now().await?;
    assert_eq!(status.connectivity, ConnectivityState::OfflineReadOnly);

    // VPS comes online on a live MockServer.
    let server = MockServer::start().await;
    engine.set_server_url(&server.uri())?;

    let empty_delta = SyncDeltaResponse {
        server_cursor: Utc::now(),
        tasks: EntityDelta::default(),
        habits: EntityDelta::default(),
        habit_logs: EntityDelta::default(),
        notes: EntityDelta::default(),
        transactions: EntityDelta::default(),
        subscriptions: EntityDelta::default(),
        documents: EntityDelta::default(),
    };
    Mock::given(method("GET"))
        .and(path("/api/v1/sync"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&empty_delta))
        .mount(&server)
        .await;

    let recovered = engine.sync_now().await?;
    assert_eq!(recovered.connectivity, ConnectivityState::Online);

    // First POST /api/v1/tasks returns 401 with expired token -> triggers refresh -> retry succeeds.
    let now = Utc::now();
    let created_task = Task {
        id: EntityId::new(),
        title: "Elektrik faturası otomatiği".to_owned(),
        description: Some("Banka talimatını doğrula".to_owned()),
        status: TaskStatus::Todo,
        priority: TaskPriority::Medium,
        due_date: None,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    };

    Mock::given(method("POST"))
        .and(path("/api/v1/tasks"))
        .and(header("authorization", "Bearer initial-access-token"))
        .and(header_exists("Idempotency-Key"))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api/v1/auth/refresh"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&AuthTokens {
            access_token: "fresh-access-token".to_owned(),
            refresh_token: "rotated-refresh-token".to_owned(),
            token_type: "Bearer".to_owned(),
            expires_in_seconds: 900,
        }))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/api/v1/tasks"))
        .and(header("authorization", "Bearer fresh-access-token"))
        .and(header_exists("Idempotency-Key"))
        .respond_with(ResponseTemplate::new(201).set_body_json(&created_task))
        .expect(1)
        .mount(&server)
        .await;

    let returned = engine
        .create_task(&CreateTaskRequest {
            title: "Elektrik faturası otomatiği".to_owned(),
            description: Some("Banka talimatını doğrula".to_owned()),
            status: Some(TaskStatus::Todo),
            priority: Some(TaskPriority::Medium),
            due_date: None,
        })
        .await?;

    assert_eq!(returned.id, created_task.id);
    assert_eq!(engine.list_tasks()?.len(), 1);
    assert_eq!(engine.universal_search("Elektrik", 10)?.len(), 1);

    let saved_session = tokens
        .load()?
        .ok_or("expected saved session after refresh")?;
    assert_eq!(saved_session.access_token, "fresh-access-token");
    assert_eq!(saved_session.refresh_token, "rotated-refresh-token");

    Ok(())
}
