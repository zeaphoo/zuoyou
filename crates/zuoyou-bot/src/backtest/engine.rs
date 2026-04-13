/// Backtest Engine
/// 
/// Core backtesting engine compatible with Freqtrade

use crate::backtest::result::{BacktestResult, TradeRecord, BacktestStats};
use crate::backtest::data::BacktestDataProvider;
use crate::backtest::execution::BacktestExecutionHandler;
use crate::config::Config;
use crate::errors::{Result, ZuoyouError};
use crate::exchange::OHLCV;
use crate::strategy::IStrategy;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::sync::Arc;
use tracing::{info, debug};

/// Backtest engine
#[allow(dead_code)]
pub struct BacktestEngine {
    config: Config,
    strategy: Arc<dyn IStrategy>,
    data_provider: BacktestDataProvider,
    execution_handler: BacktestExecutionHandler,
    start_date: DateTime<Utc>,
    end_date: DateTime<Utc>,
    stake_amount: Decimal,
    starting_capital: Decimal,
    fee: Decimal,
    open_trades: Vec<BacktestTrade>,
    closed_trades: Vec<BacktestTrade>,
    current_time: DateTime<Utc>,
    current_capital: Decimal,
}

/// Backtest trade state
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct BacktestTrade {
    pub pair: String,
    pub is_open: bool,
    pub open_rate: Decimal,
    pub close_rate: Option<Decimal>,
    pub amount: Decimal,
    pub open_date: DateTime<Utc>,
    pub close_date: Option<DateTime<Utc>>,
    pub stake_amount: Decimal,
    pub fee_open: Decimal,
    pub fee_close: Option<Decimal>,
    pub exit_reason: Option<String>,
    pub is_short: bool,
}

