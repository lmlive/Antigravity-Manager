use axum::{
    Router,
    routing::{get, post},
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, error, Level};
use tracing_subscriber::FmtSubscriber;

use antigravity_web::{config::Config, db, api::{oauth::{ApiState, router as oauth_router}, management::{AppState, router as management_router}}};
use antigravity_web::proxy::{ProxyState, router as proxy_router};

async fn health_check() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");
    
    info!("Antigravity Web v0.1.0 starting...");
    
    // 加载配置
    let config = Config::load().unwrap_or_else(|e| {
        error!("Failed to load config: {}, using defaults", e);
        Config::default()
    });
    
    info!("Config loaded: {:?}", config.server);
    
    // 初始化数据库
    if let Err(e) = db::init_db() {
        error!("Failed to initialize database: {}", e);
        std::process::exit(1);
    }
    
    // CORS 配置
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
    
    // 创建 OAuth 状态 (使用全局单例)
    let oauth_state = ApiState {
        oauth: antigravity_web::get_oauth_state(),
        qwen_client: Arc::new(antigravity_web::oauth::qwen::QwenOAuthClient::new()),
    };
    
    // 创建 Proxy 状态
    let proxy_state = ProxyState {
        token_manager: Arc::new(antigravity_web::proxy::TokenManager::new()),
    };
    
    // 创建管理状态
    let management_state = AppState {};
    
    // 创建 API 路由 (使用 merge，但状态会在路由处理时正确克隆)
    // 注意：Axum 的 with_state 会克隆状态给每个请求，这是预期行为
    // 关键是要确保 Arc<OAuthState> 指向同一个堆对象
    let app = Router::new()
        .route("/health", get(health_check))
        .merge(oauth_router(oauth_state))
        .merge(proxy_router(proxy_state))
        .merge(management_router(management_state))
        .layer(cors);
    
    // 绑定地址
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("Server listening on http://{}", addr);
    info!("API Key: {}", config.proxy.api_key);
    info!("");
    info!("Available endpoints:");
    info!("  - OAuth: /oauth/qwen/*");
    info!("  - Proxy:  /v1/chat/completions, /v1/models");
    info!("  - Admin:  /api/accounts/*, /api/logs/*");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
