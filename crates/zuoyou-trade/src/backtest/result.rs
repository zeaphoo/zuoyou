/// Backtest results
/// 
/// Structures for storing and analyzing backtest results

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};

/// Complete backtest result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub trades: Vec<TradeRecord>,
    pub stats: BacktestStats,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub starting_capital: f64,
    pub final_capital: f64,
}

/// Individual trade record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRecord {
    pub pair: String,
    pub open_date: DateTime<Utc>,
    pub close_date: DateTime<Utc>,
    pub open_rate: Decimal,
    pub close_rate: Decimal,
    pub amount: Decimal,
    pub profit_ratio: f64,
    pub profit_abs: f64,
    pub exit_reason: String,
}

/// Backtest statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestStats {
    pub total_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
    pub total_profit: f64,
    pub total_profit_percent: f64,
    pub profit_factor: f64,
    pub avg_profit: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub max_drawdown: f64,
    pub max_drawdown_abs: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub expectancy: f64,
    pub avg_trade_duration: i64, // in minutes
}

impl BacktestStats {
    /// Calculate statistics from trades
    pub fn calculate(trades: &[TradeRecord], starting_capital: f64) -> Self {
        let total_trades = trades.len();
        
        if total_trades == 0 {
            return Self::empty();
        }
        
        let winning_trades = trades.iter().filter(|t| t.profit_ratio > 0.0).count();
        let losing_trades = total_trades - winning_trades;
        let win_rate = winning_trades as f64 / total_trades as f64;
        
        let total_profit: f64 = trades.iter().map(|t| t.profit_abs).sum();
        let total_profit_percent = (total_profit / starting_capital) * 100.0;
        
        let gross_profit: f64 = trades.iter()
            .filter(|t| t.profit_ratio > 0.0)
            .map(|t| t.profit_abs)
            .sum();
        let gross_loss: f64 = trades.iter()
            .filter(|t| t.profit_ratio < 0.0)
            .map(|t| t.profit_abs.abs())
            .sum();
        let profit_factor = if gross_loss == 0.0 {
            gross_profit
        } else {
            gross_profit / gross_loss
        };
        
        let avg_profit = total_profit / total_trades as f64;
        
        let avg_win = if winning_trades > 0 {
            trades.iter()
                .filter(|t| t.profit_ratio > 0.0)
                .map(|t| t.profit_abs)
                .sum::<f64>() / winning_trades as f64
        } else {
            0.0
        };
        
        let avg_loss = if losing_trades > 0 {
            trades.iter()
                .filter(|t| t.profit_ratio < 0.0)
                .map(|t| t.profit_abs)
                .sum::<f64>() / losing_trades as f64
        } else {
            0.0
        };
        
        // Calculate max drawdown
        let (max_drawdown, max_drawdown_abs) = Self::calculate_max_drawdown(trades, starting_capital);
        
        // Calculate Sharpe ratio (simplified)
        let returns: Vec<f64> = trades.iter().map(|t| t.profit_ratio).collect();
        let sharpe_ratio = Self::calculate_sharpe_ratio(&returns);
        
        // Calculate Sortino ratio (simplified)
        let sortino_ratio = Self::calculate_sortino_ratio(&returns);
        
        // Calculate expectancy
        let expectancy = (win_rate * avg_win) - ((1.0 - win_rate) * avg_loss.abs());
        
        // Calculate average trade duration
        let avg_trade_duration = if !trades.is_empty() {
            trades.iter()
                .map(|t| (t.close_date - t.open_date).num_minutes())
                .sum::<i64>() / trades.len() as i64
        } else {
            0
        };
        
        Self {
            total_trades,
            winning_trades,
            losing_trades,
            win_rate,
            total_profit,
            total_profit_percent,
            profit_factor,
            avg_profit,
            avg_win,
            avg_loss,
            max_drawdown,
            max_drawdown_abs,
            sharpe_ratio,
            sortino_ratio,
            expectancy,
            avg_trade_duration,
        }
    }
    
    /// Calculate max drawdown
    fn calculate_max_drawdown(trades: &[TradeRecord], starting_capital: f64) -> (f64, f64) {
        let mut peak = starting_capital;
        let mut max_dd = 0.0;
        let mut max_dd_abs = 0.0;
        let mut current_capital = starting_capital;
        
        for trade in trades {
            current_capital += trade.profit_abs;
            
            if current_capital > peak {
                peak = current_capital;
            }
            
            let drawdown = (peak - current_capital) / peak;
            let drawdown_abs = peak - current_capital;
            
            if drawdown > max_dd {
                max_dd = drawdown;
                max_dd_abs = drawdown_abs;
            }
        }
        
        (max_dd, max_dd_abs)
    }
    
    /// Calculate Sharpe ratio (simplified)
    fn calculate_sharpe_ratio(returns: &[f64]) -> f64 {
        if returns.is_empty() {
            return 0.0;
        }
        
        let avg = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance = returns.iter()
            .map(|r| (r - avg).powi(2))
            .sum::<f64>() / returns.len() as f64;
        let std_dev = variance.sqrt();
        
        if std_dev == 0.0 {
            0.0
        } else {
            avg / std_dev
        }
    }
    
    /// Calculate Sortino ratio (simplified)
    fn calculate_sortino_ratio(returns: &[f64]) -> f64 {
        if returns.is_empty() {
            return 0.0;
        }
        
        let avg = returns.iter().sum::<f64>() / returns.len() as f64;
        let downside_returns: Vec<f64> = returns.iter()
            .filter(|&&r| r < 0.0)
            .copied()
            .collect();
        
        if downside_returns.is_empty() {
            return avg;
        }
        
        let downside_variance = downside_returns.iter()
            .map(|r| r.powi(2))
            .sum::<f64>() / downside_returns.len() as f64;
        let downside_std = downside_variance.sqrt();
        
        if downside_std == 0.0 {
            0.0
        } else {
            avg / downside_std
        }
    }
    
    /// Empty stats
    fn empty() -> Self {
        Self {
            total_trades: 0,
            winning_trades: 0,
            losing_trades: 0,
            win_rate: 0.0,
            total_profit: 0.0,
            total_profit_percent: 0.0,
            profit_factor: 0.0,
            avg_profit: 0.0,
            avg_win: 0.0,
            avg_loss: 0.0,
            max_drawdown: 0.0,
            max_drawdown_abs: 0.0,
            sharpe_ratio: 0.0,
            sortino_ratio: 0.0,
            expectancy: 0.0,
            avg_trade_duration: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backtest_stats_empty() {
        let stats = BacktestStats::calculate(&[], 1000.0);
        assert_eq!(stats.total_trades, 0);
        assert_eq!(stats.win_rate, 0.0);
    }

    #[test]
    fn test_backtest_stats_calculate() {
        let trades = vec![
            TradeRecord {
                pair: "BTC/USDT".to_string(),
                open_date: Utc::now(),
                close_date: Utc::now(),
                open_rate: Decimal::new(10000, 0),
                close_rate: Decimal::new(11000, 0),
                amount: Decimal::new(1, 0),
                profit_ratio: 0.1,
                profit_abs: 100.0,
                exit_reason: "roi".to_string(),
            },
        ];
        
        let stats = BacktestStats::calculate(&trades, 1000.0);
        assert_eq!(stats.total_trades, 1);
        assert_eq!(stats.winning_trades, 1);
        assert_eq!(stats.win_rate, 1.0);
    }
}
