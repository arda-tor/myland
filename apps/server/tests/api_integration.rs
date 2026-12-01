use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use chrono::{Duration, Utc};
use myland_core::{
    AuthResponse, AuthTokens, BillingCycle, CreateDocumentRequest, CreateHabitLogRequest,
    CreateHabitRequest, CreateNoteRequest, CreateSubscriptionRequest, CreateTaskRequest,
    CreateTransactionRequest, Currency, DashboardSummary, DocumentRecord, EntityId, Habit,
    HabitLog, HealthResponse, LoginRequest, LogoutRequest, Money, Note, ProblemDetails,
    RefreshRequest, SetupRequest, Subscription, SyncDeltaResponse, Task, TaskPriority, TaskStatus,
    Transaction, TransactionKind, UpdateDocumentRequest, UpdateHabitRequest, UpdateNoteRequest,
    UpdateSubscriptionRequest, UpdateTaskRequest, UpdateTransactionRequest, UserProfile,
};
use myland_server::domain::ports::BlobStore;
use myland_server::infrastructure::storage::LocalBlobStore;
use myland_server::{AppState, build_router};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::error::Error;
use tower::ServiceExt;

const TEST_JWT_SECRET: &str = "myland-test-jwt-secret-at-least-32-chars-long";

fn test_app() -> Result<Router, Box<dyn Error>> {
    let state = AppState::in_memory(TEST_JWT_SECRET)?;
    Ok(build_router(state))
}

async fn send_json<T: Serialize>(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    idempotency_key: Option<&str>,
    body: Option<&T>,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    if let Some(key) = idempotency_key {
        builder = builder.header("idempotency-key", key);
    }
    let req = if let Some(payload) = body {
        let bytes = serde_json::to_vec(payload)?;
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(bytes))?
    } else {
        builder.body(Body::empty())?
    };

    let response = app.clone().oneshot(req).await?;
    let status = response.status();
    let headers = response.headers().clone();
    let raw = to_bytes(response.into_body(), 10 * 1024 * 1024).await?;
    Ok((status, headers, raw.to_vec()))
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Box<dyn Error>> {
    Ok(serde_json::from_slice(bytes)?)
}

async fn bootstrap_owner(app: &Router) -> Result<AuthResponse, Box<dyn Error>> {
    let setup_req = SetupRequest {
        email: "arda@myland.local".to_owned(),
        display_name: "Arda Tor".to_owned(),
        password: "very-strong-passphrase-2026".to_owned(),
    };
    let (status, _, body) = send_json(
        app,
        Method::POST,
        "/api/v1/auth/setup",
        None,
        None,
        Some(&setup_req),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    decode(&body)
}

#[tokio::test]
async fn health_and_openapi_endpoints_work() -> Result<(), Box<dyn Error>> {
    let app = test_app()?;

    let (status, headers, body) =
        send_json::<()>(&app, Method::GET, "/api/v1/health", None, None, None).await?;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.contains_key("x-request-id"));
    let health: HealthResponse = decode(&body)?;
    assert_eq!(health.status, "ok");

    let (spec_status, _, spec_body) =
        send_json::<()>(&app, Method::GET, "/api/v1/openapi.json", None, None, None).await?;
    assert_eq!(spec_status, StatusCode::OK);
    let spec_val: serde_json::Value = decode(&spec_body)?;
    assert!(spec_val.get("paths").is_some());
    assert!(spec_val["paths"].get("/api/v1/sync").is_some());
    Ok(())
}

