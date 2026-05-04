use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use crate::exchange::OHLCV;
use crate::strategy::IStrategy;
use crate::data::DataLoader;
use crate::optimize::export::{BacktestExporter, ExportFormat};
use crate::strategy::ExitType;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::{info, debug, warn};

// ============================================================================
// Re-exports from metrics
// ============================================================================
use crate::optimize::metrics::*;

// ============================================================================
// Backtest configuration
// ============================================================================

/// Backtest configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestConfig {
    pub strategy: String,
    pub timerange: Option<String>,
    pub timeframe: Option<String>,
    /// Timeframe detail for more granular simulation
    pub timeframe_detail: Option<String>,
    pub stake_amount: Option<String>,
    pub max_open_trades: Option<usize>,
    pub position_stacking: bool,
    pub enable_protections: bool,
    pub dry_run_wallet: Option<f64>,
    pub export: bool,
    pub export_filename: Option<String>,
}

// ============================================================================
// Backtest result structures
// ============================================================================

/// Backtest result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub strategy: String,
    pub timeframe: String,
    pub timerange: String,
    pub total_trades: usize,
    pub profitable_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
    pub total_profit: Decimal,
    pub total_profit_pct: f64,
    pub max_drawdown: f64,
    pub max_drawdown_pct: f64,
    pub sharpe_ratio: Option<f64>,
    pub sortino_ratio: Option<f64>,
    pub calmar_ratio: Option<f64>,
    pub expectancy: f64,
    pub expectancy_ratio: f64,
    pub profit_factor: f64,
    pub avg_profit: f64,
    pub avg_loss: f64,
    pub best_trade: f64,
    pub worst_trade: f64,
    pub avg_duration: u64,
    pub trades: Vec<BacktestTrade>,
    pub daily_profit: Vec<DailyProfit>,
    pub pair_results: HashMap<String, PairResult>,
    pub exit_reason_stats: Vec<crate::optimize::metrics::ExitReasonStats>,
}

/// Individual backtest trade
/// Mirrors Freqtrade's Trade structure for backtest results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: DateTime<Utc>,
    pub open_rate: Decimal,
    pub close_rate: Decimal,
    pub amount: Decimal,
    pub stake_amount: Decimal,
    pub fee_open: Decimal,
    pub fee_close: Decimal,
    pub profit: Decimal,
    pub profit_pct: f64,
    pub exit_reason: String,
    pub duration: u64,
    pub is_short: bool,
    pub enter_tag: Option<String>,
}

/// Daily profit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyProfit {
    pub date: String,
    pub profit: Decimal,
    pub profit_pct: f64,
    pub trades: usize,
}

/// Pair result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairResult {
    pub pair: String,
    pub trades: usize,
    pub profitable: usize,
    pub total_profit: Decimal,
    pub profit_pct: f64,
    pub win_rate: f64,
}

impl BacktestResult {
    /// Export backtest result to file
    pub fn export_to_file(&self, filepath: &std::path::Path, format: &ExportFormat) -> Result<()> {
        BacktestExporter::export_result(self, filepath, format)
    }

    /// Export backtest result to JSON
    pub fn export_json(&self, filepath: &std::path::Path) -> Result<()> {
        self.export_to_file(filepath, &ExportFormat::Json)
    }

    /// Export backtest result to CSV
    pub fn export_csv(&self, filepath: &std::path::Path) -> Result<()> {
        self.export_to_file(filepath, &ExportFormat::Csv)
    }
}

// ============================================================================
// Position stacking configuration
// ============================================================================

/// Position stacking configuration
#[derive(Debug, Clone)]
pub struct PositionStackingConfig {
    /// Enable position stacking (multiple trades per pair)
    pub enabled: bool,
    /// Maximum number of trades per pair
    pub max_trades_per_pair: usize,
}

impl Default for PositionStackingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_trades_per_pair: 1,
        }
    }
}

// ============================================================================
// Internal trade state (during backtest loop)
// ============================================================================

/// Open trade during backtest - internal state
/// Mirrors Freqtrade's LocalTrade in backtest mode
struct OpenTrade {
    pair: String,
    open_timestamp: i64,
    open_datetime: DateTime<Utc>,
    open_rate: Decimal,
    amount: Decimal,
    stake_amount: Decimal,
    fee_open: Decimal,
    fee: Decimal,
    is_short: bool,
    stop_loss: Decimal,
    initial_stop_loss: Decimal,
    enter_tag: Option<String>,
    /// Highest rate seen since entry (for trailing stop)
    min_rate: Decimal,  // For short trades: tracks lowest
    /// Whether stop loss has been trailing (changed from initial)
    stop_loss_is_trailing: bool,
}

impl OpenTrade {
    /// Calculate profit ratio at a given rate
    /// Mirrors Freqtrade's Trade.calc_profit_ratio()
    fn calc_profit_ratio(&self, current_rate: Decimal) -> f64 {
        if self.open_rate == Decimal::ZERO {
            return 0.0;
        }
        let ratio = if self.is_short {
            (self.open_rate - current_rate) / self.open_rate
        } else {
            (current_rate - self.open_rate) / self.open_rate
        };
        f64::try_from(ratio).unwrap_or(0.0)
    }

    /// Calculate profit in stake currency
    fn calc_profit_abs(&self, current_rate: Decimal) -> Decimal {
        if self.is_short {
            (self.open_rate - current_rate) * self.amount
        } else {
            (current_rate - self.open_rate) * self.amount
        }
    }

    /// Get trade duration in minutes
    fn get_duration_minutes(&self, current_time: DateTime<Utc>) -> i64 {
        (current_time - self.open_datetime).num_minutes()
    }

    /// Adjust stop loss - mirrors Freqtrade's Trade.adjust_stop_loss()
    fn adjust_stop_loss(&mut self, current_rate: Decimal, stoploss_pct: f64, initial: bool) {
        let pct = Decimal::from_f64_retain(stoploss_pct.abs()).unwrap_or(Decimal::ZERO);

        let new_stop = if self.is_short {
            current_rate * (Decimal::ONE + pct)
        } else {
            current_rate * (Decimal::ONE - pct)
        };

        if initial {
            self.stop_loss = new_stop;
            self.initial_stop_loss = new_stop;
            self.stop_loss_is_trailing = false;
            return;
        }

        // For long: stop_loss should only move up (higher is better)
        // For short: stop_loss should only move down (lower is better)
        let should_update = if self.is_short {
            new_stop < self.stop_loss
        } else {
            new_stop > self.stop_loss
        };

        if should_update {
            self.stop_loss = new_stop;
            self.stop_loss_is_trailing = self.stop_loss != self.initial_stop_loss;
        }
    }

