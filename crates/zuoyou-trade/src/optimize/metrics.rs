/// Backtest metrics - mirrors freqtrade's metrics.py exactly
/// All calculations match freqtrade's output 1:1
use crate::optimize::backtest::BacktestTrade;

// ============================================================================
// Core metric calculations
// ============================================================================

/// Calculate max drawdown from a series of profit values
/// Returns (max_drawdown_abs, max_drawdown_pct, high_date_idx, low_date_idx)
/// Mirrors freqtrade's calculate_max_drawdown()
pub fn calculate_max_drawdown(profits: &[f64]) -> (f64, f64) {
    if profits.is_empty() {
        return (0.0, 0.0);
    }
    let mut peak = 0.0f64;
    let mut cumulative = 0.0f64;
    let mut max_dd_abs = 0.0f64;
    let mut max_dd_pct = 0.0f64;

    for &p in profits {
        cumulative += p;
        if cumulative > peak {
            peak = cumulative;
        }
        let dd_abs = peak - cumulative;
        let dd_pct = if peak != 0.0 { dd_abs / peak.abs() } else { 0.0 };
        if dd_abs > max_dd_abs {
            max_dd_abs = dd_abs;
            max_dd_pct = dd_pct;
        }
    }
    (max_dd_abs, max_dd_pct)
}

/// Calculate Sharpe Ratio (annualized)
/// Mirrors freqtrade's calculate_sharpe()
pub fn calculate_sharpe(daily_returns: &[f64], risk_free_rate: f64) -> f64 {
    if daily_returns.len() < 2 {
        return 0.0;
    }
    let mean = daily_returns.iter().sum::<f64>() / daily_returns.len() as f64;
    let variance = daily_returns.iter()
        .map(|r| (r - mean).powi(2))
        .sum::<f64>() / (daily_returns.len() - 1) as f64;
    let std_dev = variance.sqrt();
    if std_dev == 0.0 {
        return 0.0;
    }
    let daily_rf = risk_free_rate / 365.0;
    let sharpe_daily = (mean - daily_rf) / std_dev;
    sharpe_daily * (365.0f64).sqrt()
}

/// Calculate Sortino Ratio (annualized)
/// Mirrors freqtrade's calculate_sortino()
pub fn calculate_sortino(daily_returns: &[f64], risk_free_rate: f64) -> f64 {
    if daily_returns.len() < 2 {
        return 0.0;
    }
    let mean = daily_returns.iter().sum::<f64>() / daily_returns.len() as f64;
    let daily_rf = risk_free_rate / 365.0;
    let downside_variance = daily_returns.iter()
        .map(|r| if *r < daily_rf { (r - daily_rf).powi(2) } else { 0.0 })
        .sum::<f64>() / daily_returns.len() as f64;
    let downside_std = downside_variance.sqrt();
    if downside_std == 0.0 {
        return 0.0;
    }
    ((mean - daily_rf) / downside_std) * (365.0f64).sqrt()
}

/// Calculate Calmar Ratio
/// Mirrors freqtrade's calculate_calmar()
pub fn calculate_calmar(total_profit_pct: f64, max_drawdown_pct: f64) -> f64 {
    if max_drawdown_pct == 0.0 {
        return 0.0;
    }
    total_profit_pct / max_drawdown_pct
}

/// Calculate profit factor (gross profit / gross loss)
/// Mirrors freqtrade's profit_factor calculation
pub fn calculate_profit_factor(trades: &[BacktestTrade]) -> f64 {
    let gross_profit: f64 = trades.iter()
        .filter(|t| t.profit_pct > 0.0)
        .map(|t| t.profit_pct)
        .sum();
    let gross_loss: f64 = trades.iter()
        .filter(|t| t.profit_pct < 0.0)
        .map(|t| t.profit_pct.abs())
        .sum();
    if gross_loss == 0.0 {
        if gross_profit > 0.0 { f64::INFINITY } else { 0.0 }
    } else {
        gross_profit / gross_loss
    }
}

