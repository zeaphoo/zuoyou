use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use crate::exchange::OHLCV;
use crate::strategy::IStrategy;
use crate::data::DataLoader;
use crate::optimize::export::{BacktestExporter, ExportFormat};
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::{info, debug};

// Helper trait for Decimal to f64 conversion
trait DecimalExt {
    fn to_f64(&self) -> Option<f64>;
}

impl DecimalExt for Decimal {
    fn to_f64(&self) -> Option<f64> {
        (*self).try_into().ok()
    }
}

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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: DateTime<Utc>,
    pub open_rate: Decimal,
    pub close_rate: Decimal,
    pub amount: Decimal,
    pub profit: Decimal,
    pub profit_pct: f64,
    pub exit_reason: String,
    pub duration: u64,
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

/// Backtesting engine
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
    pub async fn run(&self, bt_config: &BacktestConfig) -> Result<BacktestResult> {
        info!("Starting backtest...");
        info!("Strategy: {}", bt_config.strategy);
        info!("Timerange: {:?}", bt_config.timerange);
        info!("Position Stacking: {:?}", self.position_stacking);
        info!("Protections Enabled: {}", self.protections_enabled);
        
        let timeframe = bt_config.timeframe.clone()
            .unwrap_or_else(|| self.config.timeframe.clone());
        
        // Load historical data
        let data = self.load_data(&bt_config.timerange, &timeframe)?;
        
        if data.is_empty() {
            return Err(ZuoyouError::Backtest(
                "No data available for backtesting".to_string()
            ));
        }
        
        info!("Loaded {} candles", data.len());
        
        // Initialize
        let mut trades = Vec::new();
        let mut open_trades: Vec<OpenTrade> = Vec::new();
        let mut balances = HashMap::new();
        
        let initial_balance = Decimal::from_f64_retain(
            bt_config.dry_run_wallet.unwrap_or(self.config.dry_run_wallet)
        ).unwrap_or(Decimal::ZERO);
        
        balances.insert("stake".to_string(), initial_balance);
        
        let max_open_trades = bt_config.max_open_trades
            .unwrap_or(self.config.max_open_trades as usize);
        
        let _stake_amount = bt_config.stake_amount.clone()
            .unwrap_or_else(|| self.config.stake_amount.clone());
        
        // Process each candle
        for candle in data.iter() {
            // Update open trades
            let mut trades_to_close = Vec::new();
            
            for (idx, open_trade) in open_trades.iter_mut().enumerate() {
                // Check stop loss
                let sl = self.strategy.stoploss();
                let stop_price = open_trade.open_rate * Decimal::from_f64_retain(1.0 + sl).unwrap();
                if candle.low <= stop_price {
                    trades_to_close.push((idx, candle.timestamp, stop_price, "stop_loss".to_string()));
                }
                
                // Check ROI
                if !self.strategy.minimal_roi().is_empty() {
                    let profit_pct = (candle.close - open_trade.open_rate) / open_trade.open_rate;
                    if let Some(profit_pct_f64) = profit_pct.to_f64() {
                        for (minutes, roi) in self.strategy.minimal_roi() {
                            let mins = minutes.parse::<i64>().unwrap_or(0);
                            let trade_duration = (candle.timestamp - open_trade.open_timestamp) / 60000;
                            let _roi_decimal = Decimal::from_f64_retain(roi).unwrap_or(Decimal::ZERO);
                            if trade_duration >= mins && profit_pct_f64 >= roi {
                                trades_to_close.push((idx, candle.timestamp, candle.close, "roi".to_string()));
                                break;
                            }
                        }
                    }
                }
            }
            
            // Close trades
            for (idx, close_time, close_rate, exit_reason) in trades_to_close.into_iter().rev() {
                let trade = open_trades.remove(idx);
                let closed_trade = self.close_trade(trade, close_time, close_rate, &exit_reason)?;
                let profit = closed_trade.profit;
                trades.push(closed_trade);
                
                // Update balance
                if let Some(balance) = balances.get_mut("stake") {
                    *balance += profit;
                }
            }
            
            // Check for new entries
            if open_trades.len() < max_open_trades {
                // Check position stacking limits per pair
                let pair_trade_counts: std::collections::HashMap<String, usize> = open_trades
                    .iter()
                    .fold(std::collections::HashMap::new(), |mut acc, trade| {
                        *acc.entry(trade.pair.clone()).or_insert(0) += 1;
                        acc
                    });

                // TODO: Use strategy signals to determine entries
                // For now, just a placeholder that respects position stacking
                if self.position_stacking.enabled {
                    // Can enter multiple trades per pair up to limit
                    for (pair, count) in &pair_trade_counts {
                        if *count >= self.position_stacking.max_trades_per_pair {
                            debug!("Position stacking limit reached for {}", pair);
                        }
                    }
                } else {
                    // Single trade per pair mode - filter out pairs already in trades
                    let pairs_in_trades: std::collections::HashSet<String> = open_trades
                        .iter()
                        .map(|t| t.pair.clone())
                        .collect();
                    debug!("Pairs with open trades (no stacking): {:?}", pairs_in_trades);
                }
            }

            // Apply protections if enabled
            if self.protections_enabled {
                // Check global protection locks
                // TODO: Integrate with ProtectionManager
                debug!("Checking protection locks...");
            }
        }
        
        // Close all remaining trades
        while let Some(trade) = open_trades.pop() {
            let closed_trade = self.close_trade(
                trade,
                data.last().unwrap().timestamp,
                data.last().unwrap().close,
                "force_exit",
            )?;
            trades.push(closed_trade);
        }
        
        // Calculate statistics
        let result = self.calculate_statistics(
            &trades,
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
    
    /// Load historical data
    fn load_data(&self, timerange: &Option<String>, timeframe: &str) -> Result<Vec<OHLCV>> {
        // Get pairs from config or use default
        let pairs = if self.config.whitelist.is_empty() {
            vec!["BTC/USDT".to_string()]
        } else {
            self.config.whitelist.clone()
        };
        
        let mut all_data = Vec::new();
        
        for pair in &pairs {
            info!("Loading data for {}...", pair);
            
            match self.data_loader.load_pair_data(
                pair,
                timeframe,
                timerange.as_deref(),
            ) {
                Ok(data) => {
                    info!("Loaded {} candles for {}", data.len(), pair);
                    all_data.extend(data);
                }
                Err(e) => {
                    debug!("Could not load data for {}: {}", pair, e);
                }
            }
        }
        
        if all_data.is_empty() {
            return Err(ZuoyouError::Backtest(
                "No data available for backtesting. Please download data first using 'download-data' command.".to_string()
            ));
        }
        
        // Sort by timestamp
        all_data.sort_by_key(|c| c.timestamp);
        
        Ok(all_data)
    }
    
    /// Close a trade
    fn close_trade(
        &self,
        trade: OpenTrade,
        close_timestamp: i64,
        close_rate: Decimal,
        exit_reason: &str,
    ) -> Result<BacktestTrade> {
        let profit = (close_rate - trade.open_rate) * trade.amount;
        let profit_pct = ((close_rate - trade.open_rate) / trade.open_rate).to_f64().unwrap_or(0.0);
        let duration = ((close_timestamp - trade.open_timestamp) / 1000) as u64;
        
        Ok(BacktestTrade {
            pair: trade.pair,
            open_date: trade.open_datetime,
            close_date: chrono::DateTime::from_timestamp_millis(close_timestamp).unwrap_or(Utc::now()),
            open_rate: trade.open_rate,
            close_rate,
            amount: trade.amount,
            profit,
            profit_pct,
            exit_reason: exit_reason.to_string(),
            duration,
        })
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
        use crate::optimize::metrics::*;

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

        // Advanced metrics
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

/// Open trade during backtest
struct OpenTrade {
    pair: String,
    open_timestamp: i64,
    open_datetime: DateTime<Utc>,
    open_rate: Decimal,
    amount: Decimal,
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
    output.push_str(&format!("  Win Rate: {:.2}%\n", results.win_rate * 100.0));
    output.push_str(&format!("  Total Profit: {:.4} ({:.2}%)\n", 
        results.total_profit, results.total_profit_pct));
    output.push_str(&format!("  Max Drawdown: {:.2}%\n", results.max_drawdown_pct));
    
    if let Some(sharpe) = results.sharpe_ratio {
        output.push_str(&format!("  Sharpe Ratio: {:.2}\n", sharpe));
    }
    if let Some(sortino) = results.sortino_ratio {
        output.push_str(&format!("  Sortino Ratio: {:.2}\n", sortino));
    }
    
    output.push('\n');
    output.push_str("========================================\n");
    
    output
}