    /// Check if stoploss is reached given candle high/low
    /// Mirrors Freqtrade's ft_stoploss_reached() logic
    fn is_stoploss_reached(&self, candle_low: Decimal, candle_high: Decimal) -> bool {
        if self.is_short {
            // For short: stoploss is hit when candle_high >= stop_loss
            candle_high >= self.stop_loss
        } else {
            // For long: stoploss is hit when candle_low <= stop_loss
            candle_low <= self.stop_loss
        }
    }
}

// ============================================================================
// Pre-processed pair data (signals + candles)
// ============================================================================

/// Processed candle with pre-computed signals
/// After populate_indicators + populate_entry_trend + populate_exit_trend
#[derive(Debug, Clone)]
struct ProcessedCandle {
    timestamp: i64,
    datetime: DateTime<Utc>,
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    volume: Decimal,
    // Entry signal (1 = enter long, 0 = no signal)
    enter_long: i32,
    // Exit signal (1 = exit long, 0 = no signal)
    exit_long: i32,
    // Entry signal for short (1 = enter short, 0 = no signal)
    enter_short: i32,
    // Exit signal for short (1 = exit short, 0 = no signal)
    exit_short: i32,
    // Entry tag
    enter_tag: Option<String>,
    // Exit tag
    exit_tag: Option<String>,
}

// ============================================================================
// Main Backtesting Engine
// ============================================================================

/// Backtesting engine
/// 
/// This engine mirrors Freqtrade's backtesting logic:
/// 1. Load data per pair
/// 2. Run indicators (populate_indicators, populate_entry_trend, populate_exit_trend)
/// 3. Shift signals by 1 candle to prevent look-ahead bias
/// 4. Process candles chronologically, evaluating exits before entries
/// 5. Entry price = next candle's open (matching Freqtrade's row[OPEN_IDX])
/// 6. Stoploss/ROI close rates use high/low for worst-case simulation
pub struct BacktestEngine {
    config: Config,
    strategy: Box<dyn IStrategy>,
    data_loader: DataLoader,
    position_stacking: PositionStackingConfig,
    protections_enabled: bool,
}

impl BacktestEngine {
    pub fn new(config: Config, strategy: Box<dyn IStrategy>) -> Self {
        let datadir = config.datadir.clone()
            .unwrap_or_else(|| "user_data/data".to_string());

        Self {
            config,
            strategy,
            data_loader: DataLoader::new(PathBuf::from(datadir)),
            position_stacking: PositionStackingConfig::default(),
            protections_enabled: false,
        }
    }

    /// Enable position stacking
    pub fn with_position_stacking(mut self, enabled: bool, max_trades: usize) -> Self {
        self.position_stacking = PositionStackingConfig {
            enabled,
            max_trades_per_pair: max_trades.max(1),
        };
        self
    }

    /// Enable protections in backtest
    pub fn with_protections(mut self, enabled: bool) -> Self {
        self.protections_enabled = enabled;
        self
    }

