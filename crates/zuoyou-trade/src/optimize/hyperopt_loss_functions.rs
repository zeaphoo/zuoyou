/// Hyperopt loss functions - mirrors Freqtrade's hyperopt_loss module
use rust_decimal::Decimal;
use tracing::debug;

/// Result from a hyperopt iteration
#[derive(Debug, Clone)]
pub struct HyperoptResult {
    pub total_profit: f64,
    pub total_trades: usize,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub max_drawdown: f64,
    pub avg_duration: f64,
    pub trade_count: usize,
    pub profit_factor: f64,
}

/// Default loss function - Profit Drawdown
pub fn loss_profit_drawdown(result: &HyperoptResult) -> f64 {
    if result.total_trades == 0 {
        return 1.0;
    }

    let profit_score = result.total_profit / 100.0;
    let drawdown_penalty = result.max_drawdown / 100.0;
    let trade_penalty = if result.total_trades < 10 { 0.5 } else { 1.0 };

    let loss = (1.0 - profit_score) * (1.0 + drawdown_penalty) / trade_penalty;
    loss.max(0.01)
}

/// Sharpe ratio loss function
pub fn loss_sharpe(result: &HyperoptResult) -> f64 {
    if result.avg_profit == 0.0 || result.win_rate == 0.0 {
        return 1.0;
    }

    let sharpe = result.avg_profit / (result.max_drawdown + 0.001);
    (1.0 - sharpe).max(0.01)
}

/// Sortino ratio loss function
pub fn loss_sortino(result: &HyperoptResult) -> f64 {
    if result.avg_profit == 0.0 {
        return 1.0;
    }

    let downside: f64 = result.avg_profit.min(0.0).abs();
    let sortino = if downside > 0.0 { result.avg_profit / downside } else { 10.0 };
    (1.0 - sortino / 10.0).max(0.01)
}

/// Calmar ratio loss function
pub fn loss_calmar(result: &HyperoptResult) -> f64 {
    if result.max_drawdown == 0.0 || result.total_profit == 0.0 {
        return 1.0;
    }

    let calmar = result.total_profit / result.max_drawdown;
    (1.0 - calmar / 10.0).max(0.01)
}

/// Max drawdown loss function
pub fn loss_max_drawdown(result: &HyperoptResult) -> f64 {
    (result.max_drawdown + 0.01).max(0.01)
}

/// Only profit loss function
pub fn loss_only_profit(result: &HyperoptResult) -> f64 {
    (1.0 - result.total_profit / 100.0).max(0.01)
}

/// Multi-metric loss function
pub fn loss_multi_metric(result: &HyperoptResult) -> f64 {
    let profit_weight = 0.4;
    let drawdown_weight = 0.3;
    let winrate_weight = 0.2;
    let duration_weight = 0.1;

    let profit_score = (result.total_profit / 100.0).clamp(0.0, 1.0);
    let drawdown_score = (1.0 - result.max_drawdown / 100.0).clamp(0.0, 1.0);
    let winrate_score = result.win_rate.clamp(0.0, 1.0);
    let duration_score = if result.avg_duration < 1440.0 { 1.0 } else { 0.5 };

    let combined = profit_weight * profit_score
        + drawdown_weight * drawdown_score
        + winrate_weight * winrate_score
        + duration_weight * duration_score;

    (1.0 - combined).max(0.01)
}

/// Short trade duration loss function
pub fn loss_short_trade_dur(result: &HyperoptResult) -> f64 {
    let duration_penalty = if result.avg_duration < 60.0 { 0.0 } else { result.avg_duration / 1440.0 };
    let profit_score = result.total_profit / 100.0;
    (1.0 - profit_score + duration_penalty * 0.1).max(0.01)
}

/// Relative max drawdown loss function
pub fn loss_max_drawdown_relative(result: &HyperoptResult) -> f64 {
    if result.total_profit == 0.0 {
        return 1.0;
    }
    let relative_dd = result.max_drawdown / result.total_profit;
    (relative_dd + 0.01).max(0.01)
}

/// Max drawdown per pair loss function
pub fn loss_max_drawdown_per_pair(result: &HyperoptResult) -> f64 {
    let pairs = result.trade_count.max(1);
    let dd_per_pair = result.max_drawdown / pairs as f64;
    (dd_per_pair + 0.01).max(0.01)
}
