use axum::{
    Router,
    routing::{get, post},
    extract::State,
    Json,
};
use std::sync::Arc;
use std::time::Instant;

use crate::proxy::TokenManager;
use crate::proxy::handlers::qwen::{ChatCompletionRequest, ChatCompletionResponse, ModelList, QwenClient};
use crate::db::logs;
use crate::error::AppError;

#[derive(Clone)]
pub struct ProxyState {
    pub token_manager: Arc<TokenManager>,
}

pub fn router(state: ProxyState) -> Router {
    Router::new()
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/models", get(list_models))
        .with_state(state)
}

pub async fn chat_completions(
    State(state): State<ProxyState>,
    Json(req): Json<ChatCompletionRequest>,
) -> Result<Json<ChatCompletionResponse>, AppError> {
    let start = Instant::now();
    let account_id: Option<String>;
    let model = req.model.clone();
    
    // 获取活跃账号
    let account = match state.token_manager.get_active_account().await {
        Ok(Some(acc)) => {
            account_id = Some(acc.id.clone());
            acc
        }
        _ => {
            account_id = None;
            return Err(AppError::Auth("No active Qwen account".to_string()));
        }
    };

    // 获取有效的 token
    let token = match state.token_manager.get_valid_token(&account.id).await {
        Ok(t) => t,
        Err(e) => {
            let latency = start.elapsed().as_millis() as i64;
            let _ = logs::record_request(
                "qwen",
                account_id.as_deref(),
                Some(&model),
                Some(401),
                Some(latency),
                None,
                Some(&e.to_string()),
            );
            return Err(e);
        }
    };

    // 调用 Qwen API
    let client = QwenClient::new();
    let response = match client.chat_completions(&token, &req).await {
        Ok(resp) => {
            let latency = start.elapsed().as_millis() as i64;
            let _ = logs::record_request(
                "qwen",
                account_id.as_deref(),
                Some(&model),
                Some(200),
                Some(latency),
                None,
                None,
            );
            resp
        }
        Err(e) => {
            let latency = start.elapsed().as_millis() as i64;
            let _ = logs::record_request(
                "qwen",
                account_id.as_deref(),
                Some(&model),
                Some(500),
                Some(latency),
                None,
                Some(&e.to_string()),
            );
            return Err(e);
        }
    };

    Ok(Json(response))
}

pub async fn list_models(
    State(state): State<ProxyState>,
) -> Result<Json<ModelList>, AppError> {
    let start = Instant::now();
    
    // 获取活跃账号
    let account = state.token_manager.get_active_account().await?
        .ok_or_else(|| AppError::Auth("No active Qwen account".to_string()))?;

    // 获取有效的 token
    let token = state.token_manager.get_valid_token(&account.id).await?;

    // 调用 Qwen API
    let client = QwenClient::new();
    let models = client.list_models(&token).await?;
    
    let latency = start.elapsed().as_millis() as i64;
    let _ = logs::record_request(
        "qwen",
        Some(&account.id),
        None,
        Some(200),
        Some(latency),
        None,
        None,
    );

    Ok(Json(models))
}
