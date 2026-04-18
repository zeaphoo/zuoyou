/// Advanced RPC methods
/// Including: force entry/exit, trade history, statistics,
/// reload config, pause, fiat conversion, drawdown, sharpe/sortino, SQN, etc.
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;

use crate::errors::Result;

// ==================== Force Entry/Exit ====================

/// Force entry request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForceEntryRequest {
    pub pair: String,
    pub price: Option<f64>,
    pub stake_amount: Option<f64>,
    pub leverage: Option<f64>,
    pub side: Option<String>,  // "long" or "short"
}

/// Force entry response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForceEntryResponse {
    pub trade_id: i64,
    pub pair: String,
    pub open_rate: f64,
    pub amount: f64,
    pub stake_amount: f64,
    pub side: String,
    pub message: String,
}

/// Force exit request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForceExitRequest {
    pub trade_id: i64,
    pub ordertype: Option<String>,  // "limit" or "market"
    pub amount: Option<f64>,
}

/// Force exit response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForceExitResponse {
    pub trade_id: i64,
    pub pair: String,
    pub close_rate: f64,
    pub profit: f64,
    pub message: String,
}

// ==================== Trade History ====================

/// Trade history record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeHistoryRecord {
    pub trade_id: i64,
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: DateTime<Utc>,
    pub open_rate: f64,
    pub close_rate: f64,
    pub amount: f64,
    pub stake_amount: f64,
    pub profit_percent: f64,
    pub profit_abs: f64,
    pub exit_reason: String,
    pub strategy: String,
    pub timeframe: String,
}

/// Trade history response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeHistoryResponse {
    pub trades: Vec<TradeHistoryRecord>,
    pub trades_count: usize,
    pub offset: usize,
    pub limit: usize,
}

// ==================== Status Table ====================

/// Status table row
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusTableRow {
    pub id: i64,
    pub pair: String,
    pub amount: String,
    pub open_rate: String,
    pub close_rate: String,
    current_rate: String,
    pub profit: String,
    pub profit_pct: String,
    pub duration: String,
}

/// Status table response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusTableResponse {
    pub rows: Vec<StatusTableRow>,
    pub total_profit: String,
    pub trade_count: usize,
}

// ==================== Time Unit Profit ====================

/// Time unit profit data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeUnitProfit {
    pub date: String,
    pub profit_abs: f64,
    pub profit_pct: f64,
    pub trade_count: usize,
}

/// Time unit profit response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeUnitProfitResponse {
    pub data: Vec<TimeUnitProfit>,
    pub fiat_display_currency: String,
    pub stake_currency: String,
    pub total_profit: f64,
}

// ==================== Trade Statistics ====================

/// Comprehensive trade statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeStats {
    pub total_trades: usize,
    pub closed_trades: usize,
    pub open_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
    pub total_profit: f64,
    pub avg_profit: f64,
    pub avg_profit_percent: f64,
    pub max_profit: f64,
    pub max_loss: f64,
    pub best_pair: String,
    pub worst_pair: String,
    pub profit_factor: f64,
    pub expectancy: f64,
    pub expectancy_percent: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub sqn: f64,  // System Quality Number
    pub max_drawdown: f64,
    pub max_drawdown_percent: f64,
    pub avg_duration: String,
    pub holding_period: String,
}

// ==================== Config Reload ====================

/// Config reload response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigReloadResponse {
    pub status: String,
    pub message: String,
    pub config_hash: String,
    pub reloaded_at: DateTime<Utc>,
}

// ==================== Pause ====================

/// Pause request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PauseRequest {
    pub duration_minutes: Option<i64>,
    pub reason: Option<String>,
}

/// Pause response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PauseResponse {
    pub status: String,
    pub message: String,
    pub paused_until: Option<DateTime<Utc>>,
    pub reason: String,
}

// ==================== Trade Management ====================

/// Delete trade response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTradeResponse {
    pub trade_id: i64,
    pub status: String,
    pub message: String,
}

/// Cancel order response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelOrderResponse {
    pub trade_id: i64,
    pub order_id: String,
    pub status: String,
    pub message: String,
}

