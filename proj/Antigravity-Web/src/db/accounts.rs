use crate::db;
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub provider: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub refresh_token: String,
    pub access_token: Option<String>,
    pub token_type: Option<String>,
    pub token_expiry: Option<i64>,
    pub disabled: bool,
    pub proxy_disabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_used: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountResponse {
    pub id: String,
    pub provider: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub disabled: bool,
    pub proxy_disabled: bool,
    pub is_active: bool,
}

pub fn create_account(account: &Account) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    conn.execute(
        r#"INSERT INTO accounts 
           (id, provider, email, name, refresh_token, access_token, token_type, token_expiry, disabled, proxy_disabled, created_at, updated_at, last_used)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)"#,
        params![
            account.id,
            account.provider,
            account.email,
            account.name,
            account.refresh_token,
            account.access_token,
            account.token_type,
            account.token_expiry,
            account.disabled as i32,
            account.proxy_disabled as i32,
            account.created_at,
            account.updated_at,
            account.last_used,
        ],
    ).map_err(AppError::Database)?;

    Ok(())
}

pub fn get_account(id: &str) -> AppResult<Option<Account>> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut stmt = conn.prepare(
        r#"SELECT id, provider, email, name, refresh_token, access_token, token_type, token_expiry, disabled, proxy_disabled, created_at, updated_at, last_used
           FROM accounts WHERE id = ?1"#
    ).map_err(AppError::Database)?;

    let result = stmt.query_row(params![id], |row| {
        Ok(Account {
            id: row.get(0)?,
            provider: row.get(1)?,
            email: row.get(2)?,
            name: row.get(3)?,
            refresh_token: row.get(4)?,
            access_token: row.get(5)?,
            token_type: row.get(6)?,
            token_expiry: row.get(7)?,
            disabled: row.get::<_, i32>(8)? != 0,
            proxy_disabled: row.get::<_, i32>(9)? != 0,
            created_at: row.get(10)?,
            updated_at: row.get(11)?,
            last_used: row.get(12)?,
        })
    });

    match result {
        Ok(account) => Ok(Some(account)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(AppError::Database(e)),
    }
}

pub fn get_account_by_provider(provider: &str) -> AppResult<Option<Account>> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut stmt = conn.prepare(
        r#"SELECT id, provider, email, name, refresh_token, access_token, token_type, token_expiry, disabled, proxy_disabled, created_at, updated_at, last_used
           FROM accounts WHERE provider = ?1 AND proxy_disabled = 0 AND disabled = 0
           ORDER BY last_used DESC NULLS LAST LIMIT 1"#
    ).map_err(AppError::Database)?;

    let result = stmt.query_row(params![provider], |row| {
        Ok(Account {
            id: row.get(0)?,
            provider: row.get(1)?,
            email: row.get(2)?,
            name: row.get(3)?,
            refresh_token: row.get(4)?,
            access_token: row.get(5)?,
            token_type: row.get(6)?,
            token_expiry: row.get(7)?,
            disabled: row.get::<_, i32>(8)? != 0,
            proxy_disabled: row.get::<_, i32>(9)? != 0,
            created_at: row.get(10)?,
            updated_at: row.get(11)?,
            last_used: row.get(12)?,
        })
    });

    match result {
        Ok(account) => Ok(Some(account)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(AppError::Database(e)),
    }
}

pub fn list_accounts(provider: Option<&str>) -> AppResult<Vec<AccountResponse>> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut results = Vec::new();

    match provider {
        Some(p) => {
            let mut stmt = conn.prepare(
                r#"SELECT id, provider, email, name, disabled, proxy_disabled FROM accounts WHERE provider = ?1"#
            ).map_err(AppError::Database)?;

            let rows = stmt
                .query_map(params![p], |row| {
                    Ok(AccountResponse {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        email: row.get(2)?,
                        name: row.get(3)?,
                        disabled: row.get::<_, i32>(4)? != 0,
                        proxy_disabled: row.get::<_, i32>(5)? != 0,
                        is_active: row.get::<_, i32>(4)? == 0 && row.get::<_, i32>(5)? == 0,
                    })
                })
                .map_err(AppError::Database)?;

            for row in rows {
                if let Ok(acc) = row {
                    results.push(acc);
                }
            }
        }
        None => {
            let mut stmt = conn
                .prepare(
                    r#"SELECT id, provider, email, name, disabled, proxy_disabled FROM accounts"#,
                )
                .map_err(AppError::Database)?;

            let rows = stmt
                .query_map([], |row| {
                    Ok(AccountResponse {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        email: row.get(2)?,
                        name: row.get(3)?,
                        disabled: row.get::<_, i32>(4)? != 0,
                        proxy_disabled: row.get::<_, i32>(5)? != 0,
                        is_active: row.get::<_, i32>(4)? == 0 && row.get::<_, i32>(5)? == 0,
                    })
                })
                .map_err(AppError::Database)?;

            for row in rows {
                if let Ok(acc) = row {
                    results.push(acc);
                }
            }
        }
    }

    Ok(results)
}

pub fn update_account(account: &Account) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    conn.execute(
        r#"UPDATE accounts SET 
           email = ?2, name = ?3, refresh_token = ?4, access_token = ?5, 
           token_type = ?6, token_expiry = ?7, disabled = ?8, proxy_disabled = ?9, 
           updated_at = ?10, last_used = ?11
           WHERE id = ?1"#,
        params![
            account.id,
            account.email,
            account.name,
            account.refresh_token,
            account.access_token,
            account.token_type,
            account.token_expiry,
            account.disabled as i32,
            account.proxy_disabled as i32,
            account.updated_at,
            account.last_used,
        ],
    )
    .map_err(AppError::Database)?;

    Ok(())
}

pub fn delete_account(id: &str) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])
        .map_err(AppError::Database)?;

    Ok(())
}

pub fn update_last_used(id: &str) -> AppResult<()> {
    let guard = db::get_connection().map_err(AppError::Database)?;
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let now = chrono::Utc::now().timestamp();
    conn.execute(
        "UPDATE accounts SET last_used = ?2 WHERE id = ?1",
        params![id, now],
    )
    .map_err(AppError::Database)?;

    Ok(())
}
