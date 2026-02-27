pub mod qwen;
pub mod types;

use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Sha256, Digest};
use getrandom::getrandom;
use tracing::{info, warn, error};

use crate::error::AppError;
use crate::oauth::qwen::QwenOAuthClient;
use crate::oauth::types::*;

#[derive(Clone)]
pub struct OAuthState {
    client: QwenOAuthClient,
    device_code: Arc<RwLock<Option<String>>>,
    code_verifier: Arc<RwLock<Option<String>>>,
    user_code: Arc<RwLock<Option<String>>>,
    verification_uri: Arc<RwLock<Option<String>>>,
    expires_at: Arc<RwLock<Option<i64>>>,
}

impl OAuthState {
    pub fn new() -> Self {
        Self {
            client: QwenOAuthClient::new(),
            device_code: Arc::new(RwLock::new(None)),
            code_verifier: Arc::new(RwLock::new(None)),
            user_code: Arc::new(RwLock::new(None)),
            verification_uri: Arc::new(RwLock::new(None)),
            expires_at: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn start_device_auth(&self) -> Result<DeviceAuthResponse, AppError> {
        let code_verifier = generate_code_verifier();
        let code_challenge = generate_code_challenge(&code_verifier);

        let device_auth = self.client.request_device_code(&code_challenge).await?;

        *self.device_code.write().await = Some(device_auth.device_code.clone());
        *self.code_verifier.write().await = Some(code_verifier);
        *self.user_code.write().await = Some(device_auth.user_code.clone());
        *self.verification_uri.write().await = Some(device_auth.verification_uri.clone());
        
        let expires_at = chrono::Utc::now().timestamp_millis() + (device_auth.expires_in as i64 * 1000);
        *self.expires_at.write().await = Some(expires_at);

        Ok(DeviceAuthResponse {
            user_code: device_auth.user_code,
            verification_uri: device_auth.verification_uri,
            verification_uri_complete: device_auth.verification_uri_complete,
            expires_in: device_auth.expires_in,
            message: "Please visit the verification URI and enter the user code".to_string(),
        })
    }

    pub async fn poll_token(&self) -> Result<Option<TokenResponse>, AppError> {
        let device_code = self.device_code.read().await.clone();
        let code_verifier = self.code_verifier.read().await.clone();
        
        let device_code = match device_code {
            Some(d) => d,
            None => return Err(AppError::OAuth("No device code available".to_string())),
        };
        
        let code_verifier = match code_verifier {
            Some(c) => c,
            None => return Err(AppError::OAuth("No code verifier available".to_string())),
        };

        match self.client.poll_token(&device_code, &code_verifier).await {
            Ok(token) => {
                self.clear().await;
                Ok(Some(token))
            }
            Err(e) => {
                warn!("Token poll failed: {:?}", e);
                Ok(None)
            }
        }
    }

    pub async fn refresh_token(&self, refresh_token: &str) -> Result<TokenResponse, AppError> {
        self.client.refresh_token(refresh_token).await
    }

    pub async fn get_user_info(&self, access_token: &str) -> Result<UserInfo, AppError> {
        self.client.get_user_info(access_token).await
    }

    pub async fn clear(&self) {
        *self.device_code.write().await = None;
        *self.code_verifier.write().await = None;
        *self.user_code.write().await = None;
        *self.verification_uri.write().await = None;
        *self.expires_at.write().await = None;
    }

    pub async fn get_status(&self) -> OAuthStatus {
        let user_code = self.user_code.read().await.clone();
        let verification_uri = self.verification_uri.read().await.clone();
        let expires_at = *self.expires_at.read().await;

        OAuthStatus {
            user_code,
            verification_uri,
            expires_at,
            has_token: false,
        }
    }
}

impl Default for OAuthState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceAuthResponse {
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: Option<String>,
    pub expires_in: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthStatus {
    pub user_code: Option<String>,
    pub verification_uri: Option<String>,
    pub expires_at: Option<i64>,
    pub has_token: bool,
}

fn generate_code_verifier() -> String {
    let mut bytes = [0u8; 32];
    getrandom(&mut bytes).unwrap();
    URL_SAFE_NO_PAD.encode(bytes)
}

fn generate_code_challenge(verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let result = hasher.finalize();
    URL_SAFE_NO_PAD.encode(result)
}