/// Reload trade from exchange response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReloadTradeResponse {
    pub trade_id: i64,
    pub status: String,
    pub message: String,
}

// ==================== Strategies ====================

/// Strategy information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyInfo {
    pub name: String,
    pub path: String,
    pub is_default: bool,
}

/// Strategies response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategiesResponse {
    pub strategies: Vec<StrategyInfo>,
    pub strategy: String,
}

// ==================== Fiat Conversion ====================

/// Fiat conversion service
#[allow(dead_code)]
pub struct FiatConverter {
    rates: HashMap<String, f64>,
    last_update: Option<DateTime<Utc>>,
    base_currency: String,
}

impl FiatConverter {
    pub fn new(base_currency: String) -> Self {
        Self {
            rates: HashMap::new(),
            last_update: None,
            base_currency,
        }
    }
    
    /// Update exchange rates (would call external API in production)
    pub async fn update_rates(&mut self) -> Result<()> {
        // In production, this would call an API like CoinGecko
        // For now, use sample rates
        self.rates.insert("USD".to_string(), 1.0);
        self.rates.insert("EUR".to_string(), 0.85);
        self.rates.insert("GBP".to_string(), 0.73);
        self.rates.insert("JPY".to_string(), 110.0);
        self.rates.insert("CNY".to_string(), 6.45);
        self.last_update = Some(Utc::now());
        
        info!("Fiat exchange rates updated");
        Ok(())
    }
    
    /// Convert amount to fiat
    pub fn convert_to_fiat(&self, amount: f64, fiat_currency: &str) -> Option<f64> {
        self.rates.get(fiat_currency).map(|rate| amount * rate)
    }
    
    /// Get current rate
    pub fn get_rate(&self, fiat_currency: &str) -> Option<f64> {
        self.rates.get(fiat_currency).copied()
    }
    
    /// Check if rates need update (older than 1 hour)
    pub fn needs_update(&self) -> bool {
        match self.last_update {
            Some(timestamp) => {
                let elapsed = Utc::now() - timestamp;
                elapsed > Duration::minutes(60)
            }
            None => true,
        }
    }
}

/// Fiat conversion response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiatConversionResponse {
    pub stake_currency: String,
    pub fiat_currency: String,
    pub rate: f64,
    pub amount_stake: f64,
    pub amount_fiat: f64,
}

// ==================== Drawdown Statistics ====================

/// Drawdown statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawdownStats {
    pub max_drawdown: f64,
    pub max_drawdown_percent: f64,
    pub max_drawdown_start: Option<DateTime<Utc>>,
    pub max_drawdown_end: Option<DateTime<Utc>>,
    pub current_drawdown: f64,
    pub current_drawdown_percent: f64,
    pub drawdown_duration_hours: f64,
    pub recovery_time_hours: Option<f64>,
}

impl DrawdownStats {
    /// Calculate drawdown from profit series
    pub fn calculate_from_profits(profits: &[f64]) -> Self {
        if profits.is_empty() {
            return Self {
                max_drawdown: 0.0,
                max_drawdown_percent: 0.0,
                max_drawdown_start: None,
                max_drawdown_end: None,
                current_drawdown: 0.0,
                current_drawdown_percent: 0.0,
                drawdown_duration_hours: 0.0,
                recovery_time_hours: None,
            };
        }
        
        let mut peak = profits[0];
        let mut max_dd = 0.0;
        let mut max_dd_pct = 0.0;
        
        for &profit in profits {
            if profit > peak {
                peak = profit;
            }
            let dd = peak - profit;
            let dd_pct = if peak != 0.0 { (dd / peak.abs()) * 100.0 } else { 0.0 };
            
            if dd > max_dd {
                max_dd = dd;
                max_dd_pct = dd_pct;
            }
        }
        
        Self {
            max_drawdown: max_dd,
            max_drawdown_percent: max_dd_pct,
            max_drawdown_start: None,
            max_drawdown_end: None,
            current_drawdown: 0.0,
            current_drawdown_percent: 0.0,
            drawdown_duration_hours: 0.0,
            recovery_time_hours: None,
        }
    }
}

// ==================== Expectancy Calculations ====================

/// Expectancy calculation
pub struct ExpectancyCalculator;

