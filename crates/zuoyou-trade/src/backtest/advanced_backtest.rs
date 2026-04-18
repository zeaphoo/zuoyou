/// Advanced backtest features
/// Including: detail timeframes, position stacking, cache management,
/// rejected signals, signal candles, breakdown, live models, precision orders,
/// progress reporting, result comparison
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::debug;

use crate::errors::{Result, ZuoyouError};
use crate::exchange::OHLCV;

// 修复 HashMap 导入问题

// ==================== Detail Timeframes ====================

/// Multi-timeframe backtest configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiTimeframeConfig {
    pub primary_timeframe: String,
    pub detail_timeframes: Vec<String>,
    pub startup_candles: u64,
}

/// Multi-timeframe data
#[derive(Debug, Clone)]
pub struct MultiTimeframeData {
    pub primary: Vec<OHLCV>,
    pub details: HashMap<String, Vec<OHLCV>>,
}

/// Detail timeframe analyzer
pub struct DetailTimeframeAnalyzer;

impl DetailTimeframeAnalyzer {
    /// Analyze signal across multiple timeframes
    pub fn analyze_signal(
        primary_candle: &OHLCV,
        detail_data: &HashMap<String, Vec<OHLCV>>,
    ) -> SignalAnalysis {
        let mut timeframe_signals = HashMap::new();
        
        for (timeframe, candles) in detail_data {
            if let Some(matching_candle) = Self::find_matching_candle(candles, primary_candle.timestamp) {
                let signal_strength = Self::calculate_signal_strength(&matching_candle);
                timeframe_signals.insert(timeframe.clone(), signal_strength);
            }
        }
        
        let consensus = Self::calculate_consensus(&timeframe_signals);
        SignalAnalysis {
            primary_signal: Self::calculate_signal_strength(primary_candle),
            consensus,
            timeframe_signals,
        }
    }
    
    /// Find matching candle for a timestamp
    fn find_matching_candle(candles: &[OHLCV], timestamp: i64) -> Option<OHLCV> {
        candles.iter()
            .find(|c| c.timestamp == timestamp)
            .cloned()
    }
    
    /// Calculate signal strength from candle
    fn calculate_signal_strength(candle: &OHLCV) -> f64 {
        // Simple example: based on price change
        if candle.open == Decimal::ZERO {
            return 0.0;
        }
        let ratio = (candle.close - candle.open) / candle.open;
        f64::try_from(ratio).unwrap_or(0.0) * 100.0
    }
    
    /// Calculate consensus across timeframes
    fn calculate_consensus(signals: &HashMap<String, f64>) -> f64 {
        if signals.is_empty() {
            return 0.0;
        }
        let sum: f64 = signals.values().sum();
        sum / signals.len() as f64
    }
}

/// Signal analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalAnalysis {
    pub primary_signal: f64,
    pub timeframe_signals: HashMap<String, f64>,
    pub consensus: f64,
}

// ==================== Position Stacking ====================

/// Position stacking configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionStackingConfig {
    pub max_stacked_positions: usize,
    pub min_price_distance: f64,  // Minimum price distance between positions
    pub increase_position_size: bool,
}

/// Stacked position tracker
pub struct PositionStackTracker {
    pub pair: String,
    pub positions: Vec<StackedPosition>,
    pub config: PositionStackingConfig,
}

/// Stacked position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackedPosition {
    pub entry_price: f64,
    pub amount: f64,
    pub entry_time: DateTime<Utc>,
    pub position_number: usize,
}

impl PositionStackTracker {
    pub fn new(pair: String, config: PositionStackingConfig) -> Self {
        Self {
            pair,
            positions: Vec::new(),
            config,
        }
    }
    
    /// Check if can add new position
    pub fn can_add_position(&self, current_price: f64) -> bool {
        if self.positions.len() >= self.config.max_stacked_positions {
            return false;
        }
        
        if self.positions.is_empty() {
            return true;
        }
        
        // Check minimum price distance
        let last_position = self.positions.last().unwrap();
        let price_distance = (current_price - last_position.entry_price).abs() / last_position.entry_price;
        
        price_distance >= self.config.min_price_distance
    }
    
