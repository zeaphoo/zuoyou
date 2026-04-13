/// Advanced persistence features
/// Including: PairLocks with DB operations, KeyValueStore,
/// Backtest/Hyperopt databases, advanced queries
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use std::collections::HashMap;
use tracing::{debug, info};

use crate::errors::{Result, ZuoyouError};

// ==================== PairLocks ====================

/// PairLock with database operations
pub struct PairLockRepository {
    pool: SqlitePool,
}

impl PairLockRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Create pair_locks table
    pub async fn init_db(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS pair_locks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                pair TEXT NOT NULL,
                side TEXT,
                reason TEXT NOT NULL,
                until DATETIME NOT NULL,
                active INTEGER NOT NULL DEFAULT 1,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        info!("PairLocks table initialized");
        Ok(())
    }
    
    /// Add a new lock
    pub async fn add_lock(
        &self,
        pair: &str,
        reason: &str,
        duration_minutes: i64,
        side: Option<&str>,
    ) -> Result<i64> {
        let until = Utc::now() + Duration::minutes(duration_minutes);
        
        let result = sqlx::query(
            r#"
            INSERT INTO pair_locks (pair, side, reason, until, active)
            VALUES (?, ?, ?, ?, 1)
            "#,
        )
        .bind(pair)
        .bind(side)
        .bind(reason)
        .bind(until)
        .execute(&self.pool)
        .await?;
        
        let id = result.last_insert_rowid();
        info!("Added pair lock: {} for {} minutes", pair, duration_minutes);
        
        Ok(id)
    }
    
    /// Check if a pair is currently locked
    pub async fn is_pair_locked(&self, pair: &str, side: Option<&str>) -> Result<bool> {
        let now = Utc::now();
        
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM pair_locks
            WHERE pair = ?
              AND active = 1
              AND until > ?
              AND (side IS NULL OR side = ?)
            "#,
        )
        .bind(pair)
        .bind(now)
        .bind(side)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(count.0 > 0)
    }
    
    /// Get all active locks
    pub async fn get_active_locks(&self) -> Result<Vec<PairLockRecord>> {
        let now = Utc::now();
        
        let locks = sqlx::query_as::<_, PairLockRecord>(
            r#"
            SELECT * FROM pair_locks
            WHERE active = 1 AND until > ?
            ORDER BY until ASC
            "#,
        )
        .bind(now)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(locks)
    }
    
    /// Remove a lock
    pub async fn remove_lock(&self, lock_id: i64) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE pair_locks SET active = 0
            WHERE id = ?
            "#,
        )
        .bind(lock_id)
        .execute(&self.pool)
        .await?;
        
        debug!("Removed pair lock: {}", lock_id);
        Ok(())
    }
    
    /// Clean up expired locks
    pub async fn cleanup_expired_locks(&self) -> Result<usize> {
        let now = Utc::now();
        
        let result = sqlx::query(
            r#"
            UPDATE pair_locks SET active = 0
            WHERE active = 1 AND until <= ?
            "#,
        )
        .bind(now)
        .execute(&self.pool)
        .await?;
        
        let count = result.rows_affected() as usize;
        if count > 0 {
            debug!("Cleaned up {} expired pair locks", count);
        }
        
        Ok(count)
    }
    
    /// Get lock history for a pair
    pub async fn get_lock_history(&self, pair: &str, limit: i64) -> Result<Vec<PairLockRecord>> {
        let locks = sqlx::query_as::<_, PairLockRecord>(
            r#"
            SELECT * FROM pair_locks
            WHERE pair = ?
            ORDER BY created_at DESC
            LIMIT ?
            "#,
        )
        .bind(pair)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(locks)
    }
}

/// PairLock database record
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct PairLockRecord {
    pub id: i64,
    pub pair: String,
    pub side: Option<String>,
    pub reason: String,
    pub until: DateTime<Utc>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
}

// ==================== KeyValueStore ====================

/// Key-Value store for custom data
pub struct KeyValueStore {
    pool: SqlitePool,
}