impl BacktestEngine {
    /// Create new backtest engine
    pub fn new(
        config: Config,
        strategy: Arc<dyn IStrategy>,
        data_provider: BacktestDataProvider,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> Self {
        let stake_amount = if config.stake_amount == "unlimited" {
            Decimal::ZERO
        } else {
            config.stake_amount.parse::<f64>()
                .ok()
                .and_then(Decimal::from_f64_retain)
                .unwrap_or(Decimal::ZERO)
        };
        
        let starting_capital = Decimal::from_f64_retain(config.dry_run_wallet)
            .unwrap_or(Decimal::ZERO);
        
        let fee = Decimal::from_f64_retain(
            config.fee.unwrap_or(0.001)
        ).unwrap_or(Decimal::new(1, 3));
        
        Self {
            config,
            strategy,
            data_provider,
            execution_handler: BacktestExecutionHandler::new(),
            start_date,
            end_date,
            stake_amount,
            starting_capital,
            fee,
            open_trades: Vec::new(),
            closed_trades: Vec::new(),
            current_time: start_date,
            current_capital: starting_capital,
        }
    }
    
    /// Run backtest
    pub async fn run(&mut self) -> Result<BacktestResult> {
        info!("Starting backtest from {} to {}", self.start_date, self.end_date);
        
        // Load data for all pairs
        let pairs = self.config.exchange.pair_whitelist.clone();
        let timeframe = self.strategy.timeframe().to_string();
        
        for pair in &pairs {
            self.data_provider.load_data(
                pair,
                &timeframe,
                self.start_date,
                self.end_date,
            ).await?;
        }
        
        // Get all timestamps
        let timestamps = self.data_provider.get_all_timestamps(&timeframe).await?;
        
        if timestamps.is_empty() {
            return Err(ZuoyouError::Backtest(
                "No data available for backtest".to_string()
            ));
        }
        
        info!("Processing {} candles", timestamps.len());
        
        // Process each candle
        for timestamp in &timestamps {
            self.current_time = *timestamp;
            self.process_candle(timestamp).await?;
        }
        
        // Close any remaining open trades
        self.close_all_trades().await?;
        
        // Generate results
        let result = self.generate_result()?;
        
        info!("Backtest completed");
        Ok(result)
    }
    
    /// Process a single candle
    async fn process_candle(&mut self, timestamp: &DateTime<Utc>) -> Result<()> {
        // Check for trade exits
        self.check_exits(timestamp).await?;
        
        // Check for trade entries
        self.check_entries(timestamp).await?;
        
        Ok(())
    }
    
    /// Check for trade exits
    async fn check_exits(&mut self, timestamp: &DateTime<Utc>) -> Result<()> {
        let mut trades_to_close = Vec::new();
        
        for (idx, trade) in self.open_trades.iter().enumerate() {
            if let Some(candle) = self.data_provider.get_candle(
                &trade.pair, 
                timestamp
            ).await? {
                // Check stoploss
                if self.check_stoploss(trade, &candle) {
                    trades_to_close.push((idx, candle.close, "stoploss".to_string()));
                    continue;
                }
                
                // Check ROI
                if self.check_roi(trade, &candle) {
                    trades_to_close.push((idx, candle.close, "roi".to_string()));
                    continue;
                }
                
                // Check trailing stop
                if self.check_trailing_stop(trade, &candle) {
                    trades_to_close.push((idx, candle.close, "trailing_stop".to_string()));
                    continue;
                }
                
                // Check exit signal from strategy
                if self.check_exit_signal(trade, &candle).await? {
                    trades_to_close.push((idx, candle.close, "exit_signal".to_string()));
                }
            }
        }
        
        // Close trades in reverse order to maintain indices
        for (idx, close_rate, reason) in trades_to_close.into_iter().rev() {
            self.close_trade(idx, close_rate, reason).await?;
        }
        
        Ok(())
    }
    
    /// Check for trade entries
    async fn check_entries(&mut self, timestamp: &DateTime<Utc>) -> Result<()> {
        // Check if we can open more trades
        let max_open_trades = if self.config.max_open_trades < 0 {
            usize::MAX
        } else {
            self.config.max_open_trades as usize
        };
        if self.open_trades.len() >= max_open_trades {
            return Ok(());
        }
        
        // Check available capital
        if self.current_capital < self.stake_amount {
            return Ok(());
        }
        
        for pair in &self.config.exchange.pair_whitelist.clone() {
            // Skip if already have trade for this pair
            if self.open_trades.iter().any(|t| t.pair == *pair) {
                continue;
            }
            
            if let Some(candle) = self.data_provider.get_candle(pair, timestamp).await? {
                if self.check_entry_signal(pair, &candle).await? {
                    self.open_trade(pair, candle.close, *timestamp).await?;
                    
                    // Check if we've reached max trades
                    if self.open_trades.len() >= max_open_trades {
                        break;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Check stoploss
    fn check_stoploss(&self, trade: &BacktestTrade, candle: &OHLCV) -> bool {
        let stoploss_pct = Decimal::from_f64_retain(self.strategy.stoploss())
            .unwrap_or(Decimal::new(-10, 2));
        
        let stop_price = if trade.is_short {
            trade.open_rate * (Decimal::ONE - stoploss_pct)
        } else {
            trade.open_rate * (Decimal::ONE + stoploss_pct)
        };
        
        if trade.is_short {
            candle.high >= stop_price
        } else {
            candle.low <= stop_price
        }
    }
    
    /// Check ROI
    fn check_roi(&self, trade: &BacktestTrade, candle: &OHLCV) -> bool {
        let current_profit = self.calculate_profit_ratio(trade, candle.close);
        let minimal_roi = self.strategy.minimal_roi();
        
        // Get elapsed time in minutes
        let elapsed = (self.current_time - trade.open_date).num_minutes();
        
        // Check each ROI threshold
        for (minutes, target) in minimal_roi.iter() {
            let threshold_minutes: i64 = minutes.parse().unwrap_or(0);
            if elapsed >= threshold_minutes && current_profit >= *target {
                return true;
            }
        }
        
        false
    }
    
    /// Check trailing stop
    fn check_trailing_stop(&self, trade: &BacktestTrade, candle: &OHLCV) -> bool {
        if !self.strategy.trailing_stop() {
            return false;
        }
        
        let current_profit = self.calculate_profit_ratio(trade, candle.close);
        
        // Check if trailing stop positive is set and profit is positive
        if let Some(trailing_positive) = self.strategy.trailing_stop_positive() {
            if current_profit > trailing_positive {
                // Would need to track highest profit to implement proper trailing stop
                // For now, simplified version
                return false;
            }
        }
        
        false
    }
    
    /// Check exit signal from strategy
    async fn check_exit_signal(&self, _trade: &BacktestTrade, _candle: &OHLCV) -> Result<bool> {
        // In a real implementation, this would call the strategy's exit signal
        // For now, simplified
        Ok(false)
    }
    
    /// Check entry signal from strategy
    async fn check_entry_signal(&self, _pair: &str, _candle: &OHLCV) -> Result<bool> {
        // In a real implementation, this would call the strategy's entry signal
        // For now, simplified
        Ok(false)
    }
    
    /// Open a trade
    async fn open_trade(&mut self, pair: &str, rate: Decimal, timestamp: DateTime<Utc>) -> Result<()> {
        let amount = self.stake_amount / rate;
        let fee_open = self.stake_amount * self.fee;
        
        let trade = BacktestTrade {
            pair: pair.to_string(),
            is_open: true,
            open_rate: rate,
            close_rate: None,
            amount,
            open_date: timestamp,
            close_date: None,
            stake_amount: self.stake_amount,
            fee_open,
            fee_close: None,
            exit_reason: None,
            is_short: false,
        };
        
        self.current_capital -= self.stake_amount + fee_open;
        self.open_trades.push(trade);
        
        debug!("Opened trade for {} at {}", pair, rate);
        Ok(())
    }
    
    /// Close a trade
    async fn close_trade(&mut self, idx: usize, rate: Decimal, reason: String) -> Result<()> {
        let mut trade = self.open_trades.remove(idx);
        
        trade.is_open = false;
        trade.close_rate = Some(rate);
        trade.close_date = Some(self.current_time);
        trade.exit_reason = Some(reason);
        
        let proceeds = trade.amount * rate;
        let fee_close = proceeds * self.fee;
        trade.fee_close = Some(fee_close);
        
        self.current_capital += proceeds - fee_close;
        
        debug!("Closed trade for {} at {} (reason: {})", 
               trade.pair, rate, trade.exit_reason.as_ref().unwrap());
        
        self.closed_trades.push(trade);
        Ok(())
    }
    
    /// Close all remaining open trades
    async fn close_all_trades(&mut self) -> Result<()> {
        let pairs: Vec<String> = self.open_trades.iter().map(|t| t.pair.clone()).collect();
        
        for pair in pairs {
            if let Some(idx) = self.open_trades.iter().position(|t| t.pair == pair) {
                // Get last candle for this pair
                if let Some(candle) = self.data_provider.get_last_candle(&pair).await? {
                    self.close_trade(idx, candle.close, "end_of_backtest".to_string()).await?;
                }
            }
        }
        
        Ok(())
    }
    
    /// Calculate profit ratio
    fn calculate_profit_ratio(&self, trade: &BacktestTrade, current_rate: Decimal) -> f64 {
        let ratio = if trade.is_short {
            (trade.open_rate - current_rate) / trade.open_rate
        } else {
            (current_rate - trade.open_rate) / trade.open_rate
        };
        ratio.try_into().unwrap_or(0.0)
    }
    
    /// Generate backtest result
    fn generate_result(&self) -> Result<BacktestResult> {
        let trade_records: Vec<TradeRecord> = self.closed_trades.iter().map(|t| {
            let close_rate = t.close_rate.unwrap_or(Decimal::ZERO);
            let profit_ratio = self.calculate_profit_ratio(t, close_rate);
            let profit_abs = t.stake_amount * Decimal::try_from(profit_ratio).unwrap_or(Decimal::ZERO);
            
            TradeRecord {
                pair: t.pair.clone(),
                open_date: t.open_date,
                close_date: t.close_date.unwrap_or(self.current_time),
                open_rate: t.open_rate,
                close_rate,
                amount: t.amount,
                profit_ratio,
                profit_abs: profit_abs.try_into().unwrap_or(0.0),
                exit_reason: t.exit_reason.clone().unwrap_or_default(),
            }
        }).collect();
        
        let starting_capital: f64 = self.starting_capital.try_into().unwrap_or(0.0);
        let stats = BacktestStats::calculate(&trade_records, starting_capital);
        
        Ok(BacktestResult {
            trades: trade_records,
            stats,
            start_date: self.start_date,
            end_date: self.end_date,
            starting_capital: starting_capital,
            final_capital: self.current_capital.try_into().unwrap_or(0.0),
        })
    }
}