    /// Add new position
    pub fn add_position(&mut self, entry_price: f64, amount: f64) {
        self.positions.push(StackedPosition {
            entry_price,
            amount,
            entry_time: Utc::now(),
            position_number: self.positions.len() + 1,
        });
    }
    
    /// Get average entry price
    pub fn get_average_entry_price(&self) -> f64 {
        if self.positions.is_empty() {
            return 0.0;
        }
        
        let total_cost: f64 = self.positions.iter()
            .map(|p| p.entry_price * p.amount)
            .sum();
        
        let total_amount: f64 = self.positions.iter()
            .map(|p| p.amount)
            .sum();
        
        if total_amount == 0.0 {
            0.0
        } else {
            total_cost / total_amount
        }
    }
    
    /// Get total amount
    pub fn get_total_amount(&self) -> f64 {
        self.positions.iter().map(|p| p.amount).sum()
    }
}

// ==================== Backtest Cache Management ====================

/// Backtest cache manager
#[allow(dead_code)]
pub struct BacktestCacheManager {
    cache: HashMap<String, CacheEntry>,
    cache_dir: String,
    max_cache_age_hours: u64,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct CacheEntry {
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub strategy_run_id: String,
}

impl BacktestCacheManager {
    pub fn new(cache_dir: String, max_cache_age_hours: u64) -> Self {
        Self {
            cache: HashMap::new(),
            cache_dir,
            max_cache_age_hours,
        }
    }
    
    /// Generate strategy run ID
    pub fn get_strategy_run_id(
        strategy_name: &str,
        timerange: &str,
        timeframe: &str,
        config_hash: &str,
    ) -> String {
        format!("{}_{}_{}_{}", strategy_name, timerange, timeframe, config_hash)
    }
    
    /// Check if cache exists and is valid
    pub fn is_cached(&self, run_id: &str) -> bool {
        if let Some(entry) = self.cache.get(run_id) {
            let age = Utc::now() - entry.created_at;
            age < Duration::hours(self.max_cache_age_hours as i64)
        } else {
            false
        }
    }
    
    /// Get cached result
    pub fn get_cached(&self, run_id: &str) -> Option<serde_json::Value> {
        self.cache.get(run_id).map(|entry| entry.data.clone())
    }
    
    /// Cache result
    pub fn cache_result(&mut self, run_id: &str, data: serde_json::Value) {
        self.cache.insert(run_id.to_string(), CacheEntry {
            data,
            created_at: Utc::now(),
            strategy_run_id: run_id.to_string(),
        });
    }
    
    /// Clear expired cache
    pub fn clear_expired(&mut self) -> usize {
        let before = self.cache.len();
        self.cache.retain(|_, entry| {
            let age = Utc::now() - entry.created_at;
            age < Duration::hours(self.max_cache_age_hours as i64)
        });
        before - self.cache.len()
    }
    
    /// Clear all cache
    pub fn clear_all(&mut self) {
        self.cache.clear();
    }
}

// ==================== Rejected Signals ====================

/// Rejected signal tracker
pub struct RejectedSignalTracker {
    pub rejected_signals: Vec<RejectedSignal>,
}

/// Rejected signal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectedSignal {
    pub pair: String,
    pub timestamp: DateTime<Utc>,
    pub signal_type: String,  // "enter_long", "enter_short", etc.
    pub reason: String,
    pub price: f64,
    pub indicators: HashMap<String, f64>,
}

impl RejectedSignalTracker {
    pub fn new() -> Self {
        Self {
            rejected_signals: Vec::new(),
        }
    }
    
    /// Add rejected signal
    pub fn add_rejected(
        &mut self,
        pair: &str,
        timestamp: DateTime<Utc>,
        signal_type: &str,
        reason: &str,
        price: f64,
        indicators: HashMap<String, f64>,
    ) {
        self.rejected_signals.push(RejectedSignal {
            pair: pair.to_string(),
            timestamp,
            signal_type: signal_type.to_string(),
            reason: reason.to_string(),
            price,
            indicators,
        });
    }
    
