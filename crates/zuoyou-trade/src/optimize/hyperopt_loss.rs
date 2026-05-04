/// Advanced Hyperopt loss functions
/// Multiple loss function implementations for strategy optimization
use serde::{Serialize, Deserialize};
use tracing::debug;

/// Loss function result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LossResult {
    /// Loss value (lower is better)
    pub loss: f64,
    /// Detailed metrics
    pub metrics: LossMetrics,
    /// Penalized (if constraints violated)
    pub is_penalized: bool,
    /// Penalty reason
    pub penalty_reason: Option<String>,
}

/// Detailed loss metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LossMetrics {
    /// Total profit percentage
    pub total_profit_pct: f64,
    /// Win rate percentage
    pub win_rate: f64,
    /// Total number of trades
    pub total_trades: usize,
    /// Profitable trades
    pub profitable_trades: usize,
    /// Losing trades
    pub losing_trades: usize,
    /// Average profit per trade
    pub avg_profit: f64,
    /// Average loss per trade
    pub avg_loss: f64,
    /// Maximum drawdown percentage
    pub max_drawdown_pct: f64,
    /// Sharpe ratio
    pub sharpe_ratio: Option<f64>,
    /// Sortino ratio
    pub sortino_ratio: Option<f64>,
    /// Profit factor
    pub profit_factor: f64,
    /// Expectancy
    pub expectancy: f64,
    /// Average trade duration (minutes)
    pub avg_duration_mins: f64,
    /// Best trade percentage
    pub best_trade_pct: f64,
    /// Worst trade percentage
    pub worst_trade_pct: f64,
}

/// Hyperopt loss function trait
pub trait HyperoptLossFunction: Send + Sync {
    /// Calculate loss value
    fn calculate(&self, metrics: &LossMetrics) -> LossResult;
    
    /// Get loss function name
    fn name(&self) -> &str;
    
    /// Get loss function description
    fn description(&self) -> &str;
    
    /// Whether lower loss is better
    fn lower_is_better(&self) -> bool {
        true
    }
}

/// Default Loss Function
/// Balanced approach considering profit, win rate, and drawdown
pub struct DefaultLossFunction;

impl HyperoptLossFunction for DefaultLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        // Profit score (higher profit = lower score)
        let profit_score = if metrics.total_profit_pct > 0.0 {
            1.0 / (1.0 + metrics.total_profit_pct / 100.0)
        } else {
            2.0 + (-metrics.total_profit_pct / 100.0)
        };

        // Win rate score (higher win rate = lower score)
        let win_rate_score = 1.0 - (metrics.win_rate / 100.0);

        // Drawdown score (lower drawdown = lower score)
        let drawdown_score = metrics.max_drawdown_pct / 100.0;

        // Trade count penalty (too few trades = higher score)
        let trade_penalty = if metrics.total_trades < 30 {
            (30 - metrics.total_trades) as f64 * 0.05
        } else {
            0.0
        };

        // Profit factor score
        let profit_factor_score = if metrics.profit_factor > 1.0 {
            1.0 / metrics.profit_factor
        } else {
            2.0 - metrics.profit_factor
        };

        // Weighted combination
        let loss = profit_score * 0.35
            + win_rate_score * 0.20
            + drawdown_score * 0.25
            + profit_factor_score * 0.15
            + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "DefaultLossFunction"
    }

    fn description(&self) -> &str {
        "Balanced loss function considering profit (35%), drawdown (25%), win rate (20%), and profit factor (15%)"
    }
}

/// Sharpe Ratio Loss Function
/// Optimizes for risk-adjusted returns
pub struct SharpeRatioLossFunction;

