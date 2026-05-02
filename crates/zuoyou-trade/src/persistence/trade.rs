/// Trade database operations
/// 
/// This module provides database persistence for Trade objects,
/// mirroring freqtrade's persistence/trade_model.py
/// 
/// Implementation note: Decimal values are stored as TEXT in SQLite
/// to preserve precision, then parsed back to Decimal when loading.

use crate::errors::{Result, ZuoyouError};
use crate::persistence::models::Trade;
use rust_decimal::Decimal;
use sqlx::SqlitePool;
use tracing::{debug, info};

/// Trade repository for database operations
pub struct TradeRepository {
    pool: SqlitePool,
}

impl TradeRepository {
    /// Create a new trade repository
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
    
    /// Get pool reference for direct queries
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Save or update a trade in the database
    /// Mirrors freqtrade's Trade.commit()
    pub async fn commit(&self, trade: &Trade) -> Result<i64> {
        if trade.id == 0 {
            self.insert(trade).await
        } else {
            self.update(trade).await?;
            Ok(trade.id)
        }
    }

    /// Insert a new trade
    async fn insert(&self, trade: &Trade) -> Result<i64> {
        debug!("Inserting new trade for {}", trade.pair);

        let result = sqlx::query(
            r#"
            INSERT INTO trades (
                pair, is_open, open_rate, open_rate_requested, close_rate,
                close_rate_requested, stake_amount, amount, open_timestamp,
                close_timestamp, open_fee, close_fee, close_profit, close_profit_abs,
                profit_ratio, stop_loss, stop_loss_pct, initial_stop_loss,
                initial_stop_loss_pct, stop_loss_last_update, trailing_stop, trailing_stop_positive,
                trailing_stop_positive_offset, min_rate, max_rate, exit_reason,
                entry_tag, strategy, timeframe, exchange, interest_rate, liquidity,
                funding_fees, open_order_id, closing_order_id, fee_open, fee_close,
                fee_open_cost, fee_close_cost, fee_open_currency, fee_close_currency,
                nr_of_successful_entries, nr_of_successful_exits, canceled_exit_order_count,
                is_short, trading_mode, margin_mode, liquidation_price, funding_fee, leverage,
                stoploss_on_exchange, stoploss_on_exchange_price, stoploss_on_exchange_id,
                realized_profit, realized_stake,
                orders, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                      ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28,
                      ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39, ?40, ?41,
                      ?42, ?43, ?44, ?45, ?46, ?47, ?48, ?49, ?50, ?51, ?52, ?53, ?54, ?55)
            "#
        )
        .bind(&trade.pair)
        .bind(trade.is_open)
        .bind(decimal_to_string(trade.open_rate))
        .bind(opt_decimal_to_string(trade.open_rate_requested))
        .bind(opt_decimal_to_string(trade.close_rate))
        .bind(opt_decimal_to_string(trade.close_rate_requested))
        .bind(decimal_to_string(trade.stake_amount))
        .bind(opt_decimal_to_string(trade.amount))
        .bind(trade.open_timestamp)
        .bind(trade.close_timestamp)
        .bind(opt_decimal_to_string(trade.open_fee))
        .bind(opt_decimal_to_string(trade.close_fee))
        .bind(opt_decimal_to_string(trade.close_profit))
        .bind(opt_decimal_to_string(trade.close_profit_abs))
        .bind(opt_decimal_to_string(trade.profit_ratio))
        .bind(opt_decimal_to_string(trade.stop_loss))
        .bind(opt_decimal_to_string(trade.stop_loss_pct))
        .bind(opt_decimal_to_string(trade.initial_stop_loss))
        .bind(opt_decimal_to_string(trade.initial_stop_loss_pct))
        .bind(opt_datetime_to_string(trade.stop_loss_last_update))
        .bind(trade.trailing_stop)
        .bind(opt_decimal_to_string(trade.trailing_stop_positive))
        .bind(opt_decimal_to_string(trade.trailing_stop_positive_offset))
        .bind(opt_decimal_to_string(trade.min_rate))
        .bind(opt_decimal_to_string(trade.max_rate))
        .bind(&trade.exit_reason)
        .bind(&trade.entry_tag)
        .bind(&trade.strategy)
        .bind(&trade.timeframe)
        .bind(&trade.exchange)
        .bind(opt_decimal_to_string(trade.interest_rate))
        .bind(opt_decimal_to_string(trade.liquidity))
        .bind(opt_decimal_to_string(trade.funding_fees))
        .bind(&trade.open_order_id)
        .bind(&trade.closing_order_id)
        .bind(opt_decimal_to_string(trade.fee_open))
        .bind(opt_decimal_to_string(trade.fee_close))
        .bind(opt_decimal_to_string(trade.fee_open_cost))
        .bind(opt_decimal_to_string(trade.fee_close_cost))
        .bind(&trade.fee_open_currency)
        .bind(&trade.fee_close_currency)
        .bind(trade.nr_of_successful_entries)
        .bind(trade.nr_of_successful_exits)
        .bind(trade.canceled_exit_order_count)
        .bind(trade.is_short)
        .bind(&trade.trading_mode)
        .bind(&trade.margin_mode)
        .bind(opt_decimal_to_string(trade.liquidation_price))
        .bind(opt_datetime_to_string(trade.funding_fee))
        .bind(decimal_to_string(trade.leverage))
        .bind(trade.stoploss_on_exchange)
        .bind(opt_decimal_to_string(trade.stoploss_on_exchange_price))
        .bind(&trade.stoploss_on_exchange_id)
        .bind(opt_decimal_to_string(trade.realized_profit))
        .bind(opt_decimal_to_string(trade.realized_stake))
        .bind(&trade.orders)
        .bind(trade.created_at)
        .bind(trade.updated_at)
        .execute(&self.pool)
        .await
        .map_err(ZuoyouError::Database)?;

        info!("Trade inserted with id: {}", result.last_insert_rowid());
        Ok(result.last_insert_rowid())
    }

