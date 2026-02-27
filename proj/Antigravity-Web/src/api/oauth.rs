use axum::{
    Router,
    routing::{get, post},
    extract::State,
    Json,
};
use std::sync::Arc;

use crate::oauth::{OAuthState, qwen::QwenOAuthClient, types::QwenAccount};
use crate::db::accounts;
use crate::error::AppError;

#[derive(Clone)]
pub struct ApiState {
    pub oauth: Arc<OAuthState>,
    pub qwen_client: Arc<QwenOAuthClient>,
}

pub fn router(state: ApiState) -> Router {
    Router::new()
        .route("/oauth/qwen/start", post(start_qwen_oauth))
        .route("/oauth/qwen/poll", get(poll_qwen_oauth))
        .route("/oauth/qwen/status", get(get_qwen_oauth_status))
        .route("/oauth/qwen/refresh", post(refresh_qwen_token))
        .with_state(state)
}

#[derive(serde::Serialize)]
pub struct StartOAuthResponse {
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: Option<String>,
    pub expires_in: u64,
    pub message: String,
}

pub async fn start_qwen_oauth(
    State(state): State<ApiState>,
) -> Result<Json<StartOAuthResponse>, AppError> {
    let response = state.oauth.start_device_auth().await?;
    
    Ok(Json(StartOAuthResponse {
        user_code: response.user_code,
        verification_uri: response.verification_uri,
        verification_uri_complete: response.verification_uri_complete,
        expires_in: response.expires_in,
        message: response.message,
    }))
}

pub async fn poll_qwen_oauth(
    State(state): State<ApiState>,
) -> Result<Json<QwenAccount>, AppError> {
    let token = match state.oauth.poll_token().await? {
        Some(t) => t,
        None => {
            return Err(AppError::OAuth(
                "Authorization not completed yet. Please continue on the verification page.".to_string()
            ));
        }
    };

    let user_info = state.oauth.get_user_info(&token.access_token).await?;

    let now = chrono::Utc::now().timestamp_millis();
    let expiry_date = now + (token.expires_in as i64 * 1000);
    
    let account_id = uuid::Uuid::new_v4().to_string();
    let account_name = user_info.name.clone().unwrap_or_else(|| user_info.email.clone().unwrap_or_default());
    
    let db_account = accounts::Account {
        id: account_id.clone(),
        provider: "qwen".to_string(),
        email: user_info.email.clone(),
        name: Some(account_name.clone()),
        refresh_token: token.refresh_token.clone(),
        access_token: Some(token.access_token.clone()),
        token_type: Some(token.token_type.clone()),
        token_expiry: Some(expiry_date),
        disabled: false,
        proxy_disabled: false,
        created_at: now,
        updated_at: now,
        last_used: None,
    };
    
    accounts::create_account(&db_account)?;

    Ok(Json(QwenAccount {
        id: account_id,
        name: account_name,
        email: user_info.email,
        access_token: token.access_token,
        refresh_token: token.refresh_token,
        token_type: token.token_type,
        expiry_date,
        resource_url: token.resource_url,
        created_at: now,
        updated_at: now,
    }))
}

#[derive(serde::Serialize)]
pub struct OAuthStatusResponse {
    pub user_code: Option<String>,
    pub verification_uri: Option<String>,
    pub expires_at: Option<i64>,
    pub status: String,
}

pub async fn get_qwen_oauth_status(
    State(state): State<ApiState>,
) -> Result<Json<OAuthStatusResponse>, AppError> {
    let status = state.oauth.get_status().await;
    
    let status_str = if status.has_token {
        "completed"
    } else if status.user_code.is_some() {
        "pending"
    } else {
        "not_started"
    };

    Ok(Json(OAuthStatusResponse {
        user_code: status.user_code,
        verification_uri: status.verification_uri,
        expires_at: status.expires_at,
        status: status_str.to_string(),
    }))
}

#[derive(serde::Deserialize)]
pub struct RefreshTokenRequest {
    pub account_id: String,
}

pub async fn refresh_qwen_token(
    State(state): State<ApiState>,
    Json(req): Json<RefreshTokenRequest>,
) -> Result<Json<QwenAccount>, AppError> {
    let mut account = accounts::get_account(&req.account_id)?
        .ok_or_else(|| AppError::NotFound("Account not found".to_string()))?;

    let token = state.oauth.refresh_token(&account.refresh_token).await?;

    let now = chrono::Utc::now().timestamp_millis();
    let expiry_date = now + (token.expires_in as i64 * 1000);
    
    let new_refresh_token = token.refresh_token.clone();
    let new_access_token = token.access_token.clone();
    
    account.access_token = Some(new_access_token.clone());
    account.refresh_token = new_refresh_token.clone();
    account.token_expiry = Some(expiry_date);
    account.updated_at = now;

    accounts::update_account(&account)?;

    Ok(Json(QwenAccount {
        id: account.id,
        name: account.name.unwrap_or_default(),
        email: account.email,
        access_token: new_access_token,
        refresh_token: new_refresh_token,
        token_type: account.token_type.unwrap_or_default(),
        expiry_date,
        resource_url: token.resource_url,
        created_at: account.created_at,
        updated_at: account.updated_at,
    }))
}