impl HyperoptLossFunction for SharpeRatioLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        let sharpe = if let Some(sharpe_ratio) = metrics.sharpe_ratio {
            sharpe_ratio
        } else {
            // Approximate Sharpe ratio
            if metrics.max_drawdown_pct > 0.0 {
                metrics.total_profit_pct / metrics.max_drawdown_pct
            } else {
                0.0
            }
        };

        // Higher Sharpe = lower loss
        let sharpe_score = if sharpe > 0.0 {
            1.0 / (1.0 + sharpe)
        } else {
            2.0 + (-sharpe)
        };

        // Trade count penalty
        let trade_penalty = if metrics.total_trades < 30 {
            (30 - metrics.total_trades) as f64 * 0.05
        } else {
            0.0
        };

        let loss = sharpe_score + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "SharpeRatioLossFunction"
    }

    fn description(&self) -> &str {
        "Optimizes for risk-adjusted returns using Sharpe ratio"
    }
}

/// Sortino Ratio Loss Function
/// Similar to Sharpe but only penalizes downside volatility
pub struct SortinoRatioLossFunction;

impl HyperoptLossFunction for SortinoRatioLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        let sortino = if let Some(sortino_ratio) = metrics.sortino_ratio {
            sortino_ratio
        } else {
            // Approximate Sortino ratio
            if metrics.avg_loss > 0.0 && metrics.losing_trades > 0 {
                metrics.avg_profit / metrics.avg_loss
            } else {
                1.0
            }
        };

        let sortino_score = if sortino > 1.0 {
            1.0 / sortino
        } else {
            2.0 - sortino
        };

        // Trade count penalty
        let trade_penalty = if metrics.total_trades < 30 {
            (30 - metrics.total_trades) as f64 * 0.05
        } else {
            0.0
        };

        let loss = sortino_score + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "SortinoRatioLossFunction"
    }

    fn description(&self) -> &str {
        "Optimizes for downside risk-adjusted returns using Sortino ratio"
    }
}

/// Profit Drawdown Ratio Loss Function
/// Maximizes profit while minimizing drawdown
pub struct ProfitDrawdownLossFunction;

impl HyperoptLossFunction for ProfitDrawdownLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        // Profit/Drawdown ratio
        let pd_ratio = if metrics.max_drawdown_pct > 0.0 {
            metrics.total_profit_pct / metrics.max_drawdown_pct
        } else if metrics.total_profit_pct > 0.0 {
            f64::INFINITY
        } else {
            0.0
        };

        let pd_score = if pd_ratio > 0.0 && pd_ratio.is_finite() {
            1.0 / (1.0 + pd_ratio)
        } else if pd_ratio.is_infinite() {
            0.0
        } else {
            2.0
        };

        // Win rate component
        let win_rate_score = 1.0 - (metrics.win_rate / 100.0);

        // Trade count penalty
        let trade_penalty = if metrics.total_trades < 30 {
            (30 - metrics.total_trades) as f64 * 0.05
        } else {
            0.0
        };

        let loss = pd_score * 0.7 + win_rate_score * 0.3 + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "ProfitDrawdownLossFunction"
    }

    fn description(&self) -> &str {
        "Maximizes profit/drawdown ratio (70%) with win rate component (30%)"
    }
}

/// Win Rate Loss Function
/// Focuses on maximizing win rate
pub struct WinRateLossFunction;

impl HyperoptLossFunction for WinRateLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        let win_rate_score = 1.0 - (metrics.win_rate / 100.0);

        // Profit must be positive
        let profit_penalty = if metrics.total_profit_pct <= 0.0 {
            1.0
        } else {
            0.0
        };

        // Trade count penalty
        let trade_penalty = if metrics.total_trades < 50 {
            (50 - metrics.total_trades) as f64 * 0.03
        } else {
            0.0
        };

        let loss = win_rate_score * 0.8 + profit_penalty + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: profit_penalty > 0.0 || trade_penalty > 0.0,
            penalty_reason: if profit_penalty > 0.0 {
                Some("Negative or zero profit".to_string())
            } else if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "WinRateLossFunction"
    }

    fn description(&self) -> &str {
        "Focuses on maximizing win rate (80%) with profit requirement"
    }
}

/// Profit Only Loss Function
/// Maximizes total profit regardless of other metrics
pub struct ProfitOnlyLossFunction;