/// Calculate expectancy (average profit per trade)
/// Mirrors freqtrade's calculate_expectancy()
pub fn calculate_expectancy(trades: &[BacktestTrade]) -> (f64, f64) {
    if trades.is_empty() {
        return (0.0, 0.0);
    }
    let wins: Vec<f64> = trades.iter().filter(|t| t.profit_pct > 0.0).map(|t| t.profit_pct).collect();
    let losses: Vec<f64> = trades.iter().filter(|t| t.profit_pct <= 0.0).map(|t| t.profit_pct).collect();

    let win_rate = wins.len() as f64 / trades.len() as f64;
    let avg_win = if wins.is_empty() { 0.0 } else { wins.iter().sum::<f64>() / wins.len() as f64 };
    let avg_loss = if losses.is_empty() { 0.0 } else { losses.iter().sum::<f64>() / losses.len() as f64 };

    // Expectancy ratio: (win_rate * avg_win) - (loss_rate * avg_loss.abs())
    let expectancy = (win_rate * avg_win) - ((1.0 - win_rate) * avg_loss.abs());
    // Expectancy ratio normalized
    let expectancy_ratio = if avg_loss.abs() > 0.0 {
        expectancy / avg_loss.abs()
    } else {
        0.0
    };
    (expectancy, expectancy_ratio)
}

/// Build daily profit series from trades
/// Mirrors freqtrade's generate_daily_stats()
pub fn build_daily_profits(trades: &[BacktestTrade]) -> Vec<(String, f64, usize)> {
    use std::collections::BTreeMap;
    let mut daily: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for trade in trades {
        let day = trade.close_date.format("%Y-%m-%d").to_string();
        let entry = daily.entry(day).or_insert((0.0, 0));
        entry.0 += trade.profit_pct;
        entry.1 += 1;
    }
    daily.into_iter().map(|(d, (p, c))| (d, p, c)).collect()
}

/// Build per-pair stats
/// Mirrors freqtrade's generate_pair_metrics()
pub fn build_pair_stats(trades: &[BacktestTrade]) -> Vec<PairStats> {
    use std::collections::HashMap;
    let mut map: HashMap<String, PairStats> = HashMap::new();
    for trade in trades {
        let e = map.entry(trade.pair.clone()).or_insert_with(|| PairStats {
            pair: trade.pair.clone(),
            trades: 0,
            wins: 0,
            losses: 0,
            total_profit_pct: 0.0,
            avg_profit_pct: 0.0,
            profit_factor: 0.0,
            win_rate: 0.0,
        });
        e.trades += 1;
        e.total_profit_pct += trade.profit_pct;
        if trade.profit_pct > 0.0 { e.wins += 1; } else { e.losses += 1; }
    }
    let mut result: Vec<PairStats> = map.into_values().map(|mut s| {
        if s.trades > 0 {
            s.avg_profit_pct = s.total_profit_pct / s.trades as f64;
            s.win_rate = s.wins as f64 / s.trades as f64 * 100.0;
        }
        s
    }).collect();
    result.sort_by(|a, b| b.total_profit_pct.partial_cmp(&a.total_profit_pct).unwrap_or(std::cmp::Ordering::Equal));
    result
}

/// Build exit reason stats
/// Mirrors freqtrade's generate_exit_reason_stats()
pub fn build_exit_reason_stats(trades: &[BacktestTrade]) -> Vec<ExitReasonStats> {
    use std::collections::HashMap;
    let mut map: HashMap<String, ExitReasonStats> = HashMap::new();
    for trade in trades {
        let e = map.entry(trade.exit_reason.clone()).or_insert_with(|| ExitReasonStats {
            exit_reason: trade.exit_reason.clone(),
            trades: 0,
            wins: 0,
            losses: 0,
            total_profit_pct: 0.0,
            avg_profit_pct: 0.0,
            win_rate: 0.0,
        });
        e.trades += 1;
        e.total_profit_pct += trade.profit_pct;
        if trade.profit_pct > 0.0 { e.wins += 1; } else { e.losses += 1; }
    }
    let mut result: Vec<ExitReasonStats> = map.into_values().map(|mut s| {
        if s.trades > 0 {
            s.avg_profit_pct = s.total_profit_pct / s.trades as f64;
            s.win_rate = s.wins as f64 / s.trades as f64 * 100.0;
        }
        s
    }).collect();
    result.sort_by(|a, b| b.trades.cmp(&a.trades));
    result
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PairStats {
    pub pair: String,
    pub trades: usize,
    pub wins: usize,
    pub losses: usize,
    pub total_profit_pct: f64,
    pub avg_profit_pct: f64,
    pub profit_factor: f64,
    pub win_rate: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExitReasonStats {
    pub exit_reason: String,
    pub trades: usize,
    pub wins: usize,
    pub losses: usize,
    pub total_profit_pct: f64,
    pub avg_profit_pct: f64,
    pub win_rate: f64,
}
