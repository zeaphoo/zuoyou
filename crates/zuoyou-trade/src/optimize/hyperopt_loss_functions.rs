/// Hyperopt loss functions - mirrors Freqtrade's hyperopt_loss module
/// 
/// Each function mirrors the corresponding Freqtrade loss function:
/// - loss_profit_drawdown: mirrors ProfitDrawDownHyperOptLoss
/// - loss_sharpe: mirrors SharpeHyperOptLoss  
/// - loss_sortino: mirrors SortinoHyperOptLoss
/// - loss_calmar: mirrors CalmarHyperOptLoss
/// - loss_max_drawdown: mirrors MaxDrawDownHyperOptLoss
/// - loss_only_profit: mirrors OnlyProfitHyperOptLoss
/// - loss_multi_metric: mirrors MultiMetricHyperOptLoss
/// - loss_short_trade_dur: mirrors ShortTradeDurHyperOptLoss
/// - loss_max_drawdown_relative: mirrors MaxDrawDownRelativeHyperOptLoss
/// - loss_max_drawdown_per_pair: mirrors MaxDrawDownPerPairHyperOptLoss

/// Result from a hyperopt iteration
#[derive(Debug, Clone)]
pub struct SimpleHyperoptResult {
    pub total_profit: f64,
    pub total_trades: usize,
    pub avg_profit: f64,
    pub win_rate: f64,
    pub max_drawdown: f64,
    pub avg_duration: f64,
    pub trade_count: usize,
    pub profit_factor: f64,
}

// ============================================================================
/// Default HyperOptLoss (SampleHyperOptLoss)
/// Mirrors freqtrade/templates/sample_hyperopt_loss.py
// ============================================================================

// TARGET_TRADES: set to suit your number concurrent trades so it's realistic to the number of days
const TARGET_TRADES: f64 = 600.0;
// EXPECTED_MAX_PROFIT: assumed to be expected avg profit * expected trade count
// For example, for 0.35% avg per trade (or 0.0035 as ratio) and 1100 trades,
// self.expected_max_profit = 3.85. Note, this is ratio.
const EXPECTED_MAX_PROFIT: f64 = 3.0;
// MAX_ACCEPTED_TRADE_DURATION: max average trade duration in minutes
const MAX_ACCEPTED_TRADE_DURATION: f64 = 300.0;

/// Sample HyperOptLoss - Freqtrade's default loss function
/// 
/// Formula:
/// trade_loss = 1 - 0.25 * exp(-((trade_count - TARGET_TRADES)^2) / 10^5.8)
/// profit_loss = max(0, 1 - total_profit / EXPECTED_MAX_PROFIT)
/// duration_loss = 0.4 * min(trade_duration / MAX_ACCEPTED_TRADE_DURATION, 1)
/// result = trade_loss + profit_loss + duration_loss
pub fn loss_default(result: &SimpleHyperoptResult) -> f64 {
    let trade_count = result.total_trades as f64;

    // Trade count loss: approaches 1.0 as trade count approaches TARGET_TRADES
    let trade_loss = 1.0 - 0.25 * (-((trade_count - TARGET_TRADES).powi(2)) / 10f64.powf(5.8)).exp();

    // Profit loss: 0 when profit exceeds EXPECTED_MAX_PROFIT, increases linearly below
    let profit_loss = (1.0 - result.total_profit / EXPECTED_MAX_PROFIT).max(0.0);

    // Duration loss: penalizes long average trade durations
    let duration_loss = 0.4 * (result.avg_duration / MAX_ACCEPTED_TRADE_DURATION).min(1.0);

    trade_loss + profit_loss + duration_loss
}

// ============================================================================
/// ProfitDrawDown HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_profit_drawdown.py
// ============================================================================

// Smaller numbers penalize drawdowns more severely
const DRAWDOWN_MULT: f64 = 0.075;

/// ProfitDrawDown HyperOptLoss
/// 
/// Formula:
/// return -1 * (total_profit - (relative_account_drawdown * total_profit) * (1 - DRAWDOWN_MULT))
/// = -total_profit * (1 - relative_account_drawdown * (1 - DRAWDOWN_MULT))
pub fn loss_profit_drawdown(result: &SimpleHyperoptResult) -> f64 {
    let total_profit = result.total_profit;
    let relative_drawdown = result.max_drawdown / 100.0; // Convert from percentage

    // If drawdown is 0, the penalty is 0
    let drawdown_penalty = relative_drawdown * (1.0 - DRAWDOWN_MULT);

    // Negated because we want to minimize loss (higher profit = lower loss)
    -(total_profit - drawdown_penalty * total_profit)
}

// ============================================================================
/// Sharpe HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_sharpe.py
// ============================================================================