impl KeyValueStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Initialize key_value table
    pub async fn init_db(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS key_value_store (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                key TEXT UNIQUE NOT NULL,
                value TEXT NOT NULL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        info!("KeyValueStore table initialized");
        Ok(())
    }
    
    /// Set a key-value pair
    pub async fn set(&self, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO key_value_store (key, value, updated_at)
            VALUES (?, ?, CURRENT_TIMESTAMP)
            ON CONFLICT(key) DO UPDATE SET value = ?, updated_at = CURRENT_TIMESTAMP
            "#,
        )
        .bind(key)
        .bind(value)
        .bind(value)
        .execute(&self.pool)
        .await?;
        
        debug!("Set key-value: {}", key);
        Ok(())
    }
    
    /// Get a value by key
    pub async fn get(&self, key: &str) -> Result<Option<String>> {
        let result: Option<(String,)> = sqlx::query_as(
            r#"
            SELECT value FROM key_value_store
            WHERE key = ?
            "#,
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result.map(|r| r.0))
    }
    
    /// Get a typed value (JSON deserialize)
    pub async fn get_typed<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<Option<T>> {
        if let Some(value) = self.get(key).await? {
            let parsed: T = serde_json::from_str(&value)
                .map_err(|e| ZuoyouError::Configuration(format!("Failed to parse value: {}", e)))?;
            Ok(Some(parsed))
        } else {
            Ok(None)
        }
    }
    
    /// Delete a key-value pair
    pub async fn delete(&self, key: &str) -> Result<()> {
        sqlx::query(
            r#"
            DELETE FROM key_value_store WHERE key = ?
            "#,
        )
        .bind(key)
        .execute(&self.pool)
        .await?;
        
        debug!("Deleted key: {}", key);
        Ok(())
    }
    
    /// Get all keys
    pub async fn get_all_keys(&self) -> Result<Vec<String>> {
        let keys: Vec<(String,)> = sqlx::query_as(
            r#"
            SELECT key FROM key_value_store ORDER BY key
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(keys.into_iter().map(|k| k.0).collect())
    }
    
    /// Get all key-value pairs
    pub async fn get_all(&self) -> Result<HashMap<String, String>> {
        let pairs: Vec<(String, String)> = sqlx::query_as(
            r#"
            SELECT key, value FROM key_value_store ORDER BY key
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(pairs.into_iter().collect())
    }
    
    /// Check if key exists
    pub async fn exists(&self, key: &str) -> Result<bool> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM key_value_store WHERE key = ?
            "#,
        )
        .bind(key)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(count.0 > 0)
    }
}

// ==================== Backtest Database ====================

/// Backtest results database
pub struct BacktestDatabase {
    pool: SqlitePool,
}

impl BacktestDatabase {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Initialize backtest tables
    pub async fn init_db(&self) -> Result<()> {
        // Backtest runs table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS backtest_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                strategy TEXT NOT NULL,
                timerange TEXT NOT NULL,
                config_hash TEXT NOT NULL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                total_trades INTEGER DEFAULT 0,
                total_profit_percent REAL DEFAULT 0.0,
                win_rate REAL DEFAULT 0.0,
                max_drawdown_percent REAL DEFAULT 0.0,
                duration_minutes REAL DEFAULT 0.0,
                status TEXT DEFAULT 'running'
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        // Backtest trades table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS backtest_trades (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                backtest_id INTEGER NOT NULL,
                pair TEXT NOT NULL,
                open_date DATETIME NOT NULL,
                close_date DATETIME,
                open_price REAL NOT NULL,
                close_price REAL,
                amount REAL NOT NULL,
                profit_percent REAL DEFAULT 0.0,
                profit_abs REAL DEFAULT 0.0,
                is_open INTEGER DEFAULT 1,
                exit_reason TEXT,
                exit_order_status TEXT,
                FOREIGN KEY (backtest_id) REFERENCES backtest_runs(id)
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        // Create indexes
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_backtest_trades_backtest_id 
            ON backtest_trades(backtest_id)
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        info!("Backtest database initialized");
        Ok(())
    }
    