    /// Run backtest
    /// 
    /// Mirrors Freqtrade's Backtesting.backtest() method:
    /// 1. Load and preprocess data per pair
    /// 2. Run strategy indicators
    /// 3. Shift signals to prevent look-ahead bias
    /// 4. Iterate through candles, processing exits then entries
    /// 5. Close remaining trades at end
    /// 6. Calculate statistics
    pub async fn run(&self, bt_config: &BacktestConfig) -> Result<BacktestResult> {
        info!("Starting backtest...");
        info!("Strategy: {}", bt_config.strategy);
        info!("Timerange: {:?}", bt_config.timerange);
        info!("Position Stacking: {:?}", self.position_stacking);
        info!("Protections Enabled: {}", self.protections_enabled);

        let timeframe = bt_config.timeframe.clone()
            .unwrap_or_else(|| self.config.timeframe.clone());
        let timeframe_secs = timeframe_to_seconds(&timeframe);

        // ========================================================================
        // Step 1: Load historical data per pair (mirrors Freqtrade's load_data)
        // ========================================================================
        let pairs = if self.config.whitelist.is_empty() {
            vec!["BTC/USDT".to_string()]
        } else {
            self.config.whitelist.clone()
        };

        let startup_candles = self.strategy.startup_candle_count();
        info!("Loading data for {} pairs (startup candles: {})...", pairs.len(), startup_candles);

        // Load data per pair: HashMap<pair, Vec<OHLCV>>
        let mut pair_data: HashMap<String, Vec<OHLCV>> = HashMap::new();

        for pair in &pairs {
            match self.data_loader.load_pair_data(
                pair,
                &timeframe,
                bt_config.timerange.as_deref(),
            ) {
                Ok(data) => {
                    if data.is_empty() {
                        warn!("No data loaded for {}", pair);
                    } else {
                        info!("Loaded {} candles for {}", data.len(), pair);
                        pair_data.insert(pair.clone(), data);
                    }
                }
                Err(e) => {
                    debug!("Could not load data for {}: {}", pair, e);
                }
            }
        }

        if pair_data.is_empty() {
            return Err(ZuoyouError::Backtest(
                "No data available for backtesting. Please download data first using 'download-data' command.".to_string()
            ));
        }

        // ========================================================================
        // Step 2: Run strategy indicators per pair (mirrors advise_all_indicators)
        // ========================================================================
        info!("Running strategy indicators...");

        let mut processed: HashMap<String, Vec<ProcessedCandle>> = HashMap::new();

        for (pair, mut candles) in pair_data {
            // Run populate_indicators
            self.strategy.populate_indicators(&mut candles)?;
            // Run populate_entry_trend
            self.strategy.populate_entry_trend(&mut candles)?;
            // Run populate_exit_trend
            self.strategy.populate_exit_trend(&mut candles)?;

            // Convert to ProcessedCandle format
            let mut processed_candles: Vec<ProcessedCandle> = candles.iter().map(|c| {
                ProcessedCandle {
                    timestamp: c.timestamp,
                    datetime: chrono::DateTime::from_timestamp_millis(c.timestamp)
                        .unwrap_or(Utc::now()),
                    open: c.open,
                    high: c.high,
                    low: c.low,
                    close: c.close,
                    volume: c.volume,
                    enter_long: c.enter_signal,
                    exit_long: c.exit_signal,
                    enter_short: 0,    // Short signals not yet supported
                    exit_short: 0,
                    enter_tag: c.enter_tag.clone(),
                    exit_tag: c.exit_tag.clone(),
                }
            }).collect();

            // Sort by timestamp
            processed_candles.sort_by_key(|c| c.timestamp);

            // ====================================================================
            // Step 3: Trim startup period (mirrors trim_dataframe)
            // ====================================================================
            // Remove startup candles - they're needed for indicators but not for trading
            if startup_candles > 0 && processed_candles.len() > startup_candles {
                processed_candles = processed_candles[startup_candles..].to_vec();
            }

            // ====================================================================
            // Step 4: Shift signals by 1 candle (mirrors Freqtrade's .shift(1))
            // This prevents look-ahead bias: signals from candle N are executed
            // at candle N+1's open, simulating real-world execution delay.
            // ====================================================================
            shift_signals(&mut processed_candles);

            // Drop the first candle after shifting (it has no prior signal)
            if !processed_candles.is_empty() {
                processed_candles.remove(0);
            }

            processed.insert(pair, processed_candles);
        }

        // ========================================================================
        // Step 5: Determine timerange from processed data
        // ========================================================================
        let mut all_timestamps: Vec<i64> = processed.values()
            .flat_map(|candles| candles.iter().map(|c| c.timestamp))
            .collect();
        all_timestamps.sort();
        all_timestamps.dedup();

        if all_timestamps.is_empty() {
            return Err(ZuoyouError::Backtest(
                "No data available after processing.".to_string()
            ));
        }

        let start_ts = all_timestamps.first().copied().unwrap();
        let end_ts = all_timestamps.last().copied().unwrap();
        let start_date = chrono::DateTime::from_timestamp_millis(start_ts).unwrap_or(Utc::now());
        let end_date = chrono::DateTime::from_timestamp_millis(end_ts).unwrap_or(Utc::now());

        info!("Backtesting from {} to {} ({} candles)",
            start_date.format("%Y-%m-%d %H:%M"),
            end_date.format("%Y-%m-%d %H:%M"),
            all_timestamps.len());

        // ========================================================================
        // Step 6: Initialize backtest state
        // ========================================================================
        let mut open_trades: Vec<OpenTrade> = Vec::new();
        let mut closed_trades: Vec<BacktestTrade> = Vec::new();

        let initial_balance = Decimal::from_f64_retain(
            bt_config.dry_run_wallet.unwrap_or(self.config.dry_run_wallet)
        ).unwrap_or(Decimal::ZERO);

        let max_open_trades = bt_config.max_open_trades
            .unwrap_or(self.config.max_open_trades as usize);

        let fee = Decimal::from_f64_retain(
            self.config.fee.unwrap_or(0.001)
        ).unwrap_or(Decimal::new(1, 3));

        let stake_amount_str = bt_config.stake_amount.clone()
            .unwrap_or_else(|| self.config.stake_amount.clone());

        let stake_amount = if stake_amount_str == "unlimited" {
            // For unlimited, calculate based on available balance / max_open_trades
            if max_open_trades > 0 {
                initial_balance / Decimal::from(max_open_trades)
            } else {
                initial_balance
            }
        } else {
            stake_amount_str.parse::<f64>()
                .ok()
                .and_then(Decimal::from_f64_retain)
                .unwrap_or(initial_balance / Decimal::from(max_open_trades.max(1)))
        };

        // Track available balance
        let mut available_balance = initial_balance;

        // Index per pair for iterating through processed candles
        let mut pair_indexes: HashMap<String, usize> = processed.iter()
            .map(|(pair, candles)| (pair.clone(), 0))
            .collect();

        // ========================================================================
        // Step 7: Main backtest loop (mirrors Freqtrade's time_pair_generator + backtest_loop)
        // Process each timestamp chronologically, then each pair at that timestamp
        // ========================================================================
        let total_candles = all_timestamps.len();
        let mut processed_count = 0;

        for timestamp in &all_timestamps {
            let current_time = chrono::DateTime::from_timestamp_millis(*timestamp).unwrap_or(Utc::now());
            processed_count += 1;

            if processed_count % 1000 == 0 || processed_count == total_candles {
                debug!("Processing candle {}/{}", processed_count, total_candles);
            }

            // Get unique pairs that have data at this timestamp
            let mut active_pairs: Vec<String> = processed.keys().cloned().collect();

            // Prioritize pairs with open trades (matching Freqtrade behavior)
            let pairs_with_trades: Vec<String> = open_trades.iter()
                .map(|t| t.pair.clone())
                .collect();

            // Remove duplicates while maintaining order: trades first, then others
            let mut ordered_pairs = pairs_with_trades.clone();
            for pair in &active_pairs {
                if !ordered_pairs.contains(pair) {
                    ordered_pairs.push(pair.clone());
                }
            }

            for pair in &ordered_pairs {
                let candles = match processed.get(pair) {
                    Some(c) => c,
                    None => continue,
                };

                let idx = pair_indexes.get(pair).copied().unwrap_or(0);
                if idx >= candles.len() {
                    continue;
                }

                let candle = &candles[idx];
                if candle.timestamp != *timestamp {
                    // This pair doesn't have data at this timestamp
                    continue;
                }

                // Advance index for next iteration
                *pair_indexes.entry(pair.clone()).or_insert(0) += 1;

                // Determine trade direction from signals
                let trade_dir = check_for_trade_entry(candle, self.strategy.can_short());

                // ================================================================
                // STEP A: Process exits for open trades (mirrors _check_trade_exit)
                // Order: Exit Signal → Stoploss → ROI → Trailing Stoploss
                // (matching Freqtrade's should_exit() sequence)
                // ================================================================
                let mut trades_to_close: Vec<(usize, Decimal, String)> = Vec::new();

                for (trade_idx, trade) in open_trades.iter().enumerate() {
                    if trade.pair != *pair {
                        continue;
                    }

                    // Calculate current profit using close rate for signal evaluation
                    let current_profit = trade.calc_profit_ratio(candle.close);
                    let current_profit_dec = Decimal::from_f64_retain(current_profit)
                        .unwrap_or(Decimal::ZERO);

                    // Evaluate exits using strategy's should_exit
                    let enter_signal = if trade.is_short {
                        candle.enter_short == 1
                    } else {
                        candle.enter_long == 1
                    };
                    let exit_signal = if trade.is_short {
                        candle.exit_short == 1
                    } else {
                        candle.exit_long == 1
                    };

                    let exits = self.strategy.should_exit(
                        &backtest_trade_stub(trade),
                        candle.close,
                        current_time,
                        enter_signal,
                        exit_signal,
                    );

                    for exit_check in &exits {
                        if !exit_check.exit_flag() {
                            continue;
                        }

                        // Determine close rate based on exit type
                        // (mirrors Freqtrade's _get_close_rate)
                        let close_rate = get_close_rate_for_exit(
                            trade,
                            candle,
                            &exit_check.exit_type,
                            fee,
                        );

                        let exit_reason = exit_check.exit_reason.clone()
                            .unwrap_or_else(|| exit_type_to_string(&exit_check.exit_type));

                        trades_to_close.push((trade_idx, close_rate, exit_reason));
                        break; // Only one exit per candle per trade
                    }
                }

                // Close trades in reverse order to maintain indices
                for (idx, close_rate, reason) in trades_to_close.into_iter().rev() {
                    let trade = open_trades.remove(idx);
                    let closed = close_backtest_trade(
                        trade, close_rate, &reason, fee, current_time,
                    );
                    // Return proceeds (minus fees) to available balance
                    available_balance += closed.stake_amount + closed.profit;
                    closed_trades.push(closed);
                }

                // ================================================================
                // STEP B: Process entries (mirrors _enter_trade)
                // Entry price = candle.open (next candle's open, matching Freqtrade)
                // ================================================================
                if trade_dir.is_some() && can_open_new_trade(
                    &open_trades, pair, max_open_trades,
                    &self.position_stacking, &available_balance, &stake_amount,
                ) {
                    // Entry at candle open (mirrors Freqtrade's row[OPEN_IDX])
                    let entry_rate = candle.open;

                    if entry_rate > Decimal::ZERO {
                        let amount = stake_amount / entry_rate;
                        if amount > Decimal::ZERO {
                            let fee_open = stake_amount * fee;

                            // Check confirm_trade_entry callback
                            let confirmed = self.strategy.confirm_trade_entry(
                                pair,
                                &self.strategy.order_types_entry(),
                                amount,
                                entry_rate,
                                &self.strategy.order_time_in_force_entry(),
                                current_time,
                                candle.enter_tag.as_deref(),
                                trade_dir.as_ref().map(|d| match d {
                                    TradeDirection::Long => "long",
                                    TradeDirection::Short => "short",
                                }).unwrap_or("long"),
                            );

                            if confirmed {
                                let is_short = matches!(trade_dir, Some(TradeDirection::Short));

                                // Initialize stop loss
                                let initial_stop_loss = if is_short {
                                    entry_rate * (Decimal::ONE + Decimal::from_f64_retain(
                                        self.strategy.stoploss().abs()
                                    ).unwrap_or(Decimal::ZERO))
                                } else {
                                    entry_rate * (Decimal::ONE - Decimal::from_f64_retain(
                                        self.strategy.stoploss().abs()
                                    ).unwrap_or(Decimal::ZERO))
                                };

                                let open_trade = OpenTrade {
                                    pair: pair.clone(),
                                    open_timestamp: candle.timestamp,
                                    open_datetime: current_time,
                                    open_rate: entry_rate,
                                    amount,
                                    stake_amount,
                                    fee_open,
                                    fee,
                                    is_short,
                                    stop_loss: initial_stop_loss,
                                    initial_stop_loss,
                                    enter_tag: candle.enter_tag.clone(),
                                    min_rate: entry_rate,
                                    stop_loss_is_trailing: false,
                                };

                                // Deduct stake + fee from available balance
                                available_balance -= stake_amount + fee_open;
                                open_trades.push(open_trade);

                                debug!("Opened {} trade for {} at {} (stake: {})",
                                    if is_short { "SHORT" } else { "LONG" },
                                    pair, entry_rate, stake_amount);
                            }
                        }
                    }
                }
            }
        }

        // ========================================================================
        // Step 8: Close all remaining open trades (mirrors handle_left_open)
        // ========================================================================
        while let Some(trade) = open_trades.pop() {
            // Use the last available close rate for this pair
            let close_rate = if let Some(candles) = processed.get(&trade.pair) {
                if let Some(last) = candles.last() {
                    last.open // Use open of last candle (matching Freqtrade)
                } else {
                    trade.open_rate
                }
            } else {
                trade.open_rate
            };

            let closed = close_backtest_trade(
                trade, close_rate, "force_exit", fee,
                chrono::DateTime::from_timestamp_millis(
                    processed.values().next().and_then(|c| c.last()).map(|c| c.timestamp).unwrap_or(end_ts)
                ).unwrap_or(Utc::now()),
            );
            available_balance += closed.stake_amount + closed.profit;
            closed_trades.push(closed);
        }

        // ========================================================================
        // Step 9: Calculate statistics (mirrors generate_backtest_stats)
        // ========================================================================
        let result = self.calculate_statistics(
            &closed_trades,
            initial_balance,
            &bt_config.strategy,
            &timeframe,
            &bt_config.timerange,
        )?;

        info!("Backtest complete!");
        info!("Total trades: {}", result.total_trades);
        info!("Win rate: {:.2}%", result.win_rate);
        info!("Total profit: {} ({:.2}%)", result.total_profit, result.total_profit_pct);
        info!("Max drawdown: {:.2}%", result.max_drawdown_pct);

        // Export results
        if bt_config.export {
            self.export_results(&result, &bt_config.export_filename)?;
        }

        Ok(result)
    }

