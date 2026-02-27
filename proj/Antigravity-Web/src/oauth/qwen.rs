use reqwest::Client;
use tracing::{info, warn, debug};

use crate::error::AppResult;
use crate::oauth::types::*;

#[derive(Clone)]
pub struct QwenOAuthClient {
    client: Client,
    client_id: String,
}

impl QwenOAuthClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            client_id: QWEN_OAUTH_CLIENT_ID.to_string(),
        }
    }

    pub async fn request_device_code(&self, code_challenge: &str) -> AppResult<DeviceAuthorizationResponse> {
        let params = [
            ("client_id", self.client_id.as_str()),
            ("scope", QWEN_OAUTH_SCOPE),
            ("code_challenge", code_challenge),
            ("code_challenge_method", "S256"),
        ];

        let response = self.client
            .post(format!("{}/api/v1/oauth2/device/code", QWEN_OAUTH_BASE_URL))
            .form(&params)
            .send()
            .await?;

        let data: DeviceAuthorizationResponse = response.json().await?;
        Ok(data)
    }

    pub async fn poll_token(&self, device_code: &str, code_verifier: &str) -> AppResult<TokenResponse> {
        let params = [
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", self.client_id.as_str()),
            ("device_code", device_code),
            ("code_verifier", code_verifier),
        ];
        
        let response = self.client
            .post(format!("{}/api/v1/oauth2/token", QWEN_OAUTH_BASE_URL))
            .form(&params)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;
        
        // 检查是否是 pending 状态
        if text.contains("\"status\":\"pending\"") || text.contains("\"status\": \"pending\"") {
            warn!("Authorization still pending");
            return Err(crate::error::AppError::OAuth("Authorization pending".to_string()));
        }
        
        // 检查是否是成功响应 (包含 access_token)
        if text.contains("\"access_token\"") {
            let token: TokenResponse = serde_json::from_str(&text).map_err(|e| 
                crate::error::AppError::Internal(format!("Failed to parse token: {}", e))
            )?;
            return Ok(token);
        }
        
        if !status.is_success() {
            return Err(crate::error::AppError::Internal(format!("OAuth error: {} - {}", status, text)));
        }

        // 尝试解析为 TokenResponse
        let token: TokenResponse = serde_json::from_str(&text).map_err(|e| 
            crate::error::AppError::Internal(format!("Failed to parse token: {}", e))
        )?;
        Ok(token)
    }

    pub async fn refresh_token(&self, refresh_token: &str) -> AppResult<TokenResponse> {
        let params = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", self.client_id.as_str()),
        ];

        let response = self.client
            .post(format!("{}/api/v1/oauth2/token", QWEN_OAUTH_BASE_URL))
            .form(&params)
            .send()
            .await?;

        let token: TokenResponse = response.json().await?;
        Ok(token)
    }

    pub async fn get_user_info(&self, access_token: &str) -> AppResult<UserInfo> {
        let response = self.client
            .get(format!("{}/api/v1/oauth2/userinfo", QWEN_OAUTH_BASE_URL))
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await?;

        let user_info: UserInfo = response.json().await?;
        Ok(user_info)
    }
}

impl Default for QwenOAuthClient {
    fn default() -> Self {
        Self::new()
    }
}