impl HyperoptLossFunction for ProfitOnlyLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        let profit_score = if metrics.total_profit_pct > 0.0 {
            1.0 / (1.0 + metrics.total_profit_pct / 100.0)
        } else {
            2.0 + (-metrics.total_profit_pct / 100.0)
        };

        // Light trade count penalty
        let trade_penalty = if metrics.total_trades < 10 {
            (10 - metrics.total_trades) as f64 * 0.1
        } else {
            0.0
        };

        let loss = profit_score + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "ProfitOnlyLossFunction"
    }

    fn description(&self) -> &str {
        "Maximizes total profit with minimal trade count requirement"
    }
}

/// Conservative Loss Function
/// Prioritizes low drawdown and high win rate
pub struct ConservativeLossFunction;

impl HyperoptLossFunction for ConservativeLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        // Drawdown is most important
        let drawdown_score = (metrics.max_drawdown_pct / 100.0).powi(2);

        // Win rate
        let win_rate_score = 1.0 - (metrics.win_rate / 100.0);

        // Profit factor
        let profit_factor_score = if metrics.profit_factor > 1.5 {
            0.0
        } else if metrics.profit_factor > 1.0 {
            1.0 - (metrics.profit_factor - 1.0) / 0.5
        } else {
            2.0 - metrics.profit_factor
        };

        // Trade count penalty (stricter)
        let trade_penalty = if metrics.total_trades < 50 {
            (50 - metrics.total_trades) as f64 * 0.04
        } else {
            0.0
        };

        let loss = drawdown_score * 0.50
            + win_rate_score * 0.30
            + profit_factor_score * 0.20
            + trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "ConservativeLossFunction"
    }

    fn description(&self) -> &str {
        "Conservative: drawdown (50%), win rate (30%), profit factor (20%)"
    }
}

/// Aggressive Loss Function
/// Maximizes profit with higher risk tolerance
pub struct AggressiveLossFunction;

impl HyperoptLossFunction for AggressiveLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        // Profit is most important
        let profit_score = if metrics.total_profit_pct > 0.0 {
            1.0 / (1.0 + metrics.total_profit_pct / 100.0).ln()
        } else {
            2.0 + (-metrics.total_profit_pct / 100.0)
        };

        // Expectancy
        let expectancy_score = if metrics.expectancy > 0.0 {
            1.0 / (1.0 + metrics.expectancy)
        } else {
            2.0 + (-metrics.expectancy)
        };

        // Light drawdown penalty
        let drawdown_penalty = if metrics.max_drawdown_pct > 30.0 {
            (metrics.max_drawdown_pct - 30.0) / 100.0
        } else {
            0.0
        };

        let loss = profit_score * 0.60
            + expectancy_score * 0.30
            + drawdown_penalty * 0.10;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: drawdown_penalty > 0.0,
            penalty_reason: if drawdown_penalty > 0.0 {
                Some(format!("Excessive drawdown: {:.2}%", metrics.max_drawdown_pct))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        "AggressiveLossFunction"
    }

    fn description(&self) -> &str {
        "Aggressive: profit (60%), expectancy (30%), light drawdown penalty (10%)"
    }
}

/// Loss function registry
pub struct LossFunctionRegistry {
    functions: std::collections::HashMap<String, Box<dyn HyperoptLossFunction>>,
}

impl Default for LossFunctionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl LossFunctionRegistry {
    /// Create new registry with default loss functions
    pub fn new() -> Self {
        let mut registry = Self {
            functions: std::collections::HashMap::new(),
        };

        // Register built-in loss functions
        registry.register(Box::new(DefaultLossFunction));
        registry.register(Box::new(SharpeRatioLossFunction));
        registry.register(Box::new(SortinoRatioLossFunction));
        registry.register(Box::new(ProfitDrawdownLossFunction));
        registry.register(Box::new(WinRateLossFunction));
        registry.register(Box::new(ProfitOnlyLossFunction));
        registry.register(Box::new(ConservativeLossFunction));
        registry.register(Box::new(AggressiveLossFunction));

        registry
    }

    /// Register a loss function
    pub fn register(&mut self, func: Box<dyn HyperoptLossFunction>) {
        let name = func.name().to_string();
        debug!("Registered loss function: {}", name);
        self.functions.insert(name, func);
    }

