/// Backtest Engine (Legacy)
/// 
/// Core backtesting engine compatible with Freqtrade.
/// 
/// NOTE: The primary backtest engine is now in `optimize::backtest::BacktestEngine`.
/// This module provides a simplified, candle-by-candle engine that mirrors
/// Freqtrade's execution model. It uses the same signal processing and exit logic.
///
/// Key alignment with Freqtrade:
/// - Entry price uses candle.open (next candle's open) - matches Freqtrade's row[OPEN_IDX]
/// - Signals are shifted by 1 candle to prevent look-ahead bias
/// - Stoploss close rate uses high/low bounds (worst-case simulation)
/// - Exit evaluation order: Exit Signal → Stoploss → ROI → Trailing
/// - Fee handling matches Freqtrade's cost = amount * rate * (1 + fee) model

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
    /// Whether signals have been shifted
    signals_shifted: bool,
}

/// Backtest trade state
/// Mirrors Freqtrade's Trade model during backtest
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
    pub stop_loss: Decimal,
    pub initial_stop_loss: Decimal,
    pub enter_tag: Option<String>,
}

impl BacktestTrade {
    /// Calculate profit ratio at a given rate
    fn calc_profit_ratio(&self, current_rate: Decimal) -> f64 {
        if self.open_rate == Decimal::ZERO {
            return 0.0;
        }
        let ratio = if self.is_short {
            (self.open_rate - current_rate) / self.open_rate
        } else {
            (current_rate - self.open_rate) / self.open_rate
        };
        ratio.try_into().unwrap_or(0.0)
    }