    /// Save backtest run
    pub async fn save_backtest_run(&self, run: &BacktestRun) -> Result<i64> {
        let result = sqlx::query(
            r#"
            INSERT INTO backtest_runs 
            (strategy, timerange, config_hash, total_trades, total_profit_percent, 
             win_rate, max_drawdown_percent, duration_minutes, status)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&run.strategy)
        .bind(&run.timerange)
        .bind(&run.config_hash)
        .bind(run.total_trades)
        .bind(run.total_profit_percent)
        .bind(run.win_rate)
        .bind(run.max_drawdown_percent)
        .bind(run.duration_minutes)
        .bind(&run.status)
        .execute(&self.pool)
        .await?;
        
        Ok(result.last_insert_rowid())
    }
    
    /// Save backtest trade
    pub async fn save_backtest_trade(&self, trade: &BacktestTrade) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO backtest_trades 
            (backtest_id, pair, open_date, close_date, open_price, close_price,
             amount, profit_percent, profit_abs, is_open, exit_reason, exit_order_status)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(trade.backtest_id)
        .bind(&trade.pair)
        .bind(trade.open_date)
        .bind(trade.close_date)
        .bind(trade.open_price)
        .bind(trade.close_price)
        .bind(trade.amount)
        .bind(trade.profit_percent)
        .bind(trade.profit_abs)
        .bind(if trade.is_open { 1 } else { 0 })
        .bind(&trade.exit_reason)
        .bind(&trade.exit_order_status)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    /// Get backtest run by ID
    pub async fn get_backtest_run(&self, id: i64) -> Result<Option<BacktestRunRecord>> {
        let run = sqlx::query_as::<_, BacktestRunRecord>(
            r#"
            SELECT * FROM backtest_runs WHERE id = ?
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(run)
    }
    
    /// Get all backtest trades for a run
    pub async fn get_backtest_trades(&self, backtest_id: i64) -> Result<Vec<BacktestTradeRecord>> {
        let trades = sqlx::query_as::<_, BacktestTradeRecord>(
            r#"
            SELECT * FROM backtest_trades
            WHERE backtest_id = ?
            ORDER BY open_date
            "#,
        )
        .bind(backtest_id)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(trades)
    }
    
    /// Get all backtest runs
    pub async fn get_all_backtest_runs(&self) -> Result<Vec<BacktestRunRecord>> {
        let runs = sqlx::query_as::<_, BacktestRunRecord>(
            r#"
            SELECT * FROM backtest_runs
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(runs)
    }
}

/// Backtest run information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestRun {
    pub strategy: String,
    pub timerange: String,
    pub config_hash: String,
    pub total_trades: i64,
    pub total_profit_percent: f64,
    pub win_rate: f64,
    pub max_drawdown_percent: f64,
    pub duration_minutes: f64,
    pub status: String,
}

/// Backtest run database record
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BacktestRunRecord {
    pub id: i64,
    pub strategy: String,
    pub timerange: String,
    pub config_hash: String,
    pub created_at: DateTime<Utc>,
    pub total_trades: i64,
    pub total_profit_percent: f64,
    pub win_rate: f64,
    pub max_drawdown_percent: f64,
    pub duration_minutes: f64,
    pub status: String,
}

/// Backtest trade information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub backtest_id: i64,
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: Option<DateTime<Utc>>,
    pub open_price: f64,
    pub close_price: Option<f64>,
    pub amount: f64,
    pub profit_percent: f64,
    pub profit_abs: f64,
    pub is_open: bool,
    pub exit_reason: Option<String>,
    pub exit_order_status: Option<String>,
}

/// Backtest trade database record
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BacktestTradeRecord {
    pub id: i64,
    pub backtest_id: i64,
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: Option<DateTime<Utc>>,
    pub open_price: f64,
    pub close_price: Option<f64>,
    pub amount: f64,
    pub profit_percent: f64,
    pub profit_abs: f64,
    pub is_open: bool,
    pub exit_reason: Option<String>,
    pub exit_order_status: Option<String>,
}

// ==================== Hyperopt Database ====================

/// Hyperopt results database
pub struct HyperoptDatabase {
    pool: SqlitePool,
}

