use crate::interfaces::http::auth::AuthenticatedUser;
use crate::interfaces::http::error::ApiError;
use crate::interfaces::http::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use myland_core::{
    CreateSubscriptionRequest, CreateTransactionRequest, EntityId, ProblemDetails, Subscription,
    Transaction, UpdateSubscriptionRequest, UpdateTransactionRequest,
};

/// List all active financial transactions.
#[utoipa::path(
    get,
    path = "/api/v1/finance/transactions",
    tag = "finance",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of transactions", body = [Transaction])
    )
)]
pub async fn list_transactions(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Transaction>>, ApiError> {
    Ok(Json(state.finance.list_transactions().await?))
}

/// Get a single transaction.
#[utoipa::path(
    get,
    path = "/api/v1/finance/transactions/{id}",
    tag = "finance",
    params(("id" = EntityId, Path, description = "Transaction ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Transaction found", body = Transaction),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn get_transaction(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<Transaction>, ApiError> {
    Ok(Json(state.finance.get_transaction(id).await?))
}

/// Record a new financial transaction.
#[utoipa::path(
    post,
    path = "/api/v1/finance/transactions",
    tag = "finance",
    request_body = CreateTransactionRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Transaction created", body = Transaction)
    )
)]
pub async fn create_transaction(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateTransactionRequest>,
) -> Result<(StatusCode, Json<Transaction>), ApiError> {
    let tx = state.finance.create_transaction(req).await?;
    Ok((StatusCode::CREATED, Json(tx)))
}

/// Update an existing transaction.
#[utoipa::path(
    patch,
    path = "/api/v1/finance/transactions/{id}",
    tag = "finance",
    params(("id" = EntityId, Path, description = "Transaction ID")),
    request_body = UpdateTransactionRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Transaction updated", body = Transaction)
    )
)]
pub async fn update_transaction(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<UpdateTransactionRequest>,
) -> Result<Json<Transaction>, ApiError> {
    Ok(Json(state.finance.update_transaction(id, req).await?))
}

/// Soft-delete a transaction.
#[utoipa::path(
    delete,
    path = "/api/v1/finance/transactions/{id}",
    tag = "finance",
    params(("id" = EntityId, Path, description = "Transaction ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Transaction deleted")
    )
)]
pub async fn delete_transaction(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<StatusCode, ApiError> {
    state.finance.delete_transaction(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List all active subscriptions.
#[utoipa::path(
    get,
    path = "/api/v1/finance/subscriptions",
    tag = "finance",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of subscriptions", body = [Subscription])
    )
)]
pub async fn list_subscriptions(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Subscription>>, ApiError> {
    Ok(Json(state.finance.list_subscriptions().await?))
}

/// Get a single subscription.
#[utoipa::path(
    get,
    path = "/api/v1/finance/subscriptions/{id}",
    tag = "finance",
    params(("id" = EntityId, Path, description = "Subscription ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Subscription found", body = Subscription),
        (status = 404, description = "Not found", body = ProblemDetails)
    )
)]
pub async fn get_subscription(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<Json<Subscription>, ApiError> {
    Ok(Json(state.finance.get_subscription(id).await?))
}

/// Create a new recurring subscription.
#[utoipa::path(
    post,
    path = "/api/v1/finance/subscriptions",
    tag = "finance",
    request_body = CreateSubscriptionRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Subscription created", body = Subscription)
    )
)]
pub async fn create_subscription(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateSubscriptionRequest>,
) -> Result<(StatusCode, Json<Subscription>), ApiError> {
    let sub = state.finance.create_subscription(req).await?;
    Ok((StatusCode::CREATED, Json(sub)))
}

/// Update an existing recurring subscription.
#[utoipa::path(
    patch,
    path = "/api/v1/finance/subscriptions/{id}",
    tag = "finance",
    params(("id" = EntityId, Path, description = "Subscription ID")),
    request_body = UpdateSubscriptionRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Subscription updated", body = Subscription)
    )
)]
pub async fn update_subscription(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
    Json(req): Json<UpdateSubscriptionRequest>,
) -> Result<Json<Subscription>, ApiError> {
    Ok(Json(state.finance.update_subscription(id, req).await?))
}

/// Soft-delete a recurring subscription.
#[utoipa::path(
    delete,
    path = "/api/v1/finance/subscriptions/{id}",
    tag = "finance",
    params(("id" = EntityId, Path, description = "Subscription ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Subscription deleted")
    )
)]
pub async fn delete_subscription(
    _user: AuthenticatedUser,
    State(state): State<AppState>,
    Path(id): Path<EntityId>,
) -> Result<StatusCode, ApiError> {
    state.finance.delete_subscription(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
