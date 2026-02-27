use once_cell::sync::Lazy;
use rusqlite::{Connection, Result as SqliteResult};
use std::path::PathBuf;
use std::sync::Mutex;
use tracing::info;

pub mod accounts;
pub mod logs;
pub mod quota;

static DB_CONNECTION: Lazy<Mutex<Option<Connection>>> = Lazy::new(|| Mutex::new(None));

pub fn get_db_path() -> PathBuf {
    let data_dir = crate::config::Config::data_dir();
    std::fs::create_dir_all(&data_dir).ok();
    data_dir.join("antigravity.db")
}

pub fn get_connection() -> SqliteResult<std::sync::MutexGuard<'static, Option<Connection>>> {
    let guard = DB_CONNECTION.lock().unwrap();
    if guard.is_some() {
        Ok(guard)
    } else {
        Err(rusqlite::Error::InvalidPath(
            "Database not initialized".into(),
        ))
    }
}

pub fn init_db() -> Result<(), String> {
    let db_path = get_db_path();
    info!("Initializing database at: {:?}", db_path);

    let conn = Connection::open(&db_path).map_err(|e| format!("Failed to open database: {}", e))?;

    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| format!("Failed to set WAL mode: {}", e))?;

    conn.execute_batch(
        r#"
        -- 账号表
        CREATE TABLE IF NOT EXISTS accounts (
            id TEXT PRIMARY KEY,
            provider TEXT NOT NULL CHECK(provider IN ('google', 'qwen')),
            email TEXT,
            name TEXT,
            refresh_token TEXT NOT NULL,
            access_token TEXT,
            token_type TEXT DEFAULT 'Bearer',
            token_expiry INTEGER,
            disabled INTEGER DEFAULT 0,
            proxy_disabled INTEGER DEFAULT 0,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            last_used INTEGER
        );
        
        CREATE INDEX IF NOT EXISTS idx_accounts_provider ON accounts(provider);
        CREATE INDEX IF NOT EXISTS idx_accounts_active ON accounts(proxy_disabled);
        
        -- 配额表
        CREATE TABLE IF NOT EXISTS quotas (
            account_id TEXT PRIMARY KEY,
            provider TEXT DEFAULT 'google',
            models TEXT,
            last_updated INTEGER
        );
        
        -- Token 使用统计
        CREATE TABLE IF NOT EXISTS token_usage (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            account_id TEXT NOT NULL,
            provider TEXT NOT NULL,
            model TEXT NOT NULL,
            input_tokens INTEGER DEFAULT 0,
            output_tokens INTEGER DEFAULT 0,
            timestamp INTEGER NOT NULL
        );
        
        CREATE INDEX IF NOT EXISTS idx_token_usage_account ON token_usage(account_id);
        CREATE INDEX IF NOT EXISTS idx_token_usage_time ON token_usage(timestamp);
        
        -- 代理请求日志
        CREATE TABLE IF NOT EXISTS proxy_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            provider TEXT NOT NULL,
            account_id TEXT,
            model TEXT,
            status_code INTEGER,
            latency_ms INTEGER,
            timestamp INTEGER NOT NULL,
            request_body TEXT,
            response_body TEXT
        );
        
        CREATE INDEX IF NOT EXISTS idx_proxy_logs_time ON proxy_logs(timestamp);
        CREATE INDEX IF NOT EXISTS idx_proxy_logs_account ON proxy_logs(account_id);
        "#,
    )
    .map_err(|e| format!("Failed to create tables: {}", e))?;

    let mut guard = DB_CONNECTION.lock().unwrap();
    *guard = Some(conn);

    info!("Database initialized successfully");
    Ok(())
}

pub fn close_db() {
    let mut guard = DB_CONNECTION.lock().unwrap();
    *guard = None;
}
