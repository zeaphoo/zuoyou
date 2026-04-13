use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::*;

pub async fn get_dashboard_data(pool: &SqlitePool) -> Result<DashboardData> {
    let agents = get_agent_summary(pool).await?;
    let trading = get_trading_summary(pool).await?;
    let recent_trades = get_recent_trades(pool, 20).await?;
    let agent_states = get_all_agents(pool).await?;

    Ok(DashboardData {
        agents,
        trading,
        recent_trades,
        agent_states,
    })
}

pub async fn get_agent_summary(pool: &SqlitePool) -> Result<AgentSummary> {
    let row: (i64, Option<i64>, Option<i64>, Option<i64>, Option<i64>, Option<i64>) = sqlx::query_as(
        r#"
        SELECT 
            COUNT(*) as total_agents,
            SUM(CASE WHEN status = 'running' THEN 1 ELSE 0 END) as running_agents,
            SUM(CASE WHEN status = 'stopped' THEN 1 ELSE 0 END) as stopped_agents,
            SUM(CASE WHEN status = 'error' THEN 1 ELSE 0 END) as error_agents,
            SUM(CASE WHEN architecture = 'freqtrade' THEN 1 ELSE 0 END) as freqtrade_agents,
            SUM(CASE WHEN architecture = 'custom' THEN 1 ELSE 0 END) as custom_agents
        FROM trading_agents
        "#
    )
    .fetch_one(pool)
    .await?;

    Ok(AgentSummary {
        total_agents: row.0,
        running_agents: row.1.unwrap_or(0),
        stopped_agents: row.2.unwrap_or(0),
        error_agents: row.3.unwrap_or(0),
        freqtrade_agents: row.4.unwrap_or(0),
        custom_agents: row.5.unwrap_or(0),
    })
}

pub async fn get_trading_summary(pool: &SqlitePool) -> Result<TradingSummary> {
    let row: (i64, Option<f64>, Option<f64>, Option<f64>, Option<f64>) = sqlx::query_as(
        r#"
        SELECT 
            COUNT(*) as total_trades,
            SUM(price * quantity) as total_volume,
            SUM(pnl) as total_pnl,
            AVG(CASE WHEN pnl > 0 THEN 1.0 ELSE 0.0 END) as win_rate,
            AVG(pnl) as avg_pnl_per_trade
        FROM trade_records
        "#
    )
    .fetch_one(pool)
    .await?;

    Ok(TradingSummary {
        total_trades: row.0,
        total_volume: row.1.unwrap_or(0.0),
        total_pnl: row.2.unwrap_or(0.0),
        win_rate: row.3.unwrap_or(0.0),
        avg_pnl_per_trade: row.4.unwrap_or(0.0),
    })
}