    /// Get loss function by name
    pub fn get(&self, name: &str) -> Option<&dyn HyperoptLossFunction> {
        self.functions.get(name).map(|f| f.as_ref())
    }

    /// Get all registered function names
    pub fn get_names(&self) -> Vec<&str> {
        self.functions.keys().map(|s| s.as_str()).collect()
    }

    /// List all registered functions with descriptions
    pub fn list_functions(&self) -> Vec<(String, String)> {
        self.functions
            .iter()
            .map(|(name, func)| (name.clone(), func.description().to_string()))
            .collect()
    }
}

/// Loss function builder for creating custom loss functions
pub struct LossFunctionBuilder {
    name: String,
    description: String,
    profit_weight: f64,
    win_rate_weight: f64,
    drawdown_weight: f64,
    profit_factor_weight: f64,
    sharpe_weight: f64,
    min_trades: usize,
}

impl LossFunctionBuilder {
    /// Create new builder
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            description: String::new(),
            profit_weight: 0.0,
            win_rate_weight: 0.0,
            drawdown_weight: 0.0,
            profit_factor_weight: 0.0,
            sharpe_weight: 0.0,
            min_trades: 30,
        }
    }

    /// Set description
    pub fn description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    /// Set profit weight
    pub fn profit_weight(mut self, weight: f64) -> Self {
        self.profit_weight = weight;
        self
    }

    /// Set win rate weight
    pub fn win_rate_weight(mut self, weight: f64) -> Self {
        self.win_rate_weight = weight;
        self
    }

    /// Set drawdown weight
    pub fn drawdown_weight(mut self, weight: f64) -> Self {
        self.drawdown_weight = weight;
        self
    }

    /// Set profit factor weight
    pub fn profit_factor_weight(mut self, weight: f64) -> Self {
        self.profit_factor_weight = weight;
        self
    }

    /// Set Sharpe ratio weight
    pub fn sharpe_weight(mut self, weight: f64) -> Self {
        self.sharpe_weight = weight;
        self
    }

    /// Set minimum trades
    pub fn min_trades(mut self, min: usize) -> Self {
        self.min_trades = min;
        self
    }

    /// Build custom loss function
    pub fn build(self) -> Box<dyn HyperoptLossFunction> {
        Box::new(CustomLossFunction {
            name: self.name,
            description: self.description,
            profit_weight: self.profit_weight,
            win_rate_weight: self.win_rate_weight,
            drawdown_weight: self.drawdown_weight,
            profit_factor_weight: self.profit_factor_weight,
            sharpe_weight: self.sharpe_weight,
            min_trades: self.min_trades,
        })
    }
}

/// Custom loss function created via builder
struct CustomLossFunction {
    name: String,
    description: String,
    profit_weight: f64,
    win_rate_weight: f64,
    drawdown_weight: f64,
    profit_factor_weight: f64,
    sharpe_weight: f64,
    min_trades: usize,
}

impl HyperoptLossFunction for CustomLossFunction {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        let mut loss = 0.0;
        let mut total_weight = 0.0;

        // Profit component
        if self.profit_weight > 0.0 {
            let profit_score = if metrics.total_profit_pct > 0.0 {
                1.0 / (1.0 + metrics.total_profit_pct / 100.0)
            } else {
                2.0 + (-metrics.total_profit_pct / 100.0)
            };
            loss += profit_score * self.profit_weight;
            total_weight += self.profit_weight;
        }

        // Win rate component
        if self.win_rate_weight > 0.0 {
            let win_rate_score = 1.0 - (metrics.win_rate / 100.0);
            loss += win_rate_score * self.win_rate_weight;
            total_weight += self.win_rate_weight;
        }

        // Drawdown component
        if self.drawdown_weight > 0.0 {
            let drawdown_score = metrics.max_drawdown_pct / 100.0;
            loss += drawdown_score * self.drawdown_weight;
            total_weight += self.drawdown_weight;
        }