/// Sharpe HyperOptLoss
/// 
/// Returns negative Sharpe ratio (since hyperopt minimizes)
/// Formula: return -sharpe_ratio
pub fn loss_sharpe(result: &SimpleHyperoptResult) -> f64 {
    if result.avg_profit == 0.0 || result.max_drawdown == 0.0 {
        return 0.0;
    }

    // Approximate Sharpe ratio from profit / drawdown
    let sharpe = result.total_profit / result.max_drawdown;
    -sharpe // Negated: higher Sharpe = lower loss
}

// ============================================================================
/// Sortino HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_sortino.py
// ============================================================================

/// Sortino HyperOptLoss
/// 
/// Returns negative Sortino ratio
pub fn loss_sortino(result: &SimpleHyperoptResult) -> f64 {
    if result.avg_profit == 0.0 {
        return 0.0;
    }

    // Approximate Sortino: average profit / downside deviation
    let downside = result.avg_profit.min(0.0).abs();
    let sortino = if downside > 0.0 {
        result.avg_profit / downside
    } else {
        // No losing trades - very good
        10.0
    };

    -sortino // Negated: higher Sortino = lower loss
}

// ============================================================================
/// Calmar HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_calmar.py
// ============================================================================

/// Calmar HyperOptLoss
/// 
/// Formula: return -calmar_ratio
/// calmar_ratio = total_profit / max_drawdown
pub fn loss_calmar(result: &SimpleHyperoptResult) -> f64 {
    if result.total_profit == 0.0 || result.max_drawdown == 0.0 {
        return 0.0;
    }

    let calmar = result.total_profit / result.max_drawdown;
    -calmar // Negated: higher Calmar = lower loss
}

// ============================================================================
/// Max Drawdown HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_max_drawdown.py
// ============================================================================

/// MaxDrawdown HyperOptLoss
/// 
/// Simply minimizes drawdown
/// Formula: return max_drawdown
pub fn loss_max_drawdown(result: &SimpleHyperoptResult) -> f64 {
    result.max_drawdown
}

// ============================================================================
/// Only Profit HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_onlyprofit.py
// ============================================================================

/// OnlyProfit HyperOptLoss
/// 
/// Only considers total profit
/// Formula: return -total_profit
pub fn loss_only_profit(result: &SimpleHyperoptResult) -> f64 {
    -result.total_profit
}

// ============================================================================
/// Multi-Metric HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_multi_metric.py
// ============================================================================

/// MultiMetric HyperOptLoss
/// 
/// Weighted combination of multiple metrics:
/// - Profit ratio weight: 0.4
/// - Drawdown weight: 0.3
/// - Win rate weight: 0.2
/// - Trade duration weight: 0.1
pub fn loss_multi_metric(result: &SimpleHyperoptResult) -> f64 {
    let profit_weight = 0.4;
    let drawdown_weight = 0.3;
    let winrate_weight = 0.2;
    let duration_weight = 0.1;

    // Profit score (normalized)
    let profit_score = (result.total_profit / EXPECTED_MAX_PROFIT).clamp(0.0, 1.0);

    // Drawdown score (lower is better, inverted)
    let drawdown_score = (1.0 - result.max_drawdown / 100.0).clamp(0.0, 1.0);

    // Win rate score
    let winrate_score = result.win_rate.clamp(0.0, 1.0);

    // Duration score (shorter is better)
    let duration_score = if result.avg_duration < MAX_ACCEPTED_TRADE_DURATION {
        1.0
    } else {
        0.5
    };

    let combined = profit_weight * profit_score
        + drawdown_weight * drawdown_score
        + winrate_weight * winrate_score
        + duration_weight * duration_score;

    // Negated: higher combined = lower loss
    -combined
}

// ============================================================================
/// Short Trade Duration HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_short_trade_dur.py
// ============================================================================

/// ShortTradeDur HyperOptLoss
/// 
/// Penalizes long trade durations
pub fn loss_short_trade_dur(result: &SimpleHyperoptResult) -> f64 {
    let duration_penalty = if result.avg_duration < 60.0 {
        0.0
    } else {
        result.avg_duration / 1440.0 // Normalized to day
    };

    let profit_score = result.total_profit / EXPECTED_MAX_PROFIT;

    (1.0 - profit_score + duration_penalty * 0.1).max(0.01)
}

// ============================================================================
/// Relative Max Drawdown HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_max_drawdown_relative.py
// ============================================================================

/// MaxDrawdownRelative HyperOptLoss
/// 
/// Minimizes relative drawdown (drawdown / profit)
pub fn loss_max_drawdown_relative(result: &SimpleHyperoptResult) -> f64 {
    if result.total_profit == 0.0 {
        return 1.0;
    }
    let relative_dd = result.max_drawdown / result.total_profit;
    relative_dd.max(0.01)
}

// ============================================================================
/// Max Drawdown Per Pair HyperOptLoss
/// Mirrors freqtrade/optimize/hyperopt_loss/hyperopt_loss_max_drawdown_per_pair.py
// ============================================================================