pub async fn get_all_agents(pool: &SqlitePool) -> Result<Vec<TradingAgent>> {
    let rows = sqlx::query(
        r#"
        SELECT id, name, symbol, status,
               description, architecture, directory, parameters, env_vars, runtime, dependencies,
               config, last_error, is_active, created_by, created_at, updated_at
        FROM trading_agents
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(pool)
    .await?;

    let agents = rows.into_iter().map(|row| {
        TradingAgent {
            id: row.get("id"),
            name: row.get("name"),
            symbol: row.get("symbol"),
            status: row.get("status"),
            description: row.get("description"),
            architecture: row.get("architecture"),
            directory: row.get("directory"),
            parameters: row.get("parameters"),
            env_vars: row.get("env_vars"),
            runtime: row.get("runtime"),
            dependencies: row.get("dependencies"),
            config: row.get("config"),
            last_error: row.get("last_error"),
            is_active: row.get("is_active"),
            created_by: row.get("created_by"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }).collect();

    Ok(agents)
}

pub async fn get_agent_by_id(pool: &SqlitePool, id: &str) -> Result<Option<TradingAgent>> {
    let row = sqlx::query(
        r#"
        SELECT id, name, symbol, status,
               description, architecture, directory, parameters, env_vars, runtime, dependencies,
               config, last_error, is_active, created_by, created_at, updated_at
        FROM trading_agents
        WHERE id = ?
        "#
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|row| TradingAgent {
        id: row.get("id"),
        name: row.get("name"),
        symbol: row.get("symbol"),
        status: row.get("status"),
        description: row.get("description"),
        architecture: row.get("architecture"),
        directory: row.get("directory"),
        parameters: row.get("parameters"),
        env_vars: row.get("env_vars"),
        runtime: row.get("runtime"),
        dependencies: row.get("dependencies"),
        config: row.get("config"),
        last_error: row.get("last_error"),
        is_active: row.get("is_active"),
        created_by: row.get("created_by"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }))
}

pub async fn create_agent(pool: &SqlitePool, request: CreateAgentRequest) -> Result<TradingAgent> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let architecture = request.architecture.unwrap_or_else(|| "freqtrade".to_string());

    sqlx::query(
        r#"
        INSERT INTO trading_agents (
            id, name, symbol, status,
            description, architecture, directory, parameters, env_vars, runtime, dependencies,
            config, is_active, created_at, updated_at
        )
        VALUES (?, ?, ?, 'stopped', ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?)
        "#
    )
    .bind(&id)
    .bind(&request.name)
    .bind(&request.symbol)
    .bind(&request.description)
    .bind(&architecture)
    .bind(&request.directory)
    .bind(&request.parameters)
    .bind(&request.env_vars)
    .bind(&request.runtime)
    .bind(&request.dependencies)
    .bind(&request.config)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    get_agent_by_id(pool, &id).await?.ok_or_else(|| anyhow::anyhow!("Failed to create agent"))
}

pub async fn update_agent(pool: &SqlitePool, id: &str, request: UpdateAgentRequest) -> Result<Option<TradingAgent>> {
    let now = chrono::Utc::now().to_rfc3339();
    
    let mut updates = vec![];
    if request.name.is_some() { updates.push("name = ?"); }
    if request.status.is_some() { updates.push("status = ?"); }
    if request.description.is_some() { updates.push("description = ?"); }
    if request.parameters.is_some() { updates.push("parameters = ?"); }
    if request.env_vars.is_some() { updates.push("env_vars = ?"); }
    if request.config.is_some() { updates.push("config = ?"); }
    if request.last_error.is_some() { updates.push("last_error = ?"); }
    
    if updates.is_empty() {
        return get_agent_by_id(pool, id).await;
    }
    
    let sql = format!("UPDATE trading_agents SET {}, updated_at = ? WHERE id = ?", updates.join(", "));
    
    let mut query = sqlx::query(&sql);
    if let Some(v) = request.name { query = query.bind(v); }
    if let Some(v) = request.status { query = query.bind(v); }
    if let Some(v) = request.description { query = query.bind(v); }
    if let Some(v) = request.parameters { query = query.bind(v); }
    if let Some(v) = request.env_vars { query = query.bind(v); }
    if let Some(v) = request.config { query = query.bind(v); }
    if let Some(v) = request.last_error { query = query.bind(v); }
    
    query.bind(&now).bind(id).execute(pool).await?;
    get_agent_by_id(pool, id).await
}

pub async fn delete_agent(pool: &SqlitePool, id: &str) -> Result<bool> {
    let result = sqlx::query("DELETE FROM trading_agents WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn get_recent_trades(pool: &SqlitePool, limit: i64) -> Result<Vec<TradeRecord>> {
    let rows = sqlx::query(
        r#"
        SELECT id, agent_id, symbol, side, price, quantity, fee, pnl, status, executed_at
        FROM trade_records
        ORDER BY executed_at DESC
        LIMIT ?
        "#
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|row| TradeRecord {
        id: row.get("id"),
        agent_id: row.get("agent_id"),
        symbol: row.get("symbol"),
        side: row.get("side"),
        price: row.get("price"),
        quantity: row.get("quantity"),
        fee: row.get("fee"),
        pnl: row.get("pnl"),
        status: row.get("status"),
        executed_at: row.get("executed_at"),
    }).collect())
}

pub async fn get_agent_trades(pool: &SqlitePool, agent_id: &str, limit: i64) -> Result<Vec<TradeRecord>> {
    let rows = sqlx::query(
        r#"
        SELECT id, agent_id, symbol, side, price, quantity, fee, pnl, status, executed_at
        FROM trade_records
        WHERE agent_id = ?
        ORDER BY executed_at DESC
        LIMIT ?
        "#
    )
    .bind(agent_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|row| TradeRecord {
        id: row.get("id"),
        agent_id: row.get("agent_id"),
        symbol: row.get("symbol"),
        side: row.get("side"),
        price: row.get("price"),
        quantity: row.get("quantity"),
        fee: row.get("fee"),
        pnl: row.get("pnl"),
        status: row.get("status"),
        executed_at: row.get("executed_at"),
    }).collect())
}

pub async fn get_agent_performance(pool: &SqlitePool, agent_id: &str) -> Result<Vec<PerformanceMetric>> {
    let rows = sqlx::query(
        r#"
        SELECT id, agent_id, date, total_trades, winning_trades, losing_trades, 
               total_pnl, win_rate, max_drawdown, sharpe_ratio, created_at
        FROM performance_metrics
        WHERE agent_id = ?
        ORDER BY date DESC
        "#
    )
    .bind(agent_id)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|row| PerformanceMetric {
        id: row.get("id"),
        agent_id: row.get("agent_id"),
        date: row.get("date"),
        total_trades: row.get("total_trades"),
        winning_trades: row.get("winning_trades"),
        losing_trades: row.get("losing_trades"),
        total_pnl: row.get("total_pnl"),
        win_rate: row.get("win_rate"),
        max_drawdown: row.get("max_drawdown"),
        sharpe_ratio: row.get("sharpe_ratio"),
        created_at: row.get("created_at"),
    }).collect())
}

