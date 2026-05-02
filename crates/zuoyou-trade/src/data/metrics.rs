/// Data metrics - mirrors Freqtrade's metrics
use crate::errors::Result;
use rust_decimal::Decimal;
use std::collections::HashMap;
use tracing::debug;

/// Trading metrics
#[derive(Debug, Clone)]
pub struct TradingMetrics {
    pub total_profit: Decimal,
    pub total_profit_pct: Decimal,
    pub trades_count: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
    pub avg_duration_minutes: f64,
    pub max_drawdown: Decimal,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub calmar_ratio: f64,
}

/// Calculate trading metrics
pub fn calculate_metrics(profits: &[Decimal], durations: &[i64], initial_balance: Decimal) -> TradingMetrics {
    let total_profit: Decimal = profits.iter().sum();
    let total_profit_pct = if initial_balance > Decimal::ZERO {
        total_profit / initial_balance * Decimal::from(100)
    } else {
        Decimal::ZERO
    };

    let winning: Vec<_> = profits.iter().filter(|p| **p >= Decimal::ZERO).collect();
    let losing: Vec<_> = profits.iter().filter(|p| **p < Decimal::ZERO).collect();
    let win_rate = if !profits.is_empty() { winning.len() as f64 / profits.len() as f64 } else { 0.0 };

    let avg_duration = if !durations.is_empty() {
        durations.iter().sum::<i64>() as f64 / durations.len() as f64
    } else {
        0.0
    };

    // Simple Sharpe ratio calculation
    let avg_profit = if !profits.is_empty() { total_profit / Decimal::from(profits.len()) } else { Decimal::ZERO };
    let variance: Decimal = profits.iter().map(|p| (*p - avg_profit) * (*p - avg_profit)).sum();
    let std_dev = if !profits.is_empty() { Decimal::try_from(f64::try_from(variance / Decimal::from(profits.len())).unwrap_or(0.0).sqrt()).unwrap_or(Decimal::ZERO) } else { Decimal::ZERO };
    let sharpe_ratio = if std_dev > Decimal::ZERO {
        f64::try_from(avg_profit / std_dev).unwrap_or(0.0)
    } else {
        0.0
    };

    debug!("Metrics: profit={}, win_rate={:.1}%, sharpe={:.2}", total_profit, win_rate * 100.0, sharpe_ratio);

    TradingMetrics {
        total_profit,
        total_profit_pct,
        trades_count: profits.len(),
        winning_trades: winning.len(),
        losing_trades: losing.len(),
        win_rate,
        avg_duration_minutes: avg_duration,
        max_drawdown: Decimal::ZERO,
        sharpe_ratio,
        sortino_ratio: sharpe_ratio,
        calmar_ratio: sharpe_ratio,
    }
}