#[tokio::test]
async fn auth_single_user_guard_and_login() -> Result<(), Box<dyn Error>> {
    let app = test_app()?;

    // Protected route rejects unauthenticated access with RFC 7807 401.
    let (unauth_status, unauth_headers, unauth_body) =
        send_json::<()>(&app, Method::GET, "/api/v1/tasks", None, None, None).await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        unauth_headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/problem+json")
    );
    let problem: ProblemDetails = decode(&unauth_body)?;
    assert_eq!(problem.status, 401);

    // First setup succeeds.
    let auth = bootstrap_owner(&app).await?;
    assert_eq!(auth.user.email, "arda@myland.local");

    // Second setup must be rejected with 409 Conflict.
    let second_setup = SetupRequest {
        email: "attacker@example.com".to_owned(),
        display_name: "Attacker".to_owned(),
        password: "another-strong-password-123".to_owned(),
    };
    let (dup_status, _, dup_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/setup",
        None,
        None,
        Some(&second_setup),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);
    let dup_problem: ProblemDetails = decode(&dup_body)?;
    assert_eq!(dup_problem.code.as_deref(), Some("setup_already_completed"));

    // Wrong password rejected.
    let bad_login = LoginRequest {
        email: "arda@myland.local".to_owned(),
        password: "wrong-password-123".to_owned(),
    };
    let (bad_status, _, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        None,
        Some(&bad_login),
    )
    .await?;
    assert_eq!(bad_status, StatusCode::UNAUTHORIZED);

    // Valid login succeeds (case-insensitive email).
    let good_login = LoginRequest {
        email: "ARDA@myland.local".to_owned(),
        password: "very-strong-passphrase-2026".to_owned(),
    };
    let (login_status, _, login_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        None,
        Some(&good_login),
    )
    .await?;
    assert_eq!(login_status, StatusCode::OK);
    let login_auth: AuthResponse = decode(&login_body)?;

    // /auth/me works with access token.
    let (me_status, _, me_body) = send_json::<()>(
        &app,
        Method::GET,
        "/api/v1/auth/me",
        Some(&login_auth.tokens.access_token),
        None,
        None,
    )
    .await?;
    assert_eq!(me_status, StatusCode::OK);
    let profile: UserProfile = decode(&me_body)?;
    assert_eq!(profile.id, auth.user.id);
    Ok(())
}

#[tokio::test]
async fn auth_refresh_rotation_reuse_detection_and_logout() -> Result<(), Box<dyn Error>> {
    let app = test_app()?;
    let auth = bootstrap_owner(&app).await?;

    let first_refresh = auth.tokens.refresh_token.clone();
    let (ref_status, _, ref_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/refresh",
        None,
        None,
        Some(&RefreshRequest {
            refresh_token: first_refresh.clone(),
        }),
    )
    .await?;
    assert_eq!(ref_status, StatusCode::OK);
    let rotated: AuthTokens = decode(&ref_body)?;
    assert_ne!(rotated.refresh_token, first_refresh);

    // Reusing the already-rotated refresh token triggers revocation and returns 401.
    let (reuse_status, _, reuse_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/refresh",
        None,
        None,
        Some(&RefreshRequest {
            refresh_token: first_refresh,
        }),
    )
    .await?;
    assert_eq!(reuse_status, StatusCode::UNAUTHORIZED);
    let reuse_prob: ProblemDetails = decode(&reuse_body)?;
    assert_eq!(reuse_prob.code.as_deref(), Some("token_revoked"));

    // Logout revokes active refresh token cleanly.
    let (logout_status, _, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/logout",
        None,
        None,
        Some(&LogoutRequest {
            refresh_token: rotated.refresh_token,
        }),
    )
    .await?;
    assert_eq!(logout_status, StatusCode::NO_CONTENT);
    Ok(())
}

struct SeededIds {
    task: EntityId,
    note: EntityId,
    tx_income: EntityId,
}