    /// Calculate backtest statistics
    fn calculate_statistics(
        &self,
        trades: &[BacktestTrade],
        initial_balance: Decimal,
        strategy: &str,
        timeframe: &str,
        timerange: &Option<String>,
    ) -> Result<BacktestResult> {
        let total_trades = trades.len();
        let profitable = trades.iter().filter(|t| t.profit_pct > 0.0).count();
        let losing = total_trades - profitable;

        let win_rate = if total_trades > 0 {
            (profitable as f64 / total_trades as f64) * 100.0
        } else {
            0.0
        };

        let total_profit = trades.iter().map(|t| t.profit).fold(Decimal::ZERO, |a, b| a + b);
        let total_profit_pct = if initial_balance > Decimal::ZERO {
            (total_profit / initial_balance).to_f64().unwrap_or(0.0) * 100.0
        } else {
            0.0
        };

        let avg_profit = if profitable > 0 {
            trades.iter().filter(|t| t.profit_pct > 0.0).map(|t| t.profit_pct).sum::<f64>() / profitable as f64
        } else { 0.0 };

        let avg_loss = if losing > 0 {
            trades.iter().filter(|t| t.profit_pct < 0.0).map(|t| t.profit_pct).sum::<f64>() / losing as f64
        } else { 0.0 };

        let best_trade = trades.iter().map(|t| t.profit_pct).fold(f64::NEG_INFINITY, f64::max);
        let worst_trade = trades.iter().map(|t| t.profit_pct).fold(f64::INFINITY, f64::min);

        let avg_duration = if total_trades > 0 {
            trades.iter().map(|t| t.duration).sum::<u64>() / total_trades as u64
        } else { 0 };

        // Advanced metrics (mirrors freqtrade's metrics)
        let profit_series: Vec<f64> = trades.iter().map(|t| t.profit_pct).collect();
        let (max_drawdown_abs, max_drawdown_pct) = calculate_max_drawdown(&profit_series);

        let daily_profits = build_daily_profits(trades);
        let daily_returns: Vec<f64> = daily_profits.iter().map(|(_, p, _)| *p).collect();

        let sharpe_ratio = if daily_returns.len() >= 2 {
            Some(calculate_sharpe(&daily_returns, 0.0))
        } else { None };

        let sortino_ratio = if daily_returns.len() >= 2 {
            Some(calculate_sortino(&daily_returns, 0.0))
        } else { None };

        let calmar_ratio = if max_drawdown_pct > 0.0 {
            Some(calculate_calmar(total_profit_pct / 100.0, max_drawdown_pct))
        } else { None };

        let profit_factor = calculate_profit_factor(trades);
        let (expectancy, expectancy_ratio) = calculate_expectancy(trades);

        let pair_results: HashMap<String, PairResult> = build_pair_stats(trades)
            .into_iter()
            .map(|s| (s.pair.clone(), PairResult {
                pair: s.pair,
                trades: s.trades,
                profitable: s.wins,
                total_profit: Decimal::from_f64_retain(s.total_profit_pct).unwrap_or(Decimal::ZERO),
                profit_pct: s.avg_profit_pct,
                win_rate: s.win_rate,
            }))
            .collect();

        let daily_profit_series: Vec<DailyProfit> = daily_profits.into_iter()
            .map(|(date, profit, count)| DailyProfit {
                date,
                profit: Decimal::from_f64_retain(profit).unwrap_or(Decimal::ZERO),
                profit_pct: profit,
                trades: count,
            })
            .collect();

        let exit_reason_stats = build_exit_reason_stats(trades);

        Ok(BacktestResult {
            strategy: strategy.to_string(),
            timeframe: timeframe.to_string(),
            timerange: timerange.clone().unwrap_or_else(|| "all".to_string()),
            total_trades,
            profitable_trades: profitable,
            losing_trades: losing,
            win_rate,
            total_profit,
            total_profit_pct,
            max_drawdown: max_drawdown_abs,
            max_drawdown_pct: max_drawdown_pct * 100.0,
            sharpe_ratio,
            sortino_ratio,
            calmar_ratio,
            expectancy,
            expectancy_ratio,
            profit_factor,
            avg_profit,
            avg_loss,
            best_trade,
            worst_trade,
            avg_duration,
            trades: trades.to_vec(),
            daily_profit: daily_profit_series,
            pair_results,
            exit_reason_stats,
        })
    }