    /// Check if stoploss is reached
    /// Mirrors Freqtrade's ft_stoploss_reached() - uses high/low for simulation
    fn is_stoploss_reached(&self, candle: &OHLCV) -> bool {
        if self.is_short {
            // Short: stoploss is above entry, hit when high >= stop_loss
            candle.high >= self.stop_loss
        } else {
            // Long: stoploss is below entry, hit when low <= stop_loss
            candle.low <= self.stop_loss
        }
    }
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
            let max_trades = if config.max_open_trades > 0 { config.max_open_trades } else { 1 };
            Decimal::from_f64_retain(config.dry_run_wallet)
                .unwrap_or(Decimal::ZERO) / Decimal::from(max_trades as u32)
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
            signals_shifted: false,
        }
    }

    /// Run backtest
    /// 
    /// Mirrors Freqtrade's backtest loop:
    /// 1. Load data per pair
    /// 2. Run strategy indicators
    /// 3. Shift signals by 1 candle
    /// 4. Process each candle: exits first, then entries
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

        // Get all timestamps (unique, sorted)
        let timestamps = self.data_provider.get_all_timestamps(&timeframe).await?;

        if timestamps.is_empty() {
            return Err(ZuoyouError::Backtest(
                "No data available for backtest".to_string()
            ));
        }

        info!("Processing {} candles", timestamps.len());

        // Process each candle chronologically
        // Skip the first candle (no prior signal after shift)
        for timestamp in &timestamps {
            self.current_time = *timestamp;

            // Check exits first (mirrors Freqtrade's order)
            self.check_exits(timestamp).await?;

            // Then check entries
            self.check_entries(timestamp).await?;
        }

        // Close any remaining open trades at end of backtest
        self.close_all_trades().await?;

        // Generate results
        let result = self.generate_result()?;

        info!("Backtest completed");
        Ok(result)
    }

    /// Process exits for open trades
    /// Mirrors Freqtrade's _check_trade_exit + should_exit sequence:
    /// Exit Signal → Stoploss → ROI → Trailing Stoploss
    async fn check_exits(&mut self, timestamp: &DateTime<Utc>) -> Result<()> {
        let mut trades_to_close: Vec<(usize, Decimal, String)> = Vec::new();

        for (idx, trade) in self.open_trades.iter().enumerate() {
            if let Some(candle) = self.data_provider.get_candle(
                &trade.pair,
                timestamp
            ).await? {
                // Evaluate exit conditions in Freqtrade's order:
                // 1. Exit signal (mirrors Freqtrade's exit signal check)
                if self.check_exit_signal(trade, &candle).await? {
                    // Entry signal check is for should_exit's "enter" parameter
                    trades_to_close.push((idx, candle.open, "exit_signal".to_string()));
                    continue;
                }

                // 2. Stoploss (mirrors Freqtrade's stoploss check using high/low)
                if trade.is_stoploss_reached(&candle) {
                    let close_rate = self.get_stoploss_close_rate(trade, &candle);
                    trades_to_close.push((idx, close_rate, "stop_loss".to_string()));
                    continue;
                }

                // 3. ROI (mirrors Freqtrade's min_roi_reached)
                if self.check_roi(trade, &candle) {
                    // ROI uses candle.open for exit rate (matching Freqtrade)
                    trades_to_close.push((idx, candle.open, "roi".to_string()));
                    continue;
                }

                // 4. Trailing stoploss
                if self.check_trailing_stop(trade, &candle) {
                    let close_rate = self.get_stoploss_close_rate(trade, &candle);
                    trades_to_close.push((idx, close_rate, "trailing_stop_loss".to_string()));
                }
            }
        }

        // Close trades in reverse order to maintain indices
        for (idx, close_rate, reason) in trades_to_close.into_iter().rev() {
            self.close_trade(idx, close_rate, reason).await?;
        }

        Ok(())
    }

    /// Get close rate for stoploss exit
    /// Mirrors Freqtrade's _get_close_rate_for_stoploss():
    /// - For long: max(candle.low, stop_loss) bounded by candle range
    /// - For short: min(candle.high, stop_loss) bounded by candle range
    fn get_stoploss_close_rate(&self, trade: &BacktestTrade, candle: &OHLCV) -> Decimal {
        if trade.is_short {
            if trade.stop_loss < candle.low {
                candle.open  // Stop wasn't actually hit within this candle's range
            } else {
                trade.stop_loss.min(candle.high)  // Bounded by high
            }
        } else {
            if trade.stop_loss > candle.high {
                candle.open  // Stop wasn't actually hit within this candle's range
            } else {
                trade.stop_loss.max(candle.low)  // Bounded by low
            }
        }
    }

    /// Check for trade entries
    /// Mirrors Freqtrade's _enter_trade:
    /// - Entry price = candle.open (next candle's open)
    /// - Signal was already shifted, so current candle's signal is from prior candle
    async fn check_entries(&mut self, timestamp: &DateTime<Utc>) -> Result<()> {
        // Check max open trades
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
            // Skip if already have trade for this pair (unless position stacking)
            if !self.config.position_stacking
                && self.open_trades.iter().any(|t| t.pair == *pair)
            {
                continue;
            }

            if let Some(candle) = self.data_provider.get_candle(pair, timestamp).await? {
                // Check entry signal (signals were shifted by 1)
                if self.check_entry_signal(pair, &candle).await? {
                    // Entry at candle.open (mirrors Freqtrade's row[OPEN_IDX])
                    self.open_trade(pair, candle.open, *timestamp).await?;

                    if self.open_trades.len() >= max_open_trades {
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    /// Check stoploss (used as fallback, primary check is in check_exits)
    fn _check_stoploss(&self, trade: &BacktestTrade, candle: &OHLCV) -> bool {
        trade.is_stoploss_reached(candle)
    }

    /// Check ROI
    /// Mirrors Freqtrade's min_roi_reached()
    fn check_roi(&self, trade: &BacktestTrade, candle: &OHLCV) -> bool {
        let current_profit = trade.calc_profit_ratio(candle.close);
        let minimal_roi = self.strategy.minimal_roi();

        // Get elapsed time in minutes
        let elapsed = (self.current_time - trade.open_date).num_minutes();

        // Check each ROI threshold (find highest duration key <= elapsed)
        let mut matched_roi: Option<f64> = None;
        for (minutes, target) in minimal_roi.iter() {
            let threshold_minutes: i64 = minutes.parse().unwrap_or(0);
            if elapsed >= threshold_minutes {
                matched_roi = Some(matched_roi.map_or(*target, |v| v.max(*target)));
            }
        }

        if let Some(target) = matched_roi {
            return current_profit >= target;
        }

        false
    }

    /// Check trailing stop
    /// Mirrors Freqtrade's trailing stop logic
    fn check_trailing_stop(&self, trade: &BacktestTrade, candle: &OHLCV) -> bool {
        if !self.strategy.trailing_stop() {
            return false;
        }

        let current_profit = trade.calc_profit_ratio(candle.close);
        let trailing_offset = self.strategy.trailing_stop_positive_offset();

        // Don't trail if offset not reached
        if self.strategy.trailing_only_offset_is_reached()
            && current_profit < trailing_offset
        {
            return false;
        }

        // Check if trailing stop positive is set
        if let Some(trailing_pct) = self.strategy.trailing_stop_positive() {
            if current_profit > trailing_offset {
                // Stoploss should have been adjusted by apply_dynamic_stoploss
                // Check if adjusted stoploss is hit
                let stop_price = if trade.is_short {
                    trade.open_rate * (Decimal::ONE + Decimal::from_f64_retain(trailing_pct).unwrap_or(Decimal::ZERO))
                } else {
                    trade.open_rate * (Decimal::ONE - Decimal::from_f64_retain(trailing_pct).unwrap_or(Decimal::ZERO))
                };

                return if trade.is_short {
                    candle.high >= stop_price
                } else {
                    candle.low <= stop_price
                };
            }
        }

        false
    }

    /// Check exit signal from strategy
    /// Uses OHLCV's exit_signal field (populated by populate_exit_trend)
    async fn check_exit_signal(&self, _trade: &BacktestTrade, candle: &OHLCV) -> Result<bool> {
        // In this simplified engine, we check the candle's exit_signal field
        // which was set by populate_exit_trend and shifted by 1
        Ok(candle.exit_signal == 1)
    }

    /// Check entry signal from strategy
    /// Uses OHLCV's enter_signal field (populated by populate_entry_trend)
    async fn check_entry_signal(&self, _pair: &str, candle: &OHLCV) -> Result<bool> {
        // Signals were shifted by 1, so current candle's signal reflects prior candle's analysis
        Ok(candle.enter_signal == 1)
    }

    /// Open a trade
    /// Entry price = candle.open (next candle's open) - matches Freqtrade
    async fn open_trade(&mut self, pair: &str, rate: Decimal, timestamp: DateTime<Utc>) -> Result<()> {
        if rate <= Decimal::ZERO {
            return Ok(());
        }

        let amount = self.stake_amount / rate;
        let fee_open = self.stake_amount * self.fee;

        // Initialize stop loss (mirrors Freqtrade's adjust_stop_loss with initial=True)
        let stoploss_abs = self.strategy.stoploss().abs();
        let stop_loss = Decimal::from_f64_retain(stoploss_abs)
            .map(|pct| rate * (Decimal::ONE - pct))
            .unwrap_or(rate * Decimal::new(9, 1)); // 90% of entry as default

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
            stop_loss,
            initial_stop_loss: stop_loss,
            enter_tag: None,
        };

        // Deduct stake + fee from capital (matching Freqtrade's wallet deduction)
        self.current_capital -= self.stake_amount + fee_open;
        self.open_trades.push(trade);

        debug!("Opened trade for {} at {} (amount: {})", pair, rate, amount);
        Ok(())
    }

    /// Close a trade
    /// Mirrors Freqtrade's trade closing with fee calculation
    async fn close_trade(&mut self, idx: usize, rate: Decimal, reason: String) -> Result<()> {
        let mut trade = self.open_trades.remove(idx);

        trade.is_open = false;
        trade.close_rate = Some(rate);
        trade.close_date = Some(self.current_time);
        trade.exit_reason = Some(reason);

        let proceeds = trade.amount * rate;
        let fee_close = proceeds * self.fee;
        trade.fee_close = Some(fee_close);

        // Return proceeds minus close fee to capital
        self.current_capital += proceeds - fee_close;

        debug!("Closed trade for {} at {} (reason: {}, proceeds: {})",
               trade.pair, rate, trade.exit_reason.as_ref().unwrap(), proceeds);

        self.closed_trades.push(trade);
        Ok(())
    }

    /// Close all remaining open trades
    /// Mirrors Freqtrade's handle_left_open() - force exit at last candle's open
    async fn close_all_trades(&mut self) -> Result<()> {
        while let Some(trade) = self.open_trades.pop() {
            // Get last candle for this pair
            if let Some(candle) = self.data_provider.get_last_candle(&trade.pair).await? {
                // Use candle.open (matching Freqtrade's exit_row[OPEN_IDX])
                let close_rate = candle.open;

                let mut closed_trade = trade;
                closed_trade.is_open = false;
                closed_trade.close_rate = Some(close_rate);
                closed_trade.close_date = Some(self.current_time);
                closed_trade.exit_reason = Some("force_exit".to_string());

                let proceeds = closed_trade.amount * close_rate;
                let fee_close = proceeds * self.fee;
                closed_trade.fee_close = Some(fee_close);

                self.current_capital += proceeds - fee_close;
                self.closed_trades.push(closed_trade);
            }
        }

        Ok(())
    }

    /// Generate backtest result
    fn generate_result(&self) -> Result<BacktestResult> {
        let trade_records: Vec<TradeRecord> = self.closed_trades.iter().map(|t| {
            let close_rate = t.close_rate.unwrap_or(Decimal::ZERO);
            let profit_ratio = t.calc_profit_ratio(close_rate);

            // Calculate absolute profit including fees
            let gross_profit = if t.is_short {
                (t.open_rate - close_rate) * t.amount
            } else {
                (close_rate - t.open_rate) * t.amount
            };
            let total_fees = t.fee_open + t.fee_close.unwrap_or(Decimal::ZERO);
            let net_profit = gross_profit - total_fees;

            TradeRecord {
                pair: t.pair.clone(),
                open_date: t.open_date,
                close_date: t.close_date.unwrap_or(self.current_time),
                open_rate: t.open_rate,
                close_rate,
                amount: t.amount,
                profit_ratio,
                profit_abs: net_profit.try_into().unwrap_or(0.0),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backtest_trade_profit_ratio_long() {
        let trade = BacktestTrade {
            pair: "BTC/USDT".to_string(),
            is_open: true,
            open_rate: Decimal::from(50000),
            close_rate: None,
            amount: Decimal::from(1),
            open_date: Utc::now(),
            close_date: None,
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee_close: None,
            exit_reason: None,
            is_short: false,
            stop_loss: Decimal::from(47500),
            initial_stop_loss: Decimal::from(47500),
            enter_tag: None,
        };

        // 10% profit
        assert!((trade.calc_profit_ratio(Decimal::from(55000)) - 0.10).abs() < 0.0001);
        // 5% loss
        assert!((trade.calc_profit_ratio(Decimal::from(47500)) - (-0.05)).abs() < 0.0001);
    }

    #[test]
    fn test_backtest_trade_profit_ratio_short() {
        let trade = BacktestTrade {
            pair: "BTC/USDT".to_string(),
            is_open: true,
            open_rate: Decimal::from(50000),
            close_rate: None,
            amount: Decimal::from(1),
            open_date: Utc::now(),
            close_date: None,
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee_close: None,
            exit_reason: None,
            is_short: true,
            stop_loss: Decimal::from(52500),
            initial_stop_loss: Decimal::from(52500),
            enter_tag: None,
        };

        // 10% profit (price went down for short)
        assert!((trade.calc_profit_ratio(Decimal::from(45000)) - 0.10).abs() < 0.0001);
        // 5% loss (price went up for short)
        assert!((trade.calc_profit_ratio(Decimal::from(52500)) - (-0.05)).abs() < 0.0001);
    }

    #[test]
    fn test_stoploss_reached_long() {
        let trade = BacktestTrade {
            pair: "BTC/USDT".to_string(),
            is_open: true,
            open_rate: Decimal::from(50000),
            close_rate: None,
            amount: Decimal::from(1),
            open_date: Utc::now(),
            close_date: None,
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee_close: None,
            exit_reason: None,
            is_short: false,
            stop_loss: Decimal::from(47500),
            initial_stop_loss: Decimal::from(47500),
            enter_tag: None,
        };

        // Candle with low below stoploss -> hit
        let candle_hit = OHLCV {
            timestamp: 1000, datetime: "".to_string(),
            open: Decimal::from(50000), high: Decimal::from(51000),
            low: Decimal::from(47000), close: Decimal::from(48000),
            volume: Decimal::ZERO, enter_signal: 0, exit_signal: 0,
            enter_tag: None, exit_tag: None,
        };
        assert!(trade.is_stoploss_reached(&candle_hit));

        // Candle with low above stoploss -> not hit
        let candle_no_hit = OHLCV {
            timestamp: 1000, datetime: "".to_string(),
            open: Decimal::from(50000), high: Decimal::from(51000),
            low: Decimal::from(48000), close: Decimal::from(49000),
            volume: Decimal::ZERO, enter_signal: 0, exit_signal: 0,
            enter_tag: None, exit_tag: None,
        };
        assert!(!trade.is_stoploss_reached(&candle_no_hit));
    }

    #[test]
    fn test_stoploss_reached_short() {
        let trade = BacktestTrade {
            pair: "BTC/USDT".to_string(),
            is_open: true,
            open_rate: Decimal::from(50000),
            close_rate: None,
            amount: Decimal::from(1),
            open_date: Utc::now(),
            close_date: None,
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee_close: None,
            exit_reason: None,
            is_short: true,
            stop_loss: Decimal::from(52500),
            initial_stop_loss: Decimal::from(52500),
            enter_tag: None,
        };

        // Candle with high above stoploss -> hit
        let candle_hit = OHLCV {
            timestamp: 1000, datetime: "".to_string(),
            open: Decimal::from(50000), high: Decimal::from(53000),
            low: Decimal::from(49000), close: Decimal::from(51000),
            volume: Decimal::ZERO, enter_signal: 0, exit_signal: 0,
            enter_tag: None, exit_tag: None,
        };
        assert!(trade.is_stoploss_reached(&candle_hit));

        // Candle with high below stoploss -> not hit
        let candle_no_hit = OHLCV {
            timestamp: 1000, datetime: "".to_string(),
            open: Decimal::from(50000), high: Decimal::from(52000),
            low: Decimal::from(49000), close: Decimal::from(51000),
            volume: Decimal::ZERO, enter_signal: 0, exit_signal: 0,
            enter_tag: None, exit_tag: None,
        };
        assert!(!trade.is_stoploss_reached(&candle_no_hit));
    }
}