impl HyperoptDatabase {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Initialize hyperopt tables
    pub async fn init_db(&self) -> Result<()> {
        // Hyperopt runs table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS hyperopt_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                strategy TEXT NOT NULL,
                timerange TEXT NOT NULL,
                epochs INTEGER NOT NULL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                completed_at DATETIME,
                status TEXT DEFAULT 'running',
                best_loss REAL,
                best_params TEXT
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        // Hyperopt trials table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS hyperopt_trials (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                hyperopt_id INTEGER NOT NULL,
                epoch INTEGER NOT NULL,
                params TEXT NOT NULL,
                loss REAL NOT NULL,
                profit_percent REAL,
                profit_abs REAL,
                total_trades INTEGER,
                win_rate REAL,
                duration_seconds REAL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (hyperopt_id) REFERENCES hyperopt_runs(id)
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        // Create indexes
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_hyperopt_trials_hyperopt_id 
            ON hyperopt_trials(hyperopt_id)
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_hyperopt_trials_loss 
            ON hyperopt_trials(loss)
            "#,
        )
        .execute(&self.pool)
        .await?;
        
        info!("Hyperopt database initialized");
        Ok(())
    }
    
    /// Save hyperopt run
    pub async fn save_hyperopt_run(&self, run: &HyperoptRun) -> Result<i64> {
        let result = sqlx::query(
            r#"
            INSERT INTO hyperopt_runs 
            (strategy, timerange, epochs, status, best_loss, best_params)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&run.strategy)
        .bind(&run.timerange)
        .bind(run.epochs)
        .bind(&run.status)
        .bind(run.best_loss)
        .bind(&run.best_params)
        .execute(&self.pool)
        .await?;
        
        Ok(result.last_insert_rowid())
    }
    
    /// Save hyperopt trial
    pub async fn save_hyperopt_trial(&self, trial: &HyperoptTrial) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO hyperopt_trials 
            (hyperopt_id, epoch, params, loss, profit_percent, profit_abs,
             total_trades, win_rate, duration_seconds)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(trial.hyperopt_id)
        .bind(trial.epoch)
        .bind(&trial.params)
        .bind(trial.loss)
        .bind(trial.profit_percent)
        .bind(trial.profit_abs)
        .bind(trial.total_trades)
        .bind(trial.win_rate)
        .bind(trial.duration_seconds)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    /// Get best trials
    pub async fn get_best_trials(
        &self,
        hyperopt_id: i64,
        limit: i64,
    ) -> Result<Vec<HyperoptTrialRecord>> {
        let trials = sqlx::query_as::<_, HyperoptTrialRecord>(
            r#"
            SELECT * FROM hyperopt_trials
            WHERE hyperopt_id = ?
            ORDER BY loss ASC
            LIMIT ?
            "#,
        )
        .bind(hyperopt_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(trials)
    }
    
    /// Get hyperopt run by ID
    pub async fn get_hyperopt_run(&self, id: i64) -> Result<Option<HyperoptRunRecord>> {
        let run = sqlx::query_as::<_, HyperoptRunRecord>(
            r#"
            SELECT * FROM hyperopt_runs WHERE id = ?
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(run)
    }
}

/// Hyperopt run information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptRun {
    pub strategy: String,
    pub timerange: String,
    pub epochs: i64,
    pub status: String,
    pub best_loss: Option<f64>,
    pub best_params: String,
}

/// Hyperopt run database record
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct HyperoptRunRecord {
    pub id: i64,
    pub strategy: String,
    pub timerange: String,
    pub epochs: i64,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: String,
    pub best_loss: Option<f64>,
    pub best_params: String,
}

/// Hyperopt trial information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptTrial {
    pub hyperopt_id: i64,
    pub epoch: i64,
    pub params: String,
    pub loss: f64,
    pub profit_percent: Option<f64>,
    pub profit_abs: Option<f64>,
    pub total_trades: Option<i64>,
    pub win_rate: Option<f64>,
    pub duration_seconds: Option<f64>,
}

/// Hyperopt trial database record
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct HyperoptTrialRecord {
    pub id: i64,
    pub hyperopt_id: i64,
    pub epoch: i64,
    pub params: String,
    pub loss: f64,
    pub profit_percent: Option<f64>,
    pub profit_abs: Option<f64>,
    pub total_trades: Option<i64>,
    pub win_rate: Option<f64>,
    pub duration_seconds: Option<f64>,
    pub created_at: DateTime<Utc>,
}

