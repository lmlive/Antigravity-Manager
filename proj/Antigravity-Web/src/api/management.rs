use axum::{
    Router,
    routing::{get, post, delete},
    extract::State,
    Json,
};
use serde::Serialize;

use crate::db::{accounts, logs, quota};
use crate::error::AppError;

#[derive(Clone)]
pub struct AppState {}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/accounts", get(list_accounts))
        .route("/api/accounts", post(create_account))
        .route("/api/accounts/:id", delete(delete_account))
        .route("/api/accounts/:id/quota", get(get_quota))
        .route("/api/accounts/:id/set-active", post(set_active))
        .route("/api/logs", get(get_logs))
        .route("/api/logs/summary", get(get_logs_summary))
        .with_state(state)
}

// Account endpoints

#[derive(Serialize)]
pub struct AccountListResponse {
    pub accounts: Vec<accounts::AccountResponse>,
}

pub async fn list_accounts(
) -> Result<Json<AccountListResponse>, AppError> {
    let accounts_list = accounts::list_accounts(None)?;
    Ok(Json(AccountListResponse { accounts: accounts_list }))
}

#[derive(serde::Deserialize)]
pub struct CreateAccountRequest {
    pub provider: String,
    pub email: String,
    pub name: String,
    pub refresh_token: String,
    pub access_token: String,
    pub token_expiry: i64,
}

pub async fn create_account(
    Json(req): Json<CreateAccountRequest>,
) -> Result<Json<accounts::AccountResponse>, AppError> {
    let now = chrono::Utc::now().timestamp();
    
    let account = accounts::Account {
        id: uuid::Uuid::new_v4().to_string(),
        provider: req.provider,
        email: Some(req.email),
        name: Some(req.name),
        refresh_token: req.refresh_token,
        access_token: Some(req.access_token),
        token_type: Some("Bearer".to_string()),
        token_expiry: Some(req.token_expiry),
        disabled: false,
        proxy_disabled: false,
        created_at: now,
        updated_at: now,
        last_used: None,
    };
    
    accounts::create_account(&account)?;
    
    Ok(Json(accounts::AccountResponse {
        id: account.id,
        provider: account.provider,
        email: account.email,
        name: account.name,
        disabled: account.disabled,
        proxy_disabled: account.proxy_disabled,
        is_active: !account.disabled && !account.proxy_disabled,
    }))
}

pub async fn delete_account(
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    accounts::delete_account(&id)?;
    Ok(Json(serde_json::json!({ "success": true })))
}

pub async fn get_quota(
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<quota::Quota>, AppError> {
    let q = quota::get_quota(&id)?
        .ok_or_else(|| AppError::NotFound("Quota not found".to_string()))?;
    Ok(Json(q))
}

pub async fn set_active(
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    // 对于简单实现，直接返回成功
    // 实际实现需要修改数据库中的 active 字段
    Ok(Json(serde_json::json!({ "success": true, "account_id": id })))
}

// Log endpoints

#[derive(Serialize)]
pub struct LogListResponse {
    pub logs: Vec<logs::ProxyLog>,
    pub summary: logs::LogSummary,
}

pub async fn get_logs(
    axum::extract::Query(query): axum::extract::Query<LogsQuery>,
) -> Result<Json<LogListResponse>, AppError> {
    let provider = if query.provider.is_empty() { None } else { Some(query.provider.as_str()) };
    let logs_list = logs::get_logs(provider, query.limit, query.offset)?;
    let summary = logs::get_log_summary(provider)?;
    
    Ok(Json(LogListResponse {
        logs: logs_list,
        summary,
    }))
}

#[derive(serde::Deserialize)]
pub struct LogsQuery {
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    offset: usize,
    #[serde(default)]
    provider: String,
}

fn default_limit() -> usize {
    50
}

pub async fn get_logs_summary(
    axum::extract::Query(query): axum::extract::Query<SummaryQuery>,
) -> Result<Json<logs::LogSummary>, AppError> {
    let provider = if query.provider.is_empty() { None } else { Some(query.provider.as_str()) };
    let summary = logs::get_log_summary(provider)?;
    Ok(Json(summary))
}

#[derive(serde::Deserialize)]
pub struct SummaryQuery {
    #[serde(default)]
    provider: String,
}
