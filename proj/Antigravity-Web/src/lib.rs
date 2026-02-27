pub mod config;
pub mod db;
pub mod error;
pub mod oauth;
pub mod api;
pub mod proxy;

use std::sync::Arc;
use oauth::OAuthState;

pub use config::Config;
pub use error::{AppError, AppResult};

static OAUTH_STATE: std::sync::OnceLock<Arc<OAuthState>> = std::sync::OnceLock::new();

pub fn get_oauth_state() -> Arc<OAuthState> {
    OAUTH_STATE.get_or_init(|| Arc::new(OAuthState::new())).clone()
}