// ==================== Advanced Query Helpers ====================

/// Trade statistics for advanced queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeStatistics {
    pub total_trades: i64,
    pub winning_trades: i64,
    pub losing_trades: i64,
    pub win_rate: f64,
    pub total_profit: Decimal,
    pub avg_profit: Decimal,
    pub max_profit: Decimal,
    pub max_loss: Decimal,
    pub profit_factor: Decimal,
    pub avg_duration_hours: f64,
}

/// Advanced trade query helper
pub struct AdvancedTradeQueries {
    pool: SqlitePool,
}

impl AdvancedTradeQueries {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Get trade statistics for a pair
    pub async fn get_pair_statistics(&self, pair: &str) -> Result<TradeStatistics> {
        let stats: (i64, i64, i64, f64, f64, f64, f64, f64, f64) = sqlx::query_as(
            r#"
            SELECT 
                COUNT(*) as total_trades,
                SUM(CASE WHEN profit_percent > 0 THEN 1 ELSE 0 END) as winning_trades,
                SUM(CASE WHEN profit_percent <= 0 THEN 1 ELSE 0 END) as losing_trades,
                CAST(SUM(CASE WHEN profit_percent > 0 THEN 1 ELSE 0 END) AS REAL) / COUNT(*) as win_rate,
                SUM(profit_abs) as total_profit,
                AVG(profit_abs) as avg_profit,
                MAX(profit_abs) as max_profit,
                MIN(profit_abs) as max_loss,
                AVG(julianday(close_date) - julianday(open_date)) * 24 as avg_duration_hours
            FROM trades
            WHERE pair = ? AND is_open = 0
            "#,
        )
        .bind(pair)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(TradeStatistics {
            total_trades: stats.0,
            winning_trades: stats.1,
            losing_trades: stats.2,
            win_rate: stats.3,
            total_profit: Decimal::from_f64_retain(stats.4).unwrap_or(Decimal::ZERO),
            avg_profit: Decimal::from_f64_retain(stats.5).unwrap_or(Decimal::ZERO),
            max_profit: Decimal::from_f64_retain(stats.6).unwrap_or(Decimal::ZERO),
            max_loss: Decimal::from_f64_retain(stats.7).unwrap_or(Decimal::ZERO),
            profit_factor: if stats.2 > 0 {
                Decimal::from_f64_retain(stats.4.abs() / stats.2 as f64).unwrap_or(Decimal::ZERO)
            } else {
                Decimal::ZERO
            },
            avg_duration_hours: stats.8,
        })
    }
    
    /// Get top performing pairs
    pub async fn get_top_pairs(&self, limit: i64) -> Result<Vec<(String, f64)>> {
        let pairs: Vec<(String, f64)> = sqlx::query_as(
            r#"
            SELECT pair, SUM(profit_abs) as total_profit
            FROM trades
            WHERE is_open = 0
            GROUP BY pair
            ORDER BY total_profit DESC
            LIMIT ?
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(pairs)
    }
    
    /// Get daily profit summary
    pub async fn get_daily_profit(&self, days: i64) -> Result<Vec<(String, f64)>> {
        let daily: Vec<(String, f64)> = sqlx::query_as(
            r#"
            SELECT 
                strftime('%Y-%m-%d', close_date) as date,
                SUM(profit_abs) as daily_profit
            FROM trades
            WHERE is_open = 0 
              AND close_date > datetime('now', ?)
            GROUP BY date
            ORDER BY date DESC
            "#,
        )
        .bind(format!("-{} days", days))
        .fetch_all(&self.pool)
        .await?;
        
        Ok(daily)
    }
    
    /// Get exit reason statistics
    pub async fn get_exit_reason_stats(&self) -> Result<Vec<(String, i64, f64)>> {
        let stats: Vec<(String, i64, f64)> = sqlx::query_as(
            r#"
            SELECT 
                COALESCE(exit_reason, 'unknown') as reason,
                COUNT(*) as count,
                AVG(profit_percent) as avg_profit
            FROM trades
            WHERE is_open = 0
            GROUP BY exit_reason
            ORDER BY count DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(stats)
    }
}