async fn seed_tasks_and_habits(
    app: &Router,
    token: &str,
    today: chrono::NaiveDate,
    soon: chrono::NaiveDate,
) -> Result<EntityId, Box<dyn Error>> {
    let create_task = CreateTaskRequest {
        title: "Elektrik faturasını öde".to_owned(),
        description: Some("Otomatik ödeme talimatını kontrol et".to_owned()),
        status: Some(TaskStatus::Todo),
        priority: Some(TaskPriority::High),
        due_date: Some(soon),
    };
    let (st1, h1, b1) = send_json(
        app,
        Method::POST,
        "/api/v1/tasks",
        Some(token),
        Some("idem-task-001"),
        Some(&create_task),
    )
    .await?;
    assert_eq!(st1, StatusCode::CREATED);
    assert!(h1.get("idempotency-replayed").is_none());
    let task: Task = decode(&b1)?;

    // Idempotency replay returns identical task ID.
    let (st2, h2, b2) = send_json(
        app,
        Method::POST,
        "/api/v1/tasks",
        Some(token),
        Some("idem-task-001"),
        Some(&create_task),
    )
    .await?;
    assert_eq!(st2, StatusCode::CREATED);
    assert_eq!(
        h2.get("idempotency-replayed").and_then(|v| v.to_str().ok()),
        Some("true")
    );
    let replayed_task: Task = decode(&b2)?;
    assert_eq!(task.id, replayed_task.id);

    let (upd_st, _, upd_b) = send_json(
        app,
        Method::PATCH,
        &format!("/api/v1/tasks/{}", task.id),
        Some(token),
        None,
        Some(&UpdateTaskRequest {
            status: Some(TaskStatus::InProgress),
            ..UpdateTaskRequest::default()
        }),
    )
    .await?;
    assert_eq!(upd_st, StatusCode::OK);
    let updated_task: Task = decode(&upd_b)?;
    assert_eq!(updated_task.status, TaskStatus::InProgress);

    let (h_st, _, h_b) = send_json(
        app,
        Method::POST,
        "/api/v1/habits",
        Some(token),
        None,
        Some(&CreateHabitRequest {
            name: "Sabah yürüyüşü".to_owned(),
            target_per_week: 5,
            active: Some(true),
        }),
    )
    .await?;
    assert_eq!(h_st, StatusCode::CREATED);
    let habit: Habit = decode(&h_b)?;

    let (h_upd_st, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/api/v1/habits/{}", habit.id),
        Some(token),
        None,
        Some(&UpdateHabitRequest {
            target_per_week: Some(6),
            ..UpdateHabitRequest::default()
        }),
    )
    .await?;
    assert_eq!(h_upd_st, StatusCode::OK);

    let (log_st, _, log_b) = send_json(
        app,
        Method::POST,
        &format!("/api/v1/habits/{}/logs", habit.id),
        Some(token),
        None,
        Some(&CreateHabitLogRequest { logged_date: today }),
    )
    .await?;
    assert_eq!(log_st, StatusCode::CREATED);
    let log: HabitLog = decode(&log_b)?;
    assert_eq!(log.habit_id, habit.id);

    Ok(task.id)
}

async fn seed_notes_and_documents(
    app: &Router,
    token: &str,
    today: chrono::NaiveDate,
) -> Result<EntityId, Box<dyn Error>> {
    let (n_st, _, n_b) = send_json(
        app,
        Method::POST,
        "/api/v1/notes",
        Some(token),
        None,
        Some(&CreateNoteRequest {
            title: "VPS Kurulum Notları".to_owned(),
            content_markdown: "# Caddy + Postgres\nTLS otomatik.".to_owned(),
            tags: vec!["vps".to_owned(), "linux".to_owned()],
            folder: Some("Altyapı/Sunucu".to_owned()),
            pinned: Some(true),
        }),
    )
    .await?;
    assert_eq!(n_st, StatusCode::CREATED);
    let note: Note = decode(&n_b)?;
    assert_eq!(note.folder.as_deref(), Some("Altyapı/Sunucu"));

    let (n_upd_st, _, n_upd_b) = send_json(
        app,
        Method::PATCH,
        &format!("/api/v1/notes/{}", note.id),
        Some(token),
        None,
        Some(&UpdateNoteRequest {
            title: Some("VPS Kurulum Rehberi".to_owned()),
            ..UpdateNoteRequest::default()
        }),
    )
    .await?;
    assert_eq!(n_upd_st, StatusCode::OK);
    let note: Note = decode(&n_upd_b)?;
    assert_eq!(note.title, "VPS Kurulum Rehberi");
    assert_eq!(note.folder.as_deref(), Some("Altyapı/Sunucu"));

    let (doc_st, _, doc_b) = send_json(
        app,
        Method::POST,
        "/api/v1/documents",
        Some(token),
        None,
        Some(&CreateDocumentRequest {
            title: "Pasaport".to_owned(),
            category: "Kimlik".to_owned(),
            file_name: None,
            mime_type: None,
            expires_on: Some(today + Duration::days(10)),
            notes: Some("Bordo pasaport".to_owned()),
        }),
    )
    .await?;
    assert_eq!(doc_st, StatusCode::CREATED);
    let doc: DocumentRecord = decode(&doc_b)?;

    let (doc_upd_st, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/api/v1/documents/{}", doc.id),
        Some(token),
        None,
        Some(&UpdateDocumentRequest {
            category: Some("Resmi Belge".to_owned()),
            ..UpdateDocumentRequest::default()
        }),
    )
    .await?;
    assert_eq!(doc_upd_st, StatusCode::OK);

    Ok(note.id)
}

