use std::sync::Arc;
use crate::db::accounts;
use crate::oauth::qwen::QwenOAuthClient;
use crate::proxy::handlers::qwen::QwenClient;
use crate::error::AppResult;

#[derive(Clone)]
pub struct TokenManager {
    qwen_client: Arc<QwenOAuthClient>,
    qwen_api_client: Arc<QwenClient>,
}

impl TokenManager {
    pub fn new() -> Self {
        Self {
            qwen_client: Arc::new(QwenOAuthClient::new()),
            qwen_api_client: Arc::new(QwenClient::new()),
        }
    }

    pub async fn get_valid_token(&self, account_id: &str) -> AppResult<String> {
        let account = accounts::get_account(account_id)?
            .ok_or_else(|| crate::error::AppError::NotFound("Account not found".to_string()))?;

        // 检查 token 是否过期
        if let Some(expiry) = account.token_expiry {
            let now = chrono::Utc::now().timestamp_millis();
            // 提前 5 分钟刷新
            if now > (expiry - 5 * 60 * 1000) {
                // 刷新 token
                let new_token = self.qwen_client.refresh_token(&account.refresh_token).await?;
                
                let now_ts = chrono::Utc::now().timestamp_millis();
                let new_expiry = now_ts + (new_token.expires_in as i64 * 1000);
                
                let mut updated_account = account;
                updated_account.access_token = Some(new_token.access_token.clone());
                updated_account.refresh_token = new_token.refresh_token;
                updated_account.token_expiry = Some(new_expiry);
                updated_account.updated_at = now_ts;
                
                accounts::update_account(&updated_account)?;
                
                return Ok(new_token.access_token);
            }
        }

        // 返回现有 token
        account.access_token.ok_or_else(|| 
            crate::error::AppError::Auth("No access token available".to_string())
        )
    }

    pub async fn get_active_account(&self) -> AppResult<Option<accounts::Account>> {
        accounts::get_account_by_provider("qwen")
    }
}

impl Default for TokenManager {
    fn default() -> Self {
        Self::new()
    }
}