    /// Get rejection statistics
    pub fn get_rejection_stats(&self) -> RejectionStats {
        let mut by_reason: HashMap<String, usize> = HashMap::new();
        let mut by_pair: HashMap<String, usize> = HashMap::new();
        
        for signal in &self.rejected_signals {
            *by_reason.entry(signal.reason.clone()).or_insert(0) += 1;
            *by_pair.entry(signal.pair.clone()).or_insert(0) += 1;
        }
        
        RejectionStats {
            total_rejected: self.rejected_signals.len(),
            by_reason,
            by_pair,
        }
    }
}

/// Rejection statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectionStats {
    pub total_rejected: usize,
    pub by_reason: HashMap<String, usize>,
    pub by_pair: HashMap<String, usize>,
}

// ==================== Trade Signal Candles ====================

/// Signal candle tracker
pub struct SignalCandleTracker {
    pub signal_candles: Vec<SignalCandle>,
}

/// Signal candle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalCandle {
    pub pair: String,
    pub timestamp: DateTime<Utc>,
    pub signal_type: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub indicators: HashMap<String, f64>,
}

impl SignalCandleTracker {
    pub fn new() -> Self {
        Self {
            signal_candles: Vec::new(),
        }
    }
    
    /// Add signal candle
    pub fn add_signal_candle(
        &mut self,
        pair: &str,
        timestamp: DateTime<Utc>,
        signal_type: &str,
        candle: &OHLCV,
        indicators: HashMap<String, f64>,
    ) {
        self.signal_candles.push(SignalCandle {
            pair: pair.to_string(),
            timestamp,
            signal_type: signal_type.to_string(),
            open: f64::try_from(candle.open).unwrap_or(0.0),
            high: f64::try_from(candle.high).unwrap_or(0.0),
            low: f64::try_from(candle.low).unwrap_or(0.0),
            close: f64::try_from(candle.close).unwrap_or(0.0),
            volume: f64::try_from(candle.volume).unwrap_or(0.0),
            indicators,
        });
    }
    
    /// Get signal candles by pair
    pub fn get_signals_by_pair(&self, pair: &str) -> Vec<&SignalCandle> {
        self.signal_candles.iter()
            .filter(|s| s.pair == pair)
            .collect()
    }
}

// ==================== Backtest Breakdown ====================

/// Backtest breakdown analyzer
pub struct BacktestBreakdown;

impl BacktestBreakdown {
    /// Breakdown by day
    pub fn breakdown_by_day(trades: &[TradeRecordExtended]) -> Vec<DayBreakdown> {
        let mut by_date: HashMap<String, Vec<&TradeRecordExtended>> = HashMap::new();
        
        for trade in trades {
            if let Some(close_date) = trade.close_date {
                let date_str = close_date.format("%Y-%m-%d").to_string();
                by_date.entry(date_str).or_insert_with(Vec::new).push(trade);
            }
        }
        
        let mut result: Vec<DayBreakdown> = by_date.into_iter()
            .map(|(date, trades)| {
                let profit: f64 = trades.iter().map(|t| t.profit_abs).sum();
                let trade_count = trades.len();
                let winning = trades.iter().filter(|t| t.profit_abs > 0.0).count();
                
                DayBreakdown {
                    date,
                    profit,
                    trade_count,
                    winning_trades: winning,
                    losing_trades: trade_count - winning,
                    win_rate: if trade_count > 0 {
                        winning as f64 / trade_count as f64
                    } else {
                        0.0
                    },
                }
            })
            .collect();
        
        result.sort_by(|a, b| a.date.cmp(&b.date));
        result
    }
    