async fn seed_finance(
    app: &Router,
    token: &str,
    today: chrono::NaiveDate,
    soon: chrono::NaiveDate,
) -> Result<EntityId, Box<dyn Error>> {
    let (tx_in_st, _, tx_in_b) = send_json(
        app,
        Method::POST,
        "/api/v1/finance/transactions",
        Some(token),
        None,
        Some(&CreateTransactionRequest {
            kind: TransactionKind::Income,
            amount: Money::new(500_000, Currency::TRY),
            category: "Maaş".to_owned(),
            description: "Aylık gelir".to_owned(),
            occurred_on: today,
        }),
    )
    .await?;
    assert_eq!(tx_in_st, StatusCode::CREATED);
    let tx_income: Transaction = decode(&tx_in_b)?;

    let (tx_ex_st, _, tx_ex_b) = send_json(
        app,
        Method::POST,
        "/api/v1/finance/transactions",
        Some(token),
        None,
        Some(&CreateTransactionRequest {
            kind: TransactionKind::Expense,
            amount: Money::new(125_050, Currency::TRY),
            category: "Market".to_owned(),
            description: "Haftalık alışveriş".to_owned(),
            occurred_on: today,
        }),
    )
    .await?;
    assert_eq!(tx_ex_st, StatusCode::CREATED);
    let tx_expense: Transaction = decode(&tx_ex_b)?;

    let (tx_upd_st, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/api/v1/finance/transactions/{}", tx_expense.id),
        Some(token),
        None,
        Some(&UpdateTransactionRequest {
            description: Some("Haftalık market alışverişi".to_owned()),
            ..UpdateTransactionRequest::default()
        }),
    )
    .await?;
    assert_eq!(tx_upd_st, StatusCode::OK);

    let (sub_st, _, sub_b) = send_json(
        app,
        Method::POST,
        "/api/v1/finance/subscriptions",
        Some(token),
        None,
        Some(&CreateSubscriptionRequest {
            name: "Hetzner VPS".to_owned(),
            amount: Money::new(599, Currency::EUR),
            billing_cycle: BillingCycle::Monthly,
            next_renewal_date: soon,
            active: Some(true),
            notes: Some("CX22".to_owned()),
        }),
    )
    .await?;
    assert_eq!(sub_st, StatusCode::CREATED);
    let sub: Subscription = decode(&sub_b)?;

    let (sub_upd_st, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/api/v1/finance/subscriptions/{}", sub.id),
        Some(token),
        None,
        Some(&UpdateSubscriptionRequest {
            notes: Some("CX22 Nuremberg".to_owned()),
            ..UpdateSubscriptionRequest::default()
        }),
    )
    .await?;
    assert_eq!(sub_upd_st, StatusCode::OK);

    Ok(tx_income.id)
}