    /// Update an existing trade
    async fn update(&self, trade: &Trade) -> Result<()> {
        debug!("Updating trade {}", trade.id);

        sqlx::query(
            r#"
            UPDATE trades SET
                pair = ?1, is_open = ?2, open_rate = ?3, open_rate_requested = ?4,
                close_rate = ?5, close_rate_requested = ?6, stake_amount = ?7,
                amount = ?8, open_timestamp = ?9, close_timestamp = ?10, open_fee = ?11,
                close_fee = ?12, close_profit = ?13, close_profit_abs = ?14, profit_ratio = ?15,
                stop_loss = ?16, stop_loss_pct = ?17, initial_stop_loss = ?18,
                initial_stop_loss_pct = ?19, stop_loss_last_update = ?20,
                trailing_stop = ?21, trailing_stop_positive = ?22,
                trailing_stop_positive_offset = ?23, min_rate = ?24, max_rate = ?25,
                exit_reason = ?26, entry_tag = ?27, strategy = ?28, timeframe = ?29,
                exchange = ?30, interest_rate = ?31, liquidity = ?32, funding_fees = ?33,
                open_order_id = ?34, closing_order_id = ?35, fee_open = ?36, fee_close = ?37,
                fee_open_cost = ?38, fee_close_cost = ?39, fee_open_currency = ?40,
                fee_close_currency = ?41, nr_of_successful_entries = ?42,
                nr_of_successful_exits = ?43, canceled_exit_order_count = ?44,
                is_short = ?45, trading_mode = ?46, margin_mode = ?47,
                liquidation_price = ?48, funding_fee = ?49, leverage = ?50,
                stoploss_on_exchange = ?51, stoploss_on_exchange_price = ?52,
                stoploss_on_exchange_id = ?53, realized_profit = ?54, realized_stake = ?55,
                orders = ?56, updated_at = ?57
            WHERE id = ?58
            "#
        )
        .bind(&trade.pair)
        .bind(trade.is_open)
        .bind(decimal_to_string(trade.open_rate))
        .bind(opt_decimal_to_string(trade.open_rate_requested))
        .bind(opt_decimal_to_string(trade.close_rate))
        .bind(opt_decimal_to_string(trade.close_rate_requested))
        .bind(decimal_to_string(trade.stake_amount))
        .bind(opt_decimal_to_string(trade.amount))
        .bind(trade.open_timestamp)
        .bind(trade.close_timestamp)
        .bind(opt_decimal_to_string(trade.open_fee))
        .bind(opt_decimal_to_string(trade.close_fee))
        .bind(opt_decimal_to_string(trade.close_profit))
        .bind(opt_decimal_to_string(trade.close_profit_abs))
        .bind(opt_decimal_to_string(trade.profit_ratio))
        .bind(opt_decimal_to_string(trade.stop_loss))
        .bind(opt_decimal_to_string(trade.stop_loss_pct))
        .bind(opt_decimal_to_string(trade.initial_stop_loss))
        .bind(opt_decimal_to_string(trade.initial_stop_loss_pct))
        .bind(opt_datetime_to_string(trade.stop_loss_last_update))
        .bind(trade.trailing_stop)
        .bind(opt_decimal_to_string(trade.trailing_stop_positive))
        .bind(opt_decimal_to_string(trade.trailing_stop_positive_offset))
        .bind(opt_decimal_to_string(trade.min_rate))
        .bind(opt_decimal_to_string(trade.max_rate))
        .bind(&trade.exit_reason)
        .bind(&trade.entry_tag)
        .bind(&trade.strategy)
        .bind(&trade.timeframe)
        .bind(&trade.exchange)
        .bind(opt_decimal_to_string(trade.interest_rate))
        .bind(opt_decimal_to_string(trade.liquidity))
        .bind(opt_decimal_to_string(trade.funding_fees))
        .bind(&trade.open_order_id)
        .bind(&trade.closing_order_id)
        .bind(opt_decimal_to_string(trade.fee_open))
        .bind(opt_decimal_to_string(trade.fee_close))
        .bind(opt_decimal_to_string(trade.fee_open_cost))
        .bind(opt_decimal_to_string(trade.fee_close_cost))
        .bind(&trade.fee_open_currency)
        .bind(&trade.fee_close_currency)
        .bind(trade.nr_of_successful_entries)
        .bind(trade.nr_of_successful_exits)
        .bind(trade.canceled_exit_order_count)
        .bind(trade.is_short)
        .bind(&trade.trading_mode)
        .bind(&trade.margin_mode)
        .bind(opt_decimal_to_string(trade.liquidation_price))
        .bind(opt_datetime_to_string(trade.funding_fee))
        .bind(decimal_to_string(trade.leverage))
        .bind(trade.stoploss_on_exchange)
        .bind(opt_decimal_to_string(trade.stoploss_on_exchange_price))
        .bind(&trade.stoploss_on_exchange_id)
        .bind(opt_decimal_to_string(trade.realized_profit))
        .bind(opt_decimal_to_string(trade.realized_stake))
        .bind(&trade.orders)
        .bind(trade.updated_at)
        .bind(trade.id)
        .execute(&self.pool)
        .await
        .map_err(ZuoyouError::Database)?;

        Ok(())
    }