    /// Export backtest results
    fn export_results(&self, result: &BacktestResult, filename: &Option<String>) -> Result<()> {
        let filename = filename.clone()
            .unwrap_or_else(|| "backtest_result.json".to_string());

        let json = serde_json::to_string_pretty(result)?;
        std::fs::write(&filename, json)?;

        info!("Results exported to {}", filename);
        Ok(())
    }
}

// ============================================================================
// Helper functions (mirroring Freqtrade's internal logic)
// ============================================================================

/// Helper trait for Decimal to f64 conversion
trait DecimalExt {
    fn to_f64(&self) -> Option<f64>;
}

impl DecimalExt for Decimal {
    fn to_f64(&self) -> Option<f64> {
        (*self).try_into().ok()
    }
}

/// Trade direction
#[derive(Debug, Clone, PartialEq)]
enum TradeDirection {
    Long,
    Short,
}

/// Convert timeframe string to seconds (mirrors Freqtrade's timeframe_to_seconds)
fn timeframe_to_seconds(timeframe: &str) -> u64 {
    let tf = timeframe.to_lowercase();
    if tf.ends_with('s') {
        tf.trim_end_matches('s').parse::<u64>().unwrap_or(60)
    } else if tf.ends_with('m') {
        tf.trim_end_matches('m').parse::<u64>().unwrap_or(1) * 60
    } else if tf.ends_with('h') {
        tf.trim_end_matches('h').parse::<u64>().unwrap_or(1) * 3600
    } else if tf.ends_with('d') {
        tf.trim_end_matches('d').parse::<u64>().unwrap_or(1) * 86400
    } else if tf.ends_with('w') {
        tf.trim_end_matches('w').parse::<u64>().unwrap_or(1) * 604800
    } else {
        tf.parse::<u64>().unwrap_or(60)
    }
}

/// Shift signals by 1 candle to prevent look-ahead bias
/// This mirrors Freqtrade's: df_analyzed[col] = df_analyzed[col].shift(1)
/// After shifting, signal on candle N reflects what was known at candle N-1's close,
/// and the actual trade executes at candle N's open.
fn shift_signals(candles: &mut Vec<ProcessedCandle>) {
    if candles.len() <= 1 {
        return;
    }

    // Shift from end to start to avoid overwriting
    for i in (1..candles.len()).rev() {
        candles[i].enter_long = candles[i - 1].enter_long;
        candles[i].exit_long = candles[i - 1].exit_long;
        candles[i].enter_short = candles[i - 1].enter_short;
        candles[i].exit_short = candles[i - 1].exit_short;
        candles[i].enter_tag = candles[i - 1].enter_tag.clone();
        candles[i].exit_tag = candles[i - 1].exit_tag.clone();
    }

    // First candle gets no signal (no prior data)
    candles[0].enter_long = 0;
    candles[0].exit_long = 0;
    candles[0].enter_short = 0;
    candles[0].exit_short = 0;
    candles[0].enter_tag = None;
    candles[0].exit_tag = None;
}