    /// Breakdown by week
    pub fn breakdown_by_week(trades: &[TradeRecordExtended]) -> Vec<WeekBreakdown> {
        let mut by_week: HashMap<String, Vec<&TradeRecordExtended>> = HashMap::new();
        
        for trade in trades {
            if let Some(close_date) = trade.close_date {
                let week_str = format!("W{}", close_date.format("%Y-%U"));
                by_week.entry(week_str).or_insert_with(Vec::new).push(trade);
            }
        }
        
        by_week.into_iter()
            .map(|(week, trades)| {
                let profit: f64 = trades.iter().map(|t| t.profit_abs).sum();
                let trade_count = trades.len();
                
                WeekBreakdown {
                    week,
                    profit,
                    trade_count,
                }
            })
            .collect()
    }
    
    /// Breakdown by month
    pub fn breakdown_by_month(trades: &[TradeRecordExtended]) -> Vec<MonthBreakdown> {
        let mut by_month: HashMap<String, Vec<&TradeRecordExtended>> = HashMap::new();
        
        for trade in trades {
            if let Some(close_date) = trade.close_date {
                let month_str = close_date.format("%Y-%m").to_string();
                by_month.entry(month_str).or_insert_with(Vec::new).push(trade);
            }
        }
        
        by_month.into_iter()
            .map(|(month, trades)| {
                let profit: f64 = trades.iter().map(|t| t.profit_abs).sum();
                let trade_count = trades.len();
                
                MonthBreakdown {
                    month,
                    profit,
                    trade_count,
                }
            })
            .collect()
    }
}

/// Extended trade record for breakdown
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRecordExtended {
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: Option<DateTime<Utc>>,
    pub profit_abs: f64,
    pub profit_pct: f64,
    pub exit_reason: String,
}

/// Day breakdown
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayBreakdown {
    pub date: String,
    pub profit: f64,
    pub trade_count: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
}

/// Week breakdown
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeekBreakdown {
    pub week: String,
    pub profit: f64,
    pub trade_count: usize,
}

/// Month breakdown
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthBreakdown {
    pub month: String,
    pub profit: f64,
    pub trade_count: usize,
}

// ==================== Live Models Backtest ====================

/// Live models backtest handler
pub struct LiveModelsBacktest {
    pub model_predictions: HashMap<DateTime<Utc>, f64>,
    pub prediction_confidence: f64,
}

impl LiveModelsBacktest {
    pub fn new() -> Self {
        Self {
            model_predictions: HashMap::new(),
            prediction_confidence: 0.0,
        }
    }
    
    /// Add model prediction
    pub fn add_prediction(&mut self, timestamp: DateTime<Utc>, prediction: f64) {
        self.model_predictions.insert(timestamp, prediction);
    }
    
    /// Get prediction for timestamp
    pub fn get_prediction(&self, timestamp: DateTime<Utc>) -> Option<f64> {
        self.model_predictions.get(&timestamp).copied()
    }
    
    /// Update prediction confidence
    pub fn update_confidence(&mut self, confidence: f64) {
        self.prediction_confidence = confidence;
    }
}

// ==================== Precision Order Simulation ====================

/// Precision order simulator
pub struct PrecisionOrderSimulator {
    pub price_precision: usize,
    pub amount_precision: usize,
    pub cost_precision: usize,
    pub min_order_size: f64,
    pub min_order_cost: f64,
}

impl PrecisionOrderSimulator {
    pub fn new(
        price_precision: usize,
        amount_precision: usize,
        cost_precision: usize,
        min_order_size: f64,
        min_order_cost: f64,
    ) -> Self {
        Self {
            price_precision,
            amount_precision,
            cost_precision,
            min_order_size,
            min_order_cost,
        }
    }
    
    /// Round price to precision
    pub fn round_price(&self, price: f64) -> f64 {
        let multiplier = 10_f64.powi(self.price_precision as i32);
        (price * multiplier).round() / multiplier
    }
    
    /// Round amount to precision
    pub fn round_amount(&self, amount: f64) -> f64 {
        let multiplier = 10_f64.powi(self.amount_precision as i32);
        (amount * multiplier).round() / multiplier
    }
    