impl ExpectancyCalculator {
    /// Calculate expectancy
    pub fn calculate(profits: &[f64]) -> (f64, f64) {
        if profits.is_empty() {
            return (0.0, 0.0);
        }
        
        let total_trades = profits.len() as f64;
        let winning_trades = profits.iter().filter(|&&p| p > 0.0).count() as f64;
        let losing_trades = profits.iter().filter(|&&p| p <= 0.0).count() as f64;
        
        let win_rate = winning_trades / total_trades;
        let loss_rate = losing_trades / total_trades;
        
        let avg_win = if winning_trades > 0.0 {
            profits.iter().filter(|&&p| p > 0.0).sum::<f64>() / winning_trades
        } else {
            0.0
        };
        
        let avg_loss = if losing_trades > 0.0 {
            profits.iter().filter(|&&p| p <= 0.0).map(|p| p.abs()).sum::<f64>() / losing_trades
        } else {
            0.0
        };
        
        // Expectancy = (Win Rate * Avg Win) - (Loss Rate * Avg Loss)
        let expectancy = (win_rate * avg_win) - (loss_rate * avg_loss);
        let expectancy_pct = if avg_loss != 0.0 {
            (expectancy / avg_loss) * 100.0
        } else {
            0.0
        };
        
        (expectancy, expectancy_pct)
    }
}

// ==================== Sharpe/Sortino Ratio ====================

/// Risk ratio calculator
pub struct RiskRatioCalculator;

impl RiskRatioCalculator {
    /// Calculate Sharpe Ratio
    pub fn sharpe_ratio(returns: &[f64], risk_free_rate: f64) -> f64 {
        if returns.is_empty() {
            return 0.0;
        }
        
        let avg_return = returns.iter().sum::<f64>() / returns.len() as f64;
        let excess_return = avg_return - risk_free_rate;
        
        let variance = returns.iter()
            .map(|r| (r - avg_return).powi(2))
            .sum::<f64>() / returns.len() as f64;
        
        let std_dev = variance.sqrt();
        
        if std_dev == 0.0 {
            0.0
        } else {
            excess_return / std_dev
        }
    }
    
    /// Calculate Sortino Ratio
    pub fn sortino_ratio(returns: &[f64], risk_free_rate: f64) -> f64 {
        if returns.is_empty() {
            return 0.0;
        }
        
        let avg_return = returns.iter().sum::<f64>() / returns.len() as f64;
        let excess_return = avg_return - risk_free_rate;
        
        // Only consider downside deviation
        let downside_returns: Vec<f64> = returns.iter()
            .filter(|&&r| r < risk_free_rate)
            .map(|r| (r - risk_free_rate).powi(2))
            .collect();
        
        let downside_variance = if downside_returns.is_empty() {
            0.0
        } else {
            downside_returns.iter().sum::<f64>() / returns.len() as f64
        };
        
        let downside_deviation = downside_variance.sqrt();
        
        if downside_deviation == 0.0 {
            0.0
        } else {
            excess_return / downside_deviation
        }
    }
}

// ==================== SQN (System Quality Number) ====================

/// SQN Calculator
pub struct SQNCalculator;

impl SQNCalculator {
    /// Calculate System Quality Number
    pub fn calculate(profits: &[f64]) -> f64 {
        if profits.len() < 2 {
            return 0.0;
        }
        
        let n = profits.len() as f64;
        let avg_profit = profits.iter().sum::<f64>() / n;
        
        let variance = profits.iter()
            .map(|p| (p - avg_profit).powi(2))
            .sum::<f64>() / n;
        
        let std_dev = variance.sqrt();
        
        if std_dev == 0.0 {
            0.0
        } else {
            (avg_profit / std_dev) * n.sqrt()
        }
    }
    
    /// Interpret SQN value
    pub fn interpret_sqn(sqn: f64) -> &'static str {
        match sqn {
            x if x < 1.6 => "Poor",
            x if x < 2.0 => "Below Average",
            x if x < 2.5 => "Average",
            x if x < 3.0 => "Good",
            x if x < 4.0 => "Excellent",
            x if x < 5.0 => "Superb",
            _ => "Outstanding",
        }
    }
}