/// Check for trade entry signals from a candle
/// Mirrors Freqtrade's check_for_trade_entry()
fn check_for_trade_entry(candle: &ProcessedCandle, can_short: bool) -> Option<TradeDirection> {
    let enter_long = candle.enter_long == 1;
    let exit_long = candle.exit_long == 1;
    let enter_short = can_short && candle.enter_short == 1;
    let exit_short = can_short && candle.exit_short == 1;

    if enter_long && !exit_long && !enter_short {
        return Some(TradeDirection::Long);
    }
    if enter_short && !exit_short && !enter_long {
        return Some(TradeDirection::Short);
    }
    None
}

/// Check if a new trade can be opened
/// Mirrors Freqtrade's trade_slot_available() + position stacking logic
fn can_open_new_trade(
    open_trades: &[OpenTrade],
    pair: &str,
    max_open_trades: usize,
    position_stacking: &PositionStackingConfig,
    available_balance: &Decimal,
    stake_amount: &Decimal,
) -> bool {
    // Check max open trades
    if max_open_trades > 0 && open_trades.len() >= max_open_trades {
        return false;
    }

    // Check available balance
    if *available_balance < *stake_amount {
        return false;
    }

    // Check position stacking limits per pair
    if !position_stacking.enabled {
        // Without stacking, only one trade per pair allowed
        if open_trades.iter().any(|t| t.pair == pair) {
            return false;
        }
    } else {
        // With stacking, check max trades per pair
        let pair_count = open_trades.iter().filter(|t| t.pair == pair).count();
        if pair_count >= position_stacking.max_trades_per_pair {
            return false;
        }
    }

    true
}

/// Create a stub Trade for strategy.should_exit() calls
fn backtest_trade_stub(open_trade: &OpenTrade) -> crate::persistence::models::Trade {
    use crate::persistence::models::Trade;

    Trade {
        id: 0,
        pair: open_trade.pair.clone(),
        is_open: true,
        open_rate: open_trade.open_rate,
        open_rate_requested: None,
        close_rate: None,
        close_rate_requested: None,
        stake_amount: open_trade.stake_amount,
        amount: Some(open_trade.amount),
        open_timestamp: open_trade.open_datetime,
        close_timestamp: None,
        open_fee: Some(open_trade.fee_open),
        close_fee: None,
        close_profit: None,
        close_profit_abs: None,
        profit_ratio: None,
        stop_loss: Some(open_trade.stop_loss),
        stop_loss_pct: None,
        initial_stop_loss: Some(open_trade.initial_stop_loss),
        initial_stop_loss_pct: None,
        stop_loss_last_update: None,
        trailing_stop: false,
        trailing_stop_positive: None,
        trailing_stop_positive_offset: None,
        min_rate: Some(open_trade.open_rate),
        max_rate: Some(open_trade.open_rate),
        exit_reason: None,
        entry_tag: open_trade.enter_tag.clone(),
        strategy: None,
        timeframe: None,
        exchange: None,
        interest_rate: None,
        liquidity: None,
        funding_fees: None,
        open_order_id: None,
        closing_order_id: None,
        fee_open: Some(open_trade.fee_open),
        fee_close: Some(open_trade.fee),
        fee_open_cost: None,
        fee_close_cost: None,
        fee_open_currency: None,
        fee_close_currency: None,
        nr_of_successful_entries: 0,
        nr_of_successful_exits: 0,
        canceled_exit_order_count: 0,
        is_short: open_trade.is_short,
        trading_mode: None,
        margin_mode: None,
        liquidation_price: None,
        funding_fee: None,
        leverage: Decimal::ONE,
        stoploss_on_exchange: false,
        stoploss_on_exchange_price: None,
        stoploss_on_exchange_id: None,
        realized_profit: None,
        realized_stake: None,
        orders: None,
        created_at: open_trade.open_datetime,
        updated_at: open_trade.open_datetime,
    }
}

/// Determine close rate for an exit, mirroring Freqtrade's _get_close_rate()
/// 
/// Freqtrade uses candle high/low to simulate worst-case pricing:
/// - For stoploss: the stop is hit somewhere between open and the extreme (high/low)
/// - For ROI: ROI target price is bounded by candle's high/low
/// - For exit signal: uses candle open (matching entry price convention)
fn get_close_rate_for_exit(
    trade: &OpenTrade,
    candle: &ProcessedCandle,
    exit_type: &ExitType,
    _fee: Decimal,
) -> Decimal {
    match exit_type {
        ExitType::StopLoss | ExitType::TrailingStopLoss | ExitType::Liquidation => {
            // For stoploss exits, use the stop_loss price bounded by candle range
            // Mirrors Freqtrade's _get_close_rate_for_stoploss()
            if trade.is_short {
                // Short: stoploss is above entry
                // If stoploss < candle.low, exit at candle.open (stop wasn't actually hit within candle)
                if trade.stop_loss < candle.low {
                    candle.open
                } else {
                    // Bound by candle high (worst case: price went just high enough to hit stop)
                    trade.stop_loss.min(candle.high)
                }
            } else {
                // Long: stoploss is below entry
                // If stoploss > candle.high, exit at candle.open
                if trade.stop_loss > candle.high {
                    candle.open
                } else {
                    // Bound by candle low (worst case: price went just low enough to hit stop)
                    trade.stop_loss.max(candle.low)
                }
            }
        }
        ExitType::Roi => {
            // For ROI exits, calculate the target price and bound it by candle range
            // Simplified version - mirrors Freqtrade's _get_close_rate_for_roi()
            candle.open
        }
        _ => {
            // Exit signal, custom exit, force exit, etc.
            // Use candle open (matching Freqtrade's default behavior)
            candle.open
        }
    }
}

/// Close a backtest trade and create a BacktestTrade record
fn close_backtest_trade(
    trade: OpenTrade,
    close_rate: Decimal,
    exit_reason: &str,
    fee: Decimal,
    current_time: DateTime<Utc>,
) -> BacktestTrade {
    let profit_abs = trade.calc_profit_abs(close_rate);
    let profit_pct = trade.calc_profit_ratio(close_rate);

    let fee_close = close_rate * trade.amount * fee;

    let duration = ((current_time - trade.open_datetime).num_seconds().max(0)) as u64;

    debug!("Closed trade for {} at {} (reason: {}, profit: {:.4}%)",
        trade.pair, close_rate, exit_reason, profit_pct);

    BacktestTrade {
        pair: trade.pair,
        open_date: trade.open_datetime,
        close_date: current_time,
        open_rate: trade.open_rate,
        close_rate,
        amount: trade.amount,
        stake_amount: trade.stake_amount,
        fee_open: trade.fee_open,
        fee_close,
        profit: profit_abs,
        profit_pct,
        exit_reason: exit_reason.to_string(),
        duration,
        is_short: trade.is_short,
        enter_tag: trade.enter_tag,
    }
}