async fn verify_dashboard_and_incremental_sync(
    app: &Router,
    token: &str,
    seeded: &SeededIds,
) -> Result<(), Box<dyn Error>> {
    let (dash_st, _, dash_b) = send_json::<()>(
        app,
        Method::GET,
        "/api/v1/dashboard/summary",
        Some(token),
        None,
        None,
    )
    .await?;
    assert_eq!(dash_st, StatusCode::OK);
    let summary: DashboardSummary = decode(&dash_b)?;
    assert_eq!(summary.open_tasks_count, 1);
    assert_eq!(summary.active_habits_count, 1);
    assert_eq!(summary.habit_logs_this_week, 1);
    assert_eq!(summary.pinned_notes_count, 1);
    assert_eq!(summary.active_subscriptions_count, 1);
    assert_eq!(summary.total_documents_count, 1);
    assert_eq!(summary.expiring_documents_count, 1);
    assert_eq!(summary.upcoming_reminders.len(), 3);
    let try_totals = summary
        .monthly_finance
        .iter()
        .find(|t| t.currency == Currency::TRY)
        .ok_or("TRY totals missing")?;
    assert_eq!(try_totals.income_minor_units, 500_000);
    assert_eq!(try_totals.expense_minor_units, 125_050);
    assert_eq!(try_totals.net_minor_units, 374_950);

    let (sync1_st, _, sync1_b) =
        send_json::<()>(app, Method::GET, "/api/v1/sync", Some(token), None, None).await?;
    assert_eq!(sync1_st, StatusCode::OK);
    let delta1: SyncDeltaResponse = decode(&sync1_b)?;
    assert_eq!(delta1.tasks.changed.len(), 1);
    assert_eq!(delta1.habits.changed.len(), 1);
    assert_eq!(delta1.habit_logs.changed.len(), 1);
    assert_eq!(delta1.notes.changed.len(), 1);
    assert_eq!(delta1.transactions.changed.len(), 2);
    assert_eq!(delta1.subscriptions.changed.len(), 1);
    assert_eq!(delta1.documents.changed.len(), 1);

    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let encoded_cursor = delta1.server_cursor.to_rfc3339().replace('+', "%2B");

    for path in [
        format!("/api/v1/tasks/{}", seeded.task),
        format!("/api/v1/notes/{}", seeded.note),
        format!("/api/v1/finance/transactions/{}", seeded.tx_income),
    ] {
        let (del_st, _, _) =
            send_json::<()>(app, Method::DELETE, &path, Some(token), None, None).await?;
        assert_eq!(del_st, StatusCode::NO_CONTENT);
    }

    let (sync2_st, _, sync2_b) = send_json::<()>(
        app,
        Method::GET,
        &format!("/api/v1/sync?since={encoded_cursor}"),
        Some(token),
        None,
        None,
    )
    .await?;
    assert_eq!(sync2_st, StatusCode::OK);
    let delta2: SyncDeltaResponse = decode(&sync2_b)?;
    assert_eq!(delta2.tasks.changed, Vec::new());
    assert_eq!(delta2.tasks.deleted, vec![seeded.task]);
    assert_eq!(delta2.notes.deleted, vec![seeded.note]);
    assert_eq!(delta2.transactions.deleted, vec![seeded.tx_income]);
    assert_eq!(delta2.habits.changed, Vec::new());

    let (gone_st, _, _) = send_json::<()>(
        app,
        Method::GET,
        &format!("/api/v1/tasks/{}", seeded.task),
        Some(token),
        None,
        None,
    )
    .await?;
    assert_eq!(gone_st, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn full_crud_soft_delete_idempotency_sync_and_dashboard() -> Result<(), Box<dyn Error>> {
    let app = test_app()?;
    let auth = bootstrap_owner(&app).await?;
    let token = auth.tokens.access_token.as_str();
    let today = Utc::now().date_naive();
    let soon = today + Duration::days(5);

    let task = seed_tasks_and_habits(&app, token, today, soon).await?;
    let note = seed_notes_and_documents(&app, token, today).await?;
    let tx_income = seed_finance(&app, token, today, soon).await?;
    let seeded = SeededIds {
        task,
        note,
        tx_income,
    };
    verify_dashboard_and_incremental_sync(&app, token, &seeded).await
}

#[tokio::test]
async fn document_file_upload_download_and_path_traversal_protection() -> Result<(), Box<dyn Error>>
{
    let app = test_app()?;
    let auth = bootstrap_owner(&app).await?;
    let token = auth.tokens.access_token.as_str();

    let (doc_st, _, doc_b) = send_json(
        &app,
        Method::POST,
        "/api/v1/documents",
        Some(token),
        None,
        Some(&CreateDocumentRequest {
            title: "Kira Sözleşmesi".to_owned(),
            category: "Sözleşme".to_owned(),
            file_name: None,
            mime_type: None,
            expires_on: None,
            notes: None,
        }),
    )
    .await?;
    assert_eq!(doc_st, StatusCode::CREATED);
    let doc: DocumentRecord = decode(&doc_b)?;

    // Attempt path traversal filename -> rejected with 400 Bad Request.
    let bad_multipart = build_multipart_body("../../etc/passwd", "text/plain", b"evil");
    let bad_req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/api/v1/documents/{}/file", doc.id))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=MYLAND_BOUNDARY",
        )
        .body(Body::from(bad_multipart))?;
    let bad_resp = app.clone().oneshot(bad_req).await?;
    assert_eq!(bad_resp.status(), StatusCode::BAD_REQUEST);

    // Valid upload succeeds and computes SHA-256 + size_bytes.
    let payload = b"%PDF-1.7\nMyLand synthetic contract document payload\n";
    let good_multipart = build_multipart_body("kira-sozlesmesi.pdf", "application/pdf", payload);
    let good_req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/api/v1/documents/{}/file", doc.id))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=MYLAND_BOUNDARY",
        )
        .body(Body::from(good_multipart))?;
    let good_resp = app.clone().oneshot(good_req).await?;
    assert_eq!(good_resp.status(), StatusCode::OK);
    let updated_raw = to_bytes(good_resp.into_body(), 1024 * 1024).await?;
    let updated: DocumentRecord = decode(&updated_raw)?;
    assert_eq!(updated.file_name, "kira-sozlesmesi.pdf");
    assert_eq!(updated.mime_type, "application/pdf");
    assert_eq!(updated.size_bytes, i64::try_from(payload.len())?);
    assert_eq!(updated.sha256.len(), 64);

    // Download returns exact binary bytes and safe Content-Disposition.
    let (dl_st, dl_headers, dl_bytes) = send_json::<()>(
        &app,
        Method::GET,
        &format!("/api/v1/documents/{}/file", doc.id),
        Some(token),
        None,
        None,
    )
    .await?;
    assert_eq!(dl_st, StatusCode::OK);
    assert_eq!(
        dl_headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(dl_bytes.as_slice(), payload);

    // Also test LocalBlobStore directly on disk for path traversal and roundtrip.
    let tmp = tempfile::tempdir()?;
    let store = LocalBlobStore::new(tmp.path())?;
    assert!(store.resolve_safe_child("../escape.txt").is_err());
    assert!(store.resolve_safe_child("sub/file.txt").is_err());
    assert!(store.resolve_safe_child(".hidden").is_err());

    let doc_id = EntityId::new();
    let uploaded = store.put(doc_id, payload).await?;
    assert_eq!(uploaded.size_bytes, i64::try_from(payload.len())?);
    assert_eq!(store.get(doc_id).await?, payload);
    store.delete(doc_id).await?;
    assert!(store.get(doc_id).await.is_err());
    Ok(())
}

#[tokio::test]
async fn note_folders_crud_validation_and_sync() -> Result<(), Box<dyn Error>> {
    let app = test_app()?;
    let auth = bootstrap_owner(&app).await?;
    let token = auth.tokens.access_token.as_str();

    // Reject path traversal folder on create (422).
    let (bad_st, _, bad_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/notes",
        Some(token),
        None,
        Some(&CreateNoteRequest {
            title: "Hatalı Klasör".to_owned(),
            content_markdown: String::new(),
            tags: Vec::new(),
            folder: Some("../etc".to_owned()),
            pinned: None,
        }),
    )
    .await?;
    assert_eq!(bad_st, StatusCode::UNPROCESSABLE_ENTITY);
    let problem: ProblemDetails = decode(&bad_body)?;
    assert_eq!(problem.status, 422);

    // Create note with padded nested folder -> trimmed & stored.
    let (c_st, _, c_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/notes",
        Some(token),
        None,
        Some(&CreateNoteRequest {
            title: "Yedekleme Planı".to_owned(),
            content_markdown: "# Restic\nGünlük yedek.".to_owned(),
            tags: vec!["yedek".to_owned()],
            folder: Some("  Altyapı/Sunucu  ".to_owned()),
            pinned: Some(false),
        }),
    )
    .await?;
    assert_eq!(c_st, StatusCode::CREATED);
    let created: Note = decode(&c_body)?;
    assert_eq!(created.folder.as_deref(), Some("Altyapı/Sunucu"));

    // Move to a different nested folder and verify /api/v1/sync returns it.
    let (u_st, _, u_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/notes/{}", created.id),
        Some(token),
        None,
        Some(&UpdateNoteRequest {
            folder: Some("Projeler/MyLand".to_owned()),
            ..UpdateNoteRequest::default()
        }),
    )
    .await?;
    assert_eq!(u_st, StatusCode::OK);
    let moved: Note = decode(&u_body)?;
    assert_eq!(moved.folder.as_deref(), Some("Projeler/MyLand"));

    let (sync1_st, _, sync1_body) =
        send_json::<()>(&app, Method::GET, "/api/v1/sync", Some(token), None, None).await?;
    assert_eq!(sync1_st, StatusCode::OK);
    let delta1: SyncDeltaResponse = decode(&sync1_body)?;
    assert_eq!(delta1.notes.changed.len(), 1);
    assert_eq!(
        delta1.notes.changed[0].folder.as_deref(),
        Some("Projeler/MyLand")
    );

    // Clear folder back to vault root via empty string, then verify incremental sync.
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let cursor = delta1.server_cursor.to_rfc3339().replace('+', "%2B");
    let (clr_st, _, clr_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/notes/{}", created.id),
        Some(token),
        None,
        Some(&UpdateNoteRequest {
            folder: Some(String::new()),
            ..UpdateNoteRequest::default()
        }),
    )
    .await?;
    assert_eq!(clr_st, StatusCode::OK);
    let cleared: Note = decode(&clr_body)?;
    assert_eq!(cleared.folder, None);

    let (sync2_st, _, sync2_body) = send_json::<()>(
        &app,
        Method::GET,
        &format!("/api/v1/sync?since={cursor}"),
        Some(token),
        None,
        None,
    )
    .await?;
    assert_eq!(sync2_st, StatusCode::OK);
    let delta2: SyncDeltaResponse = decode(&sync2_body)?;
    assert_eq!(delta2.notes.changed.len(), 1);
    assert_eq!(delta2.notes.changed[0].folder, None);

    // Verify OpenAPI schema exposes Note.folder.
    let (spec_st, _, spec_body) =
        send_json::<()>(&app, Method::GET, "/api/v1/openapi.json", None, None, None).await?;
    assert_eq!(spec_st, StatusCode::OK);
    let spec: serde_json::Value = decode(&spec_body)?;
    assert!(spec["components"]["schemas"]["Note"]["properties"]["folder"].is_object());
    Ok(())
}

fn build_multipart_body(file_name: &str, content_type: &str, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(b"--MYLAND_BOUNDARY\r\n");
    body.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(data);
    body.extend_from_slice(b"\r\n--MYLAND_BOUNDARY--\r\n");
    body
}