        // Profit factor component
        if self.profit_factor_weight > 0.0 {
            let pf_score = if metrics.profit_factor > 1.0 {
                1.0 / metrics.profit_factor
            } else {
                2.0 - metrics.profit_factor
            };
            loss += pf_score * self.profit_factor_weight;
            total_weight += self.profit_factor_weight;
        }

        // Sharpe component
        if self.sharpe_weight > 0.0 {
            let sharpe = metrics.sharpe_ratio.unwrap_or(0.0);
            let sharpe_score = if sharpe > 0.0 {
                1.0 / (1.0 + sharpe)
            } else {
                2.0 + (-sharpe)
            };
            loss += sharpe_score * self.sharpe_weight;
            total_weight += self.sharpe_weight;
        }

        // Normalize
        if total_weight > 0.0 {
            loss /= total_weight;
        }

        // Trade count penalty
        let trade_penalty = if metrics.total_trades < self.min_trades {
            (self.min_trades - metrics.total_trades) as f64 * 0.05
        } else {
            0.0
        };

        loss += trade_penalty;

        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {} < {}", metrics.total_trades, self.min_trades))
            } else {
                None
            },
        }
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }
}

// ============================================================================
/// Adapter for simple loss functions (fn-based from hyperopt_loss_functions.rs)
// ============================================================================

/// Adapter that wraps a simple fn(&SimpleHyperoptResult) -> f64 to implement HyperoptLossFunction
pub struct FunctionLossAdapter {
    loss_fn: fn(&crate::optimize::hyperopt_loss_functions::SimpleHyperoptResult) -> f64,
    name: String,
}

impl FunctionLossAdapter {
    pub fn new(loss_fn: fn(&crate::optimize::hyperopt_loss_functions::SimpleHyperoptResult) -> f64) -> Self {
        Self { loss_fn, name: "function_adapter".to_string() }
    }
    
    pub fn with_name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }
}

impl HyperoptLossFunction for FunctionLossAdapter {
    fn calculate(&self, metrics: &LossMetrics) -> LossResult {
        // Convert LossMetrics to SimpleHyperoptResult for the function
        let result = crate::optimize::hyperopt_loss_functions::SimpleHyperoptResult {
            total_profit: metrics.total_profit_pct,
            total_trades: metrics.total_trades,
            avg_profit: metrics.avg_profit,
            win_rate: metrics.win_rate,
            max_drawdown: metrics.max_drawdown_pct,
            avg_duration: metrics.avg_duration_mins,
            trade_count: metrics.total_trades,
            profit_factor: metrics.profit_factor,
        };
        
        let loss = (self.loss_fn)(&result);
        
        LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: false,
            penalty_reason: None,
        }
    }
    
    fn name(&self) -> &str {
        &self.name
    }
    
    fn description(&self) -> &str {
        "Adapter for simple loss functions"
    }
}

/// Get loss function by name, returning a Box<dyn HyperoptLossFunction>
pub fn get_loss_function(name: &str) -> Option<Box<dyn HyperoptLossFunction>> {
    match name {
        "default" | "sample" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_default
        ).with_name("default"))),
        "profit_drawdown" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_profit_drawdown
        ).with_name("profit_drawdown"))),
        "sharpe" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_sharpe
        ).with_name("sharpe"))),
        "sortino" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_sortino
        ).with_name("sortino"))),
        "calmar" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_calmar
        ).with_name("calmar"))),
        "max_drawdown" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_max_drawdown
        ).with_name("max_drawdown"))),
        "only_profit" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_only_profit
        ).with_name("only_profit"))),
        "multi_metric" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_multi_metric
        ).with_name("multi_metric"))),
        "short_trade_dur" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_short_trade_dur
        ).with_name("short_trade_dur"))),
        "max_drawdown_relative" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_max_drawdown_relative
        ).with_name("max_drawdown_relative"))),
        "max_drawdown_per_pair" => Some(Box::new(FunctionLossAdapter::new(
            crate::optimize::hyperopt_loss_functions::loss_max_drawdown_per_pair
        ).with_name("max_drawdown_per_pair"))),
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