pub async fn get_user_by_username(pool: &SqlitePool, username: &str) -> Result<Option<User>> {
    let row = sqlx::query(
        r#"
        SELECT id, username, password_hash, email, role, is_active, last_login, created_at, updated_at
        FROM users
        WHERE username = ? AND is_active = 1
        "#
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|row| User {
        id: row.get("id"),
        username: row.get("username"),
        password_hash: row.get("password_hash"),
        email: row.get("email"),
        role: row.get("role"),
        is_active: row.get("is_active"),
        last_login: row.get("last_login"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }))
}

pub async fn get_user_by_id(pool: &SqlitePool, id: &str) -> Result<Option<User>> {
    let row = sqlx::query(
        r#"
        SELECT id, username, password_hash, email, role, is_active, last_login, created_at, updated_at
        FROM users
        WHERE id = ? AND is_active = 1
        "#
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|row| User {
        id: row.get("id"),
        username: row.get("username"),
        password_hash: row.get("password_hash"),
        email: row.get("email"),
        role: row.get("role"),
        is_active: row.get("is_active"),
        last_login: row.get("last_login"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }))
}

#[allow(dead_code)]
pub async fn create_user(pool: &SqlitePool, request: CreateUserRequest, password_hash: &str) -> Result<User> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let role = request.role.unwrap_or_else(|| "member".to_string());

    sqlx::query(
        r#"
        INSERT INTO users (id, username, password_hash, email, role, is_active, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, 1, ?, ?)
        "#
    )
    .bind(&id)
    .bind(&request.username)
    .bind(password_hash)
    .bind(&request.email)
    .bind(&role)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    get_user_by_id(pool, &id).await?.ok_or_else(|| anyhow::anyhow!("Failed to create user"))
}

pub async fn update_user_last_login(pool: &SqlitePool, id: &str) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query("UPDATE users SET last_login = ?, updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn count_users(pool: &SqlitePool) -> Result<i64> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

pub async fn insert_admin_user(pool: &SqlitePool, id: &str, password_hash: &str, now: &str) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO users (id, username, password_hash, email, role, is_active, created_at, updated_at)
        VALUES (?, 'admin', ?, 'admin@zuoyou.local', 'admin', 1, ?, ?)
        "#
    )
    .bind(id)
    .bind(password_hash)
    .bind(now)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}