    /// Get all open trades
    pub async fn get_open_trades(&self) -> Result<Vec<Trade>> {
        let rows = sqlx::query(
            "SELECT * FROM trades WHERE is_open = 1 ORDER BY open_timestamp DESC"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(ZuoyouError::Database)?;

        let mut trades = Vec::new();
        for row in rows {
            trades.push(self.row_to_trade(&row)?);
        }
        Ok(trades)
    }

    /// Get trade by id
    pub async fn get_trade(&self, id: i64) -> Result<Option<Trade>> {
        let row = sqlx::query("SELECT * FROM trades WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(ZuoyouError::Database)?;

        match row {
            Some(r) => Ok(Some(self.row_to_trade(&r)?)),
            None => Ok(None),
        }
    }

    /// Delete a trade
    pub async fn delete_trade(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM trades WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(ZuoyouError::Database)?;

        info!("Trade {} deleted", id);
        Ok(())
    }

    /// Get all trades
    pub async fn get_all_trades(&self) -> Result<Vec<Trade>> {
        let rows = sqlx::query("SELECT * FROM trades ORDER BY open_timestamp DESC")
            .fetch_all(&self.pool)
            .await
            .map_err(ZuoyouError::Database)?;

        let mut trades = Vec::new();
        for row in rows {
            trades.push(self.row_to_trade(&row)?);
        }
        Ok(trades)
    }

    /// Convert database row to Trade
    fn row_to_trade(&self, row: &sqlx::sqlite::SqliteRow) -> Result<Trade> {
        use sqlx::Row;

        Ok(Trade {
            id: row.try_get("id").unwrap_or(0),
            pair: row.try_get("pair").unwrap_or_default(),
            is_open: row.try_get("is_open").unwrap_or(false),
            open_rate: parse_decimal(row.try_get::<String, _>("open_rate").ok()),
            open_rate_requested: parse_opt_decimal(row.try_get::<String, _>("open_rate_requested").ok()),
            close_rate: parse_opt_decimal(row.try_get::<String, _>("close_rate").ok()),
            close_rate_requested: parse_opt_decimal(row.try_get::<String, _>("close_rate_requested").ok()),
            stake_amount: parse_decimal(row.try_get::<String, _>("stake_amount").ok()),
            amount: parse_opt_decimal(row.try_get::<String, _>("amount").ok()),
            open_timestamp: row.try_get("open_timestamp").unwrap_or(chrono::Utc::now()),
            close_timestamp: row.try_get("close_timestamp").ok(),
            open_fee: parse_opt_decimal(row.try_get::<String, _>("open_fee").ok()),
            close_fee: parse_opt_decimal(row.try_get::<String, _>("close_fee").ok()),
            close_profit: parse_opt_decimal(row.try_get::<String, _>("close_profit").ok()),
            close_profit_abs: parse_opt_decimal(row.try_get::<String, _>("close_profit_abs").ok()),
            profit_ratio: parse_opt_decimal(row.try_get::<String, _>("profit_ratio").ok()),
            stop_loss: parse_opt_decimal(row.try_get::<String, _>("stop_loss").ok()),
            stop_loss_pct: parse_opt_decimal(row.try_get::<String, _>("stop_loss_pct").ok()),
            initial_stop_loss: parse_opt_decimal(row.try_get::<String, _>("initial_stop_loss").ok()),
            initial_stop_loss_pct: parse_opt_decimal(row.try_get::<String, _>("initial_stop_loss_pct").ok()),
            stop_loss_last_update: parse_opt_datetime(row.try_get::<String, _>("stop_loss_last_update").ok()),
            trailing_stop: row.try_get("trailing_stop").unwrap_or(false),
            trailing_stop_positive: parse_opt_decimal(row.try_get::<String, _>("trailing_stop_positive").ok()),
            trailing_stop_positive_offset: parse_opt_decimal(row.try_get::<String, _>("trailing_stop_positive_offset").ok()),
            min_rate: parse_opt_decimal(row.try_get::<String, _>("min_rate").ok()),
            max_rate: parse_opt_decimal(row.try_get::<String, _>("max_rate").ok()),
            exit_reason: row.try_get("exit_reason").ok(),
            entry_tag: row.try_get("entry_tag").ok(),
            strategy: row.try_get("strategy").ok(),
            timeframe: row.try_get("timeframe").ok(),
            exchange: row.try_get("exchange").ok(),
            interest_rate: parse_opt_decimal(row.try_get::<String, _>("interest_rate").ok()),
            liquidity: parse_opt_decimal(row.try_get::<String, _>("liquidity").ok()),
            funding_fees: parse_opt_decimal(row.try_get::<String, _>("funding_fees").ok()),
            open_order_id: row.try_get("open_order_id").ok(),
            closing_order_id: row.try_get("closing_order_id").ok(),
            fee_open: parse_opt_decimal(row.try_get::<String, _>("fee_open").ok()),
            fee_close: parse_opt_decimal(row.try_get::<String, _>("fee_close").ok()),
            fee_open_cost: parse_opt_decimal(row.try_get::<String, _>("fee_open_cost").ok()),
            fee_close_cost: parse_opt_decimal(row.try_get::<String, _>("fee_close_cost").ok()),
            fee_open_currency: row.try_get("fee_open_currency").ok(),
            fee_close_currency: row.try_get("fee_close_currency").ok(),
            nr_of_successful_entries: row.try_get("nr_of_successful_entries").unwrap_or(0),
            nr_of_successful_exits: row.try_get("nr_of_successful_exits").unwrap_or(0),
            canceled_exit_order_count: row.try_get("canceled_exit_order_count").unwrap_or(0),
            is_short: row.try_get("is_short").unwrap_or(false),
            trading_mode: row.try_get("trading_mode").ok(),
            margin_mode: row.try_get("margin_mode").ok(),
            liquidation_price: parse_opt_decimal(row.try_get::<String, _>("liquidation_price").ok()),
            funding_fee: parse_opt_datetime(row.try_get::<String, _>("funding_fee").ok()),
            leverage: parse_decimal(row.try_get::<String, _>("leverage").ok()),
            stoploss_on_exchange: row.try_get("stoploss_on_exchange").unwrap_or(false),
            stoploss_on_exchange_price: parse_opt_decimal(row.try_get::<String, _>("stoploss_on_exchange_price").ok()),
            stoploss_on_exchange_id: row.try_get("stoploss_on_exchange_id").ok(),
            realized_profit: parse_opt_decimal(row.try_get::<String, _>("realized_profit").ok()),
            realized_stake: parse_opt_decimal(row.try_get::<String, _>("realized_stake").ok()),
            orders: row.try_get("orders").ok(),
            created_at: row.try_get("created_at").unwrap_or(chrono::Utc::now()),
            updated_at: row.try_get("updated_at").unwrap_or(chrono::Utc::now()),
        })
    }
}

// Helper functions for Decimal conversion

fn decimal_to_string(d: Decimal) -> String {
    d.to_string()
}

fn opt_decimal_to_string(d: Option<Decimal>) -> Option<String> {
    d.map(|v| v.to_string())
}

fn parse_decimal(s: Option<String>) -> Decimal {
    match s {
        Some(s) => s.parse().unwrap_or(Decimal::ZERO),
        None => Decimal::ZERO,
    }
}

fn parse_opt_decimal(s: Option<String>) -> Option<Decimal> {
    match s {
        Some(s) => s.parse().ok(),
        None => None,
    }
}

// Helper functions for DateTime conversion

fn opt_datetime_to_string(d: Option<chrono::DateTime<chrono::Utc>>) -> Option<String> {
    d.map(|v| v.to_rfc3339())
}

fn parse_opt_datetime(s: Option<String>) -> Option<chrono::DateTime<chrono::Utc>> {
    match s {
        Some(s) => chrono::DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&chrono::Utc)),
        None => None,
    }
}