    /// Validate and adjust order
    pub fn validate_order(&self, price: f64, amount: f64) -> Result<OrderValidation> {
        let rounded_price = self.round_price(price);
        let rounded_amount = self.round_amount(amount);
        let cost = rounded_price * rounded_amount;
        
        if rounded_amount < self.min_order_size {
            return Err(ZuoyouError::Configuration(
                format!("Amount {} below minimum {}", rounded_amount, self.min_order_size)
            ));
        }
        
        if cost < self.min_order_cost {
            return Err(ZuoyouError::Configuration(
                format!("Cost {} below minimum {}", cost, self.min_order_cost)
            ));
        }
        
        Ok(OrderValidation {
            price: rounded_price,
            amount: rounded_amount,
            cost,
            valid: true,
        })
    }
}

/// Order validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderValidation {
    pub price: f64,
    pub amount: f64,
    pub cost: f64,
    pub valid: bool,
}

// ==================== Progress Reporting ====================

/// Backtest progress reporter
pub struct BacktestProgressReporter {
    pub total_steps: usize,
    pub current_step: usize,
    pub start_time: DateTime<Utc>,
}

impl BacktestProgressReporter {
    pub fn new(total_steps: usize) -> Self {
        Self {
            total_steps,
            current_step: 0,
            start_time: Utc::now(),
        }
    }
    
    /// Update progress
    pub fn update(&mut self, step: usize) {
        self.current_step = step;
        
        let progress = self.get_progress();
        let elapsed = Utc::now() - self.start_time;
        let eta = if progress > 0.0 {
            elapsed.num_seconds() as f64 / progress * (1.0 - progress)
        } else {
            0.0
        };
        
        debug!(
            "Backtest progress: {}/{} ({:.1}%) - ETA: {:.0}s",
            step,
            self.total_steps,
            progress * 100.0,
            eta
        );
    }
    
    /// Get progress percentage
    pub fn get_progress(&self) -> f64 {
        if self.total_steps == 0 {
            0.0
        } else {
            self.current_step as f64 / self.total_steps as f64
        }
    }
    
    /// Get ETA in seconds
    pub fn get_eta_seconds(&self) -> f64 {
        let progress = self.get_progress();
        if progress <= 0.0 {
            return 0.0;
        }
        
        let elapsed = (Utc::now() - self.start_time).num_seconds() as f64;
        elapsed / progress * (1.0 - progress)
    }
}

// ==================== Result Comparison ====================

/// Backtest result comparator
pub struct BacktestResultComparator;

impl BacktestResultComparator {
    /// Compare two backtest results
    pub fn compare_results(
        result1: &BacktestResultExtended,
        result2: &BacktestResultExtended,
    ) -> ComparisonResult {
        let profit_diff = result1.total_profit - result2.total_profit;
        let win_rate_diff = result1.win_rate - result2.win_rate;
        let drawdown_diff = result1.max_drawdown - result2.max_drawdown;
        let sharpe_diff = result1.sharpe_ratio - result2.sharpe_ratio;
        
        ComparisonResult {
            profit_diff,
            profit_diff_pct: if result2.total_profit != 0.0 {
                (profit_diff / result2.total_profit.abs()) * 100.0
            } else {
                0.0
            },
            win_rate_diff,
            drawdown_diff,
            sharpe_diff,
            trade_count_diff: result1.total_trades as i64 - result2.total_trades as i64,
            better_result: if result1.total_profit > result2.total_profit {
                "Result 1"
            } else {
                "Result 2"
            }.to_string(),
        }
    }
}

/// Extended backtest result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResultExtended {
    pub total_profit: f64,
    pub total_trades: usize,
    pub win_rate: f64,
    pub max_drawdown: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub avg_trade_duration: f64,
}

/// Comparison result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub profit_diff: f64,
    pub profit_diff_pct: f64,
    pub win_rate_diff: f64,
    pub drawdown_diff: f64,
    pub sharpe_diff: f64,
    pub trade_count_diff: i64,
    pub better_result: String,
}
