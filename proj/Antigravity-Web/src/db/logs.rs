use crate::db;
use crate::error::{AppError, AppResult};
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyLog {
    pub id: i64,
    pub provider: String,
    pub account_id: Option<String>,
    pub model: Option<String>,
    pub status_code: Option<i32>,
    pub latency_ms: Option<i64>,
    pub timestamp: i64,
    pub request_body: Option<String>,
    pub response_body: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogSummary {
    pub total_requests: i64,
    pub success_count: i64,
    pub error_count: i64,
    pub avg_latency_ms: f64,
}

pub fn record_request(
    provider: &str,
    account_id: Option<&str>,
    model: Option<&str>,
    status_code: Option<i32>,
    latency_ms: Option<i64>,
    request_body: Option<&str>,
    response_body: Option<&str>,
) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let now = chrono::Utc::now().timestamp();

    conn.execute(
        r#"INSERT INTO proxy_logs 
           (provider, account_id, model, status_code, latency_ms, timestamp, request_body, response_body)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,
        params![
            provider,
            account_id,
            model,
            status_code,
            latency_ms,
            now,
            request_body,
            response_body,
        ],
    ).map_err(AppError::Database)?;

    Ok(())
}

pub fn get_logs(provider: Option<&str>, limit: usize, offset: usize) -> AppResult<Vec<ProxyLog>> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let query = match provider {
        Some(_) => {
            "SELECT id, provider, account_id, model, status_code, latency_ms, timestamp, request_body, response_body 
             FROM proxy_logs WHERE provider = ?1 ORDER BY timestamp DESC LIMIT ?2 OFFSET ?3"
        }
        None => {
            "SELECT id, provider, account_id, model, status_code, latency_ms, timestamp, request_body, response_body 
             FROM proxy_logs ORDER BY timestamp DESC LIMIT ?1 OFFSET ?2"
        }
    };

    let mut results = Vec::new();

    match provider {
        Some(p) => {
            let mut stmt = conn.prepare(query).map_err(AppError::Database)?;
            let rows = stmt
                .query_map(params![p, limit as i64, offset as i64], |row| {
                    Ok(ProxyLog {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        account_id: row.get(2)?,
                        model: row.get(3)?,
                        status_code: row.get(4)?,
                        latency_ms: row.get(5)?,
                        timestamp: row.get(6)?,
                        request_body: row.get(7)?,
                        response_body: row.get(8)?,
                    })
                })
                .map_err(AppError::Database)?;

            for row in rows {
                if let Ok(log) = row {
                    results.push(log);
                }
            }
        }
        None => {
            let mut stmt = conn.prepare(query).map_err(AppError::Database)?;
            let rows = stmt
                .query_map(params![limit as i64, offset as i64], |row| {
                    Ok(ProxyLog {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        account_id: row.get(2)?,
                        model: row.get(3)?,
                        status_code: row.get(4)?,
                        latency_ms: row.get(5)?,
                        timestamp: row.get(6)?,
                        request_body: row.get(7)?,
                        response_body: row.get(8)?,
                    })
                })
                .map_err(AppError::Database)?;

            for row in rows {
                if let Ok(log) = row {
                    results.push(log);
                }
            }
        }
    }

    Ok(results)
}

pub fn get_log_summary(provider: Option<&str>) -> AppResult<LogSummary> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let count_query = match provider {
        Some(_) => "SELECT COUNT(*) FROM proxy_logs WHERE provider = ?1",
        None => "SELECT COUNT(*) FROM proxy_logs",
    };

    let success_query = match provider {
        Some(_) => "SELECT COUNT(*) FROM proxy_logs WHERE provider = ?1 AND status_code >= 200 AND status_code < 300",
        None => "SELECT COUNT(*) FROM proxy_logs WHERE status_code >= 200 AND status_code < 300",
    };

    let error_query = match provider {
        Some(_) => "SELECT COUNT(*) FROM proxy_logs WHERE provider = ?1 AND status_code >= 400",
        None => "SELECT COUNT(*) FROM proxy_logs WHERE status_code >= 400",
    };

    let avg_query = match provider {
        Some(_) => {
            "SELECT AVG(latency_ms) FROM proxy_logs WHERE provider = ?1 AND latency_ms IS NOT NULL"
        }
        None => "SELECT AVG(latency_ms) FROM proxy_logs WHERE latency_ms IS NOT NULL",
    };

    let (total, success, error, avg_latency) = match provider {
        Some(p) => {
            let total: i64 = conn
                .query_row(count_query, params![p], |row| row.get(0))
                .map_err(AppError::Database)?;
            let success: i64 = conn
                .query_row(success_query, params![p], |row| row.get(0))
                .map_err(AppError::Database)?;
            let error: i64 = conn
                .query_row(error_query, params![p], |row| row.get(0))
                .map_err(AppError::Database)?;
            let avg_latency: Option<f64> = conn
                .query_row(avg_query, params![p], |row| row.get(0))
                .map_err(AppError::Database)?;
            (total, success, error, avg_latency.unwrap_or(0.0))
        }
        None => {
            let total: i64 = conn
                .query_row(count_query, [], |row| row.get(0))
                .map_err(AppError::Database)?;
            let success: i64 = conn
                .query_row(success_query, [], |row| row.get(0))
                .map_err(AppError::Database)?;
            let error: i64 = conn
                .query_row(error_query, [], |row| row.get(0))
                .map_err(AppError::Database)?;
            let avg_latency: Option<f64> = conn
                .query_row(avg_query, [], |row| row.get(0))
                .map_err(AppError::Database)?;
            (total, success, error, avg_latency.unwrap_or(0.0))
        }
    };

    Ok(LogSummary {
        total_requests: total,
        success_count: success,
        error_count: error,
        avg_latency_ms: avg_latency,
    })
}
