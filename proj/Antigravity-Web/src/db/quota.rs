use crate::db;
use crate::error::{AppError, AppResult};
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quota {
    pub account_id: String,
    pub provider: String,
    pub models: Vec<ModelQuota>,
    pub last_updated: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelQuota {
    pub name: String,
    pub percentage: i32,
    pub reset_time: String,
}

pub fn save_quota(account_id: &str, provider: &str, models: &[ModelQuota]) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let models_json = serde_json::to_string(models).map_err(AppError::Json)?;
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "INSERT OR REPLACE INTO quotas (account_id, provider, models, last_updated) VALUES (?1, ?2, ?3, ?4)",
        params![account_id, provider, models_json, now],
    ).map_err(AppError::Database)?;

    Ok(())
}

pub fn get_quota(account_id: &str) -> AppResult<Option<Quota>> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut stmt = conn
        .prepare(
            "SELECT account_id, provider, models, last_updated FROM quotas WHERE account_id = ?1",
        )
        .map_err(AppError::Database)?;

    let result = stmt.query_row(params![account_id], |row| {
        let models_json: String = row.get(2)?;
        let models: Vec<ModelQuota> = serde_json::from_str(&models_json).unwrap_or_default();

        Ok(Quota {
            account_id: row.get(0)?,
            provider: row.get(1)?,
            models,
            last_updated: row.get(3)?,
        })
    });

    match result {
        Ok(quota) => Ok(Some(quota)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(AppError::Database(e)),
    }
}

pub fn record_token_usage(
    account_id: &str,
    provider: &str,
    model: &str,
    input_tokens: i64,
    output_tokens: i64,
) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "INSERT INTO token_usage (account_id, provider, model, input_tokens, output_tokens, timestamp) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![account_id, provider, model, input_tokens, output_tokens, now],
    ).map_err(AppError::Database)?;

    Ok(())
}
