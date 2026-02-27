use serde::{Deserialize, Serialize};

pub const QWEN_OAUTH_CLIENT_ID: &str = "f0304373b74a44d2b584a3fb70ca9e56";
pub const QWEN_OAUTH_BASE_URL: &str = "https://chat.qwen.ai";
pub const QWEN_OAUTH_SCOPE: &str = "openid profile email model.completion";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceAuthorizationResponse {
    #[serde(rename = "device_code")]
    pub device_code: String,
    #[serde(rename = "user_code")]
    pub user_code: String,
    #[serde(rename = "verification_uri")]
    pub verification_uri: String,
    #[serde(rename = "verification_uri_complete")]
    pub verification_uri_complete: Option<String>,
    #[serde(rename = "expires_in")]
    pub expires_in: u64,
    #[serde(rename = "interval")]
    pub interval: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResponse {
    #[serde(rename = "access_token")]
    pub access_token: String,
    #[serde(rename = "token_type")]
    pub token_type: String,
    #[serde(rename = "expires_in")]
    pub expires_in: u64,
    #[serde(rename = "refresh_token")]
    pub refresh_token: String,
    #[serde(rename = "resource_url")]
    pub resource_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPendingResponse {
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "slow_down")]
    pub slow_down: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    #[serde(rename = "sub")]
    pub sub: String,
    #[serde(rename = "name")]
    pub name: Option<String>,
    #[serde(rename = "email")]
    pub email: Option<String>,
    #[serde(rename = "picture")]
    pub picture: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QwenAccount {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expiry_date: i64,
    pub resource_url: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl QwenAccount {
    pub fn is_token_expired(&self) -> bool {
        let now = chrono::Utc::now().timestamp_millis();
        now > (self.expiry_date - 5 * 60 * 1000)
    }
}