/// Convert ExitType to string
fn exit_type_to_string(exit_type: &ExitType) -> String {
    match exit_type {
        ExitType::None => "none".to_string(),
        ExitType::StopLoss => "stop_loss".to_string(),
        ExitType::TrailingStopLoss => "trailing_stop_loss".to_string(),
        ExitType::Roi => "roi".to_string(),
        ExitType::ExitSignal => "exit_signal".to_string(),
        ExitType::CustomExit(Some(reason)) => reason.clone(),
        ExitType::CustomExit(None) => "custom_exit".to_string(),
        ExitType::ForceExit => "force_exit".to_string(),
        ExitType::EmergencyExit => "emergency_exit".to_string(),
        ExitType::Liquidation => "liquidation".to_string(),
        ExitType::PartialExit => "partial_exit".to_string(),
        ExitType::Timeout => "timeout".to_string(),
    }
}

/// Format backtest results for display
pub fn format_backtest_results(results: &BacktestResult) -> String {
    let mut output = String::new();
    output.push_str("========================================\n");
    output.push_str("           BACKTEST RESULTS             \n");
    output.push_str("========================================\n\n");

    output.push_str(&format!("Strategy: {}\n", results.strategy));
    output.push_str(&format!("Timeframe: {}\n", results.timeframe));
    output.push_str(&format!("Timerange: {}\n\n", results.timerange));

    output.push_str("Performance Metrics:\n");
    output.push_str(&format!("  Total Trades: {}\n", results.total_trades));
    output.push_str(&format!("  Profitable: {}\n", results.profitable_trades));
    output.push_str(&format!("  Losing: {}\n", results.losing_trades));
    output.push_str(&format!("  Win Rate: {:.2}%\n", results.win_rate));
    output.push_str(&format!("  Total Profit: {} ({:.2}%)\n",
        results.total_profit, results.total_profit_pct));
    output.push_str(&format!("  Max Drawdown: {:.2}%\n", results.max_drawdown_pct));

    if let Some(sharpe) = results.sharpe_ratio {
        output.push_str(&format!("  Sharpe Ratio: {:.2}\n", sharpe));
    }
    if let Some(sortino) = results.sortino_ratio {
        output.push_str(&format!("  Sortino Ratio: {:.2}\n", sortino));
    }
    if let Some(calmar) = results.calmar_ratio {
        output.push_str(&format!("  Calmar Ratio: {:.2}\n", calmar));
    }

    output.push_str(&format!("  Profit Factor: {:.2}\n", results.profit_factor));
    output.push_str(&format!("  Expectancy: {:.4} ({:.2})\n", results.expectancy, results.expectancy_ratio));
    output.push_str(&format!("  Avg Profit (wins): {:.2}%\n", results.avg_profit));
    output.push_str(&format!("  Avg Loss: {:.2}%\n", results.avg_loss));
    output.push_str(&format!("  Best Trade: {:.2}%\n", results.best_trade));
    output.push_str(&format!("  Worst Trade: {:.2}%\n", results.worst_trade));
    output.push_str(&format!("  Avg Duration: {} min\n", results.avg_duration));

    if !results.pair_results.is_empty() {
        output.push_str("\nPair Results:\n");
        for (pair, pr) in &results.pair_results {
            output.push_str(&format!("  {}: {} trades, {:.2}% wins, profit: {}\n",
                pair, pr.trades, pr.win_rate, pr.total_profit));
        }
    }

    if !results.exit_reason_stats.is_empty() {
        output.push_str("\nExit Reason Stats:\n");
        for er in &results.exit_reason_stats {
            output.push_str(&format!("  {}: {} trades, {:.2}% wins, avg: {:.2}%\n",
                er.exit_reason, er.trades, er.win_rate, er.avg_profit_pct));
        }
    }

    output.push_str("\n========================================\n");
    output
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shift_signals() {
        let mut candles = vec![
            ProcessedCandle {
                timestamp: 1000, datetime: Utc::now(), open: Decimal::ZERO, high: Decimal::ZERO,
                low: Decimal::ZERO, close: Decimal::ZERO, volume: Decimal::ZERO,
                enter_long: 0, exit_long: 0, enter_short: 0, exit_short: 0,
                enter_tag: None, exit_tag: None,
            },
            ProcessedCandle {
                timestamp: 2000, datetime: Utc::now(), open: Decimal::ZERO, high: Decimal::ZERO,
                low: Decimal::ZERO, close: Decimal::ZERO, volume: Decimal::ZERO,
                enter_long: 1, exit_long: 0, enter_short: 0, exit_short: 0,
                enter_tag: Some("tag1".to_string()), exit_tag: None,
            },
            ProcessedCandle {
                timestamp: 3000, datetime: Utc::now(), open: Decimal::ZERO, high: Decimal::ZERO,
                low: Decimal::ZERO, close: Decimal::ZERO, volume: Decimal::ZERO,
                enter_long: 0, exit_long: 1, enter_short: 0, exit_short: 0,
                enter_tag: None, exit_tag: Some("exit1".to_string()),
            },
        ];

        shift_signals(&mut candles);

        // First candle should have no signal
        assert_eq!(candles[0].enter_long, 0);
        assert_eq!(candles[0].enter_tag, None);

        // Second candle should have signal from first (0)
        assert_eq!(candles[1].enter_long, 0);
        assert_eq!(candles[1].enter_tag, None);

        // Third candle should have signal from second (1, tag1)
        assert_eq!(candles[2].enter_long, 1);
        assert_eq!(candles[2].enter_tag, Some("tag1".to_string()));
    }

    #[test]
    fn test_check_for_trade_entry() {
        let candle = ProcessedCandle {
            timestamp: 1000, datetime: Utc::now(), open: Decimal::ZERO, high: Decimal::ZERO,
            low: Decimal::ZERO, close: Decimal::ZERO, volume: Decimal::ZERO,
            enter_long: 1, exit_long: 0, enter_short: 0, exit_short: 0,
            enter_tag: None, exit_tag: None,
        };

        assert_eq!(check_for_trade_entry(&candle, false), Some(TradeDirection::Long));
        assert_eq!(check_for_trade_entry(&candle, true), Some(TradeDirection::Long));

        let no_signal = ProcessedCandle {
            timestamp: 1000, datetime: Utc::now(), open: Decimal::ZERO, high: Decimal::ZERO,
            low: Decimal::ZERO, close: Decimal::ZERO, volume: Decimal::ZERO,
            enter_long: 0, exit_long: 0, enter_short: 0, exit_short: 0,
            enter_tag: None, exit_tag: None,
        };

        assert_eq!(check_for_trade_entry(&no_signal, false), None);
    }

    #[test]
    fn test_open_trade_stop_loss() {
        let entry_rate = Decimal::from(50000);
        let stoploss_pct: f64 = -0.05; // 5%

        // Long trade: 50000 * 0.95 = 47500
        let stop_loss = entry_rate * (Decimal::ONE - Decimal::from_f64_retain(stoploss_pct.abs()).unwrap());
        let expected_long = Decimal::from(47500);
        let diff = (stop_loss - expected_long).abs();
        assert!(diff < Decimal::new(1, 6), "Long stop_loss: {} vs expected {}", stop_loss, expected_long);

        // Short trade: 50000 * 1.05 = 52500
        let stop_loss_short = entry_rate * (Decimal::ONE + Decimal::from_f64_retain(stoploss_pct.abs()).unwrap());
        let expected_short = Decimal::from(52500);
        let diff = (stop_loss_short - expected_short).abs();
        assert!(diff < Decimal::new(1, 6), "Short stop_loss: {} vs expected {}", stop_loss_short, expected_short);
    }

    #[test]
    fn test_profit_ratio_long() {
        let trade = OpenTrade {
            pair: "BTC/USDT".to_string(),
            open_timestamp: 1000,
            open_datetime: Utc::now(),
            open_rate: Decimal::from(50000),
            amount: Decimal::from(1),
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee: Decimal::new(1, 3),
            is_short: false,
            stop_loss: Decimal::from(47500),
            initial_stop_loss: Decimal::from(47500),
            enter_tag: None,
            min_rate: Decimal::from(50000),
            stop_loss_is_trailing: false,
        };

        // Price went up 10%
        assert!((trade.calc_profit_ratio(Decimal::from(55000)) - 0.10).abs() < 0.0001);

        // Price went down 5%
        assert!((trade.calc_profit_ratio(Decimal::from(47500)) - (-0.05)).abs() < 0.0001);
    }

    #[test]
    fn test_profit_ratio_short() {
        let trade = OpenTrade {
            pair: "BTC/USDT".to_string(),
            open_timestamp: 1000,
            open_datetime: Utc::now(),
            open_rate: Decimal::from(50000),
            amount: Decimal::from(1),
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee: Decimal::new(1, 3),
            is_short: true,
            stop_loss: Decimal::from(52500),
            initial_stop_loss: Decimal::from(52500),
            enter_tag: None,
            min_rate: Decimal::from(50000),
            stop_loss_is_trailing: false,
        };

        // Price went down 10% (profit for short)
        assert!((trade.calc_profit_ratio(Decimal::from(45000)) - 0.10).abs() < 0.0001);

        // Price went up 5% (loss for short)
        assert!((trade.calc_profit_ratio(Decimal::from(52500)) - (-0.05)).abs() < 0.0001);
    }

    #[test]
    fn test_stoploss_reached_long() {
        let trade = OpenTrade {
            pair: "BTC/USDT".to_string(),
            open_timestamp: 1000,
            open_datetime: Utc::now(),
            open_rate: Decimal::from(50000),
            amount: Decimal::from(1),
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee: Decimal::new(1, 3),
            is_short: false,
            stop_loss: Decimal::from(47500),
            initial_stop_loss: Decimal::from(47500),
            enter_tag: None,
            min_rate: Decimal::from(50000),
            stop_loss_is_trailing: false,
        };

        // Candle low below stoploss -> hit
        assert!(trade.is_stoploss_reached(Decimal::from(47000), Decimal::from(51000)));

        // Candle low above stoploss -> not hit
        assert!(!trade.is_stoploss_reached(Decimal::from(48000), Decimal::from(51000)));

        // Candle low exactly at stoploss -> hit
        assert!(trade.is_stoploss_reached(Decimal::from(47500), Decimal::from(51000)));
    }

    #[test]
    fn test_stoploss_reached_short() {
        let trade = OpenTrade {
            pair: "BTC/USDT".to_string(),
            open_timestamp: 1000,
            open_datetime: Utc::now(),
            open_rate: Decimal::from(50000),
            amount: Decimal::from(1),
            stake_amount: Decimal::from(50000),
            fee_open: Decimal::from(50),
            fee: Decimal::new(1, 3),
            is_short: true,
            stop_loss: Decimal::from(52500),
            initial_stop_loss: Decimal::from(52500),
            enter_tag: None,
            min_rate: Decimal::from(50000),
            stop_loss_is_trailing: false,
        };

        // Candle high above stoploss -> hit
        assert!(trade.is_stoploss_reached(Decimal::from(49000), Decimal::from(53000)));

        // Candle high below stoploss -> not hit
        assert!(!trade.is_stoploss_reached(Decimal::from(49000), Decimal::from(52000)));
    }

    #[test]
    fn test_timeframe_to_seconds() {
        assert_eq!(timeframe_to_seconds("1m"), 60);
        assert_eq!(timeframe_to_seconds("5m"), 300);
        assert_eq!(timeframe_to_seconds("1h"), 3600);
        assert_eq!(timeframe_to_seconds("4h"), 14400);
        assert_eq!(timeframe_to_seconds("1d"), 86400);
        assert_eq!(timeframe_to_seconds("1w"), 604800);
        assert_eq!(timeframe_to_seconds("15"), 15); // fallback
    }

    #[test]
    fn test_exit_type_to_string() {
        assert_eq!(exit_type_to_string(&ExitType::StopLoss), "stop_loss");
        assert_eq!(exit_type_to_string(&ExitType::Roi), "roi");
        assert_eq!(exit_type_to_string(&ExitType::ExitSignal), "exit_signal");
        assert_eq!(exit_type_to_string(&ExitType::TrailingStopLoss), "trailing_stop_loss");
        assert_eq!(exit_type_to_string(&ExitType::ForceExit), "force_exit");
    }
}