/// MaxDrawdownPerPair HyperOptLoss
/// 
/// Minimizes drawdown normalized by trade count (proxy for pairs)
pub fn loss_max_drawdown_per_pair(result: &SimpleHyperoptResult) -> f64 {
    let pairs = result.trade_count.max(1);
    let dd_per_pair = result.max_drawdown / pairs as f64;
    dd_per_pair.max(0.01)
}

// ============================================================================
/// Loss function type alias for easy selection
// ============================================================================

/// Type alias for a loss function
pub type LossFn = fn(&SimpleHyperoptResult) -> f64;

/// Get loss function by name
pub fn get_loss_function(name: &str) -> Option<LossFn> {
    match name {
        "default" | "SampleHyperOptLoss" => Some(loss_default),
        "profit_drawdown" | "ProfitDrawDownHyperOptLoss" => Some(loss_profit_drawdown),
        "sharpe" | "SharpeHyperOptLoss" => Some(loss_sharpe),
        "sortino" | "SortinoHyperOptLoss" => Some(loss_sortino),
        "calmar" | "CalmarHyperOptLoss" => Some(loss_calmar),
        "max_drawdown" | "MaxDrawDownHyperOptLoss" => Some(loss_max_drawdown),
        "only_profit" | "OnlyProfitHyperOptLoss" => Some(loss_only_profit),
        "multi_metric" | "MultiMetricHyperOptLoss" => Some(loss_multi_metric),
        "short_trade_dur" | "ShortTradeDurHyperOptLoss" => Some(loss_short_trade_dur),
        "max_drawdown_relative" | "MaxDrawDownRelativeHyperOptLoss" => Some(loss_max_drawdown_relative),
        "max_drawdown_per_pair" | "MaxDrawDownPerPairHyperOptLoss" => Some(loss_max_drawdown_per_pair),
        _ => None,
    }
}

/// Get list of all available loss function names
pub fn available_loss_functions() -> Vec<&'static str> {
    vec![
        "default",
        "profit_drawdown",
        "sharpe",
        "sortino",
        "calmar",
        "max_drawdown",
        "only_profit",
        "multi_metric",
        "short_trade_dur",
        "max_drawdown_relative",
        "max_drawdown_per_pair",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_result(profit: f64, trades: usize, drawdown: f64, duration: f64, win_rate: f64) -> SimpleHyperoptResult {
        SimpleHyperoptResult {
            total_profit: profit,
            total_trades: trades,
            avg_profit: profit / trades.max(1) as f64,
            win_rate,
            max_drawdown: drawdown,
            avg_duration: duration,
            trade_count: trades,
            profit_factor: 1.5,
        }
    }

    #[test]
    fn test_loss_default_good_result() {
        let result = make_result(2.0, 600, 5.0, 120.0, 0.55);
        let loss = loss_default(&result);
        // Good result: high trades, good profit, low drawdown
        // trade_loss + profit_loss + duration_loss > 0 always, just verify no NaN
        assert!(loss.is_finite() && loss > 0.0);
    }

    #[test]
    fn test_loss_default_bad_result() {
        let result = make_result(-1.0, 10, 20.0, 600.0, 0.30);
        let loss = loss_default(&result);
        // Bad result: negative profit, few trades, high drawdown
        assert!(loss > 1.0);
    }

    #[test]
    fn test_loss_profit_drawdown() {
        let result = make_result(5.0, 100, 10.0, 60.0, 0.55);
        let loss = loss_profit_drawdown(&result);
        // Higher profit = lower loss
        assert!(loss < 0.0); // Negated profit
    }

    #[test]
    fn test_loss_sharpe() {
        let result = make_result(5.0, 100, 10.0, 60.0, 0.55);
        let loss = loss_sharpe(&result);
        // Positive profit / positive drawdown = negative loss
        assert!(loss < 0.0);
    }

    #[test]
    fn test_loss_max_drawdown() {
        let result = make_result(5.0, 100, 10.0, 60.0, 0.55);
        let loss = loss_max_drawdown(&result);
        assert!((loss - 10.0).abs() < 0.001);
    }

    #[test]
    fn test_loss_only_profit() {
        let result = make_result(5.0, 100, 10.0, 60.0, 0.55);
        let loss = loss_only_profit(&result);
        assert!((loss - (-5.0)).abs() < 0.001);
    }

    #[test]
    fn test_loss_function_lookup() {
        assert!(get_loss_function("default").is_some());
        assert!(get_loss_function("sharpe").is_some());
        assert!(get_loss_function("nonexistent").is_none());
    }

    #[test]
    fn test_available_loss_functions() {
        let fns = available_loss_functions();
        assert!(!fns.is_empty());
        assert!(fns.contains(&"default"));
        assert!(fns.contains(&"sharpe"));
    }
}
