/// Database migrations
/// 
/// Manages database schema migrations

use crate::errors::{Result, ZuoyouError};
use sqlx::{Pool, Sqlite};
use tracing::{info, debug};

/// Current database version
#[allow(dead_code)]
const CURRENT_VERSION: i32 = 1;

/// Migration manager
pub struct MigrationManager;

impl MigrationManager {
    /// Initialize database with migrations
    pub async fn init(db: &Pool<Sqlite>) -> Result<()> {
        info!("Initializing database migrations...");
        
        // Create migrations table
        Self::create_migrations_table(db).await?;
        
        // Get current version
        let version = Self::get_current_version(db).await?;
        info!("Current database version: {}", version);
        
        // Run pending migrations
        Self::run_migrations(db, version).await?;
        
        info!("Database migrations completed");
        Ok(())
    }
    
    /// Create migrations tracking table
    async fn create_migrations_table(db: &Pool<Sqlite>) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS _migrations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version INTEGER NOT NULL UNIQUE,
                name TEXT NOT NULL,
                applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
            "#
        )
        .execute(db)
        .await
        .map_err(|e| ZuoyouError::Database(e))?;
        
        Ok(())
    }
    
    /// Get current database version
    async fn get_current_version(db: &Pool<Sqlite>) -> Result<i32> {
        let result: Option<(i32,)> = sqlx::query_as(
            "SELECT MAX(version) FROM _migrations"
        )
        .fetch_optional(db)
        .await
        .map_err(|e| ZuoyouError::Database(e))?;
        
        Ok(result.map(|(v,)| v).unwrap_or(0))
    }
    
    /// Run pending migrations
    async fn run_migrations(db: &Pool<Sqlite>, current_version: i32) -> Result<()> {
        for migration in Self::get_migrations() {
            if migration.version > current_version {
                info!("Running migration {}: {}", migration.version, migration.name);
                
                // Run migration in transaction
                let mut tx = db.begin().await.map_err(|e| ZuoyouError::Database(e))?;
                
                for sql in &migration.queries {
                    debug!("Executing: {}", sql);
                    sqlx::query(sql)
                        .execute(&mut *tx)
                        .await
                        .map_err(|e| ZuoyouError::Database(e))?;
                }
                
                // Record migration
                sqlx::query(
                    "INSERT INTO _migrations (version, name) VALUES (?, ?)"
                )
                .bind(migration.version)
                .bind(&migration.name)
                .execute(&mut *tx)
                .await
                .map_err(|e| ZuoyouError::Database(e))?;
                
                tx.commit().await.map_err(|e| ZuoyouError::Database(e))?;
                
                info!("Migration {} completed", migration.version);
            }
        }
        
        Ok(())
    }
    
    /// Get all migrations
    fn get_migrations() -> Vec<Migration> {
        vec![
            Migration {
                version: 1,
                name: "Initial schema".to_string(),
                queries: vec![
                    // Trades table
                    r#"
                    CREATE TABLE IF NOT EXISTS trades (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        pair TEXT NOT NULL,
                        is_open BOOLEAN NOT NULL DEFAULT 1,
                        open_rate TEXT NOT NULL,
                        open_rate_requested TEXT,
                        close_rate TEXT,
                        close_rate_requested TEXT,
                        stake_amount TEXT NOT NULL,
                        amount TEXT,
                        open_timestamp TIMESTAMP NOT NULL,
                        close_timestamp TIMESTAMP,
                        open_fee TEXT,
                        close_fee TEXT,
                        close_profit TEXT,
                        close_profit_abs TEXT,
                        profit_ratio TEXT,
                        stop_loss TEXT,
                        stop_loss_pct TEXT,
                        initial_stop_loss TEXT,
                        initial_stop_loss_pct TEXT,
                        trailing_stop BOOLEAN DEFAULT 0,
                        trailing_stop_positive TEXT,
                        trailing_stop_positive_offset TEXT,
                        min_rate TEXT,
                        max_rate TEXT,
                        exit_reason TEXT,
                        entry_tag TEXT,
                        strategy TEXT,
                        timeframe TEXT,
                        exchange TEXT,
                        is_short BOOLEAN DEFAULT 0,
                        trading_mode TEXT,
                        liquidation_price TEXT,
                        leverage TEXT DEFAULT '1',
                        stoploss_on_exchange BOOLEAN DEFAULT 0,
                        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                        updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                    )
                    "#.to_string(),
                    
                    // Orders table
                    r#"
                    CREATE TABLE IF NOT EXISTS orders (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        trade_id INTEGER,
                        order_id TEXT NOT NULL UNIQUE,
                        pair TEXT NOT NULL,
                        side TEXT NOT NULL,
                        order_type TEXT NOT NULL,
                        status TEXT NOT NULL,
                        price TEXT,
                        average TEXT,
                        amount TEXT NOT NULL,
                        filled TEXT DEFAULT '0',
                        remaining TEXT NOT NULL,
                        cost TEXT,
                        fee TEXT,
                        fee_currency TEXT,
                        timestamp TIMESTAMP NOT NULL,
                        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                        updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                        FOREIGN KEY (trade_id) REFERENCES trades(id)
                    )
                    "#.to_string(),
                    
                    // Pair locks table
                    r#"
                    CREATE TABLE IF NOT EXISTS pairlocks (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        pair TEXT NOT NULL,
                        side TEXT,
                        reason TEXT NOT NULL,
                        until TIMESTAMP NOT NULL,
                        active BOOLEAN DEFAULT 1,
                        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                    )
                    "#.to_string(),
                    
                    // Custom data table
                    r#"
                    CREATE TABLE IF NOT EXISTS custom_data (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        key TEXT NOT NULL UNIQUE,
                        value TEXT NOT NULL,
                        data_type TEXT,
                        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                        updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                    )
                    "#.to_string(),
                    
                    // Indexes
                    "CREATE INDEX IF NOT EXISTS idx_trades_pair ON trades(pair)".to_string(),
                    "CREATE INDEX IF NOT EXISTS idx_trades_is_open ON trades(is_open)".to_string(),
                    "CREATE INDEX IF NOT EXISTS idx_orders_trade_id ON orders(trade_id)".to_string(),
                    "CREATE INDEX IF NOT EXISTS idx_orders_pair ON orders(pair)".to_string(),
                    "CREATE INDEX IF NOT EXISTS idx_pairlocks_pair ON pairlocks(pair)".to_string(),
                    "CREATE INDEX IF NOT EXISTS idx_pairlocks_active ON pairlocks(active)".to_string(),
                ],
            },
        ]
    }
    
    /// Reset database (drop all tables)
    pub async fn reset(db: &Pool<Sqlite>) -> Result<()> {
        info!("Resetting database...");
        
        let tables = vec![
            "trades", "orders", "pairlocks", "custom_data", "_migrations"
        ];
        
        for table in tables {
            sqlx::query(&format!("DROP TABLE IF EXISTS {}", table))
                .execute(db)
                .await
                .map_err(|e| ZuoyouError::Database(e))?;
        }
        
        info!("Database reset completed");
        Ok(())
    }
}

/// Migration definition
struct Migration {
    version: i32,
    name: String,
    queries: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_migrations() {
        let migrations = MigrationManager::get_migrations();
        assert!(!migrations.is_empty());
        assert_eq!(migrations[0].version, 1);
    }
}
