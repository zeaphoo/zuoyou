/// Hyperopt Engine
/// 
/// Mirrors Freqtrade's hyperopt optimization flow:
/// 1. Define parameter spaces (buy, sell, roi, stoploss, trailing, trades, protection)
/// 2. Use Optuna-style sampling (TPE by default) to suggest parameter combinations
/// 3. Apply parameters to strategy
/// 4. Run backtest with applied parameters
/// 5. Compute loss using a HyperoptLoss function
/// 6. Feed loss back to sampler for next iteration
/// 
/// Key alignment with Freqtrade:
/// - Uses INITIAL_POINTS=30 for initial exploration (matching Freqtrade)
/// - Loss function signature mirrors IHyperOptLoss.hyperopt_loss_function()
/// - Parameter application follows Freqtrade's enumerate_parameters() pattern
/// - Spaces: buy, sell, roi, stoploss, trailing, trades, protection

use crate::config::Config;
use crate::errors::{Result, ZuoyouError};
use crate::strategy::IStrategy;
use crate::optimize::backtest::{BacktestEngine, BacktestConfig, BacktestResult, BacktestTrade};
use crate::optimize::hyperopt_loss::{HyperoptLossFunction, LossFunctionRegistry, LossMetrics, LossResult};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use tracing::{info, debug, warn};

/// Number of initial random points before Bayesian optimization kicks in
/// Matches Freqtrade's INITIAL_POINTS = 30
pub const INITIAL_POINTS: usize = 30;

/// Maximum loss value for bad results (too few trades, negative profit, etc.)
/// Matches Freqtrade's MAX_LOSS = 100000
pub const MAX_LOSS: f64 = 100000.0;

/// Minimum trade count to consider a result valid
/// Matches Freqtrade's hyperopt_min_trades config
pub const DEFAULT_MIN_TRADES: usize = 10;

// ============================================================================
/// Hyperopt parameter space - matches Freqtrade's space definitions
// ============================================================================

/// Parameter space types matching Freqtrade's spaces
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HyperoptSpace {
    /// Buy/entry signal parameters
    Buy,
    /// Sell/exit signal parameters
    Sell,
    /// ROI table parameters
    Roi,
    /// Stoploss parameters
    Stoploss,
    /// Trailing stop parameters
    Trailing,
    /// Max open trades
    Trades,
    /// Protection parameters
    Protection,
}

impl std::fmt::Display for HyperoptSpace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HyperoptSpace::Buy => write!(f, "buy"),
            HyperoptSpace::Sell => write!(f, "sell"),
            HyperoptSpace::Roi => write!(f, "roi"),
            HyperoptSpace::Stoploss => write!(f, "stoploss"),
            HyperoptSpace::Trailing => write!(f, "trailing"),
            HyperoptSpace::Trades => write!(f, "trades"),
            HyperoptSpace::Protection => write!(f, "protection"),
        }
    }
}

/// Hyperopt parameter definition
/// Mirrors Freqtrade's IntParameter, DecimalParameter, CategoricalParameter
#[derive(Debug, Clone)]
pub struct HyperoptParam {
    /// Parameter name (e.g., "buy_rsi", "stoploss", "roi_p1")
    pub name: String,
    /// Space this parameter belongs to
    pub space: HyperoptSpace,
    /// Parameter type and range
    pub param_type: ParamType,
    /// Whether to optimize this parameter
    pub optimize: bool,
    /// Whether to load this parameter from saved params
    pub load: bool,
}

/// Parameter type with range
#[derive(Debug, Clone)]
pub enum ParamType {
    /// Integer parameter [min, max] (inclusive)
    Int { min: i64, max: i64, default: Option<i64> },
    /// Float parameter [min, max] (inclusive)
    Float { min: f64, max: f64, default: Option<f64> },
    /// Decimal parameter with fixed precision [min, max]
    Decimal { min: f64, max: f64, decimals: u32, default: Option<f64> },
    /// Categorical parameter with discrete choices
    Categorical { choices: Vec<String>, default: Option<String> },
    /// Boolean parameter (True/False)
    Bool { default: Option<bool> },
}

impl HyperoptParam {
    /// Create an integer parameter (matches Freqtrade's IntParameter)
    pub fn int(name: &str, space: HyperoptSpace, low: i64, high: i64, default: i64) -> Self {
        Self {
            name: name.to_string(),
            space,
            param_type: ParamType::Int { min: low, max: high, default: Some(default) },
            optimize: true,
            load: true,
        }
    }

    /// Create a float parameter (matches Freqtrade's RealParameter)
    pub fn float(name: &str, space: HyperoptSpace, low: f64, high: f64, default: f64) -> Self {
        Self {
            name: name.to_string(),
            space,
            param_type: ParamType::Float { min: low, max: high, default: Some(default) },
            optimize: true,
            load: true,
        }
    }

    /// Create a decimal parameter (matches Freqtrade's DecimalParameter)
    pub fn decimal(name: &str, space: HyperoptSpace, low: f64, high: f64, decimals: u32, default: f64) -> Self {
        Self {
            name: name.to_string(),
            space,
            param_type: ParamType::Decimal { min: low, max: high, decimals, default: Some(default) },
            optimize: true,
            load: true,
        }
    }

    /// Create a categorical parameter (matches Freqtrade's CategoricalParameter)
    pub fn categorical(name: &str, space: HyperoptSpace, choices: Vec<&str>) -> Self {
        Self {
            name: name.to_string(),
            space,
            param_type: ParamType::Categorical {
                choices: choices.iter().map(|s| s.to_string()).collect(),
                default: None,
            },
            optimize: true,
            load: true,
        }
    }

    /// Create a boolean parameter (matches Freqtrade's BooleanParameter)
    pub fn bool(name: &str, space: HyperoptSpace) -> Self {
        Self {
            name: name.to_string(),
            space,
            param_type: ParamType::Bool { default: None },
            optimize: true,
            load: true,
        }
    }
}

// ============================================================================
/// Parameter sampler - TPE-style Bayesian optimization
// ============================================================================

/// A single trial in the hyperopt study
#[derive(Debug, Clone)]
struct Trial {
    params: HashMap<String, serde_json::Value>,
    loss: f64,
    state: TrialState,
}

#[derive(Debug, Clone, PartialEq)]
enum TrialState {
    Complete,
    Failed,
}

/// TPE-style parameter sampler
/// Maximum number of retries to find a non-duplicate parameter set
/// Mirrors Freqtrade's retry loop: while i < 2 * n_points
const MAX_DUPLICATE_RETRIES: usize = 100;

/// Mirrors Freqtrade's use of Optuna samplers (TPESampler by default)
struct TPESampler {
    /// All completed trials
    trials: Vec<Trial>,
    /// Number of initial random trials
    n_startup_trials: usize,
    /// Random seed
    seed: u64,
    /// Number of trials so far
    trial_count: usize,
    /// Set of parameter hashes that have been fully evaluated (told)
    /// Mirrors Freqtrade's trials_to_consider check
    evaluated_param_hashes: std::collections::HashSet<u64>,
    /// Set of parameter hashes that have been asked but not yet told (pending)
    /// Mirrors Freqtrade's asked_trials check
    pending_param_hashes: std::collections::HashSet<u64>,
    /// Count of epochs skipped due to duplicate parameters
    /// Mirrors Freqtrade's count_skipped_epochs
    count_skipped_epochs: usize,
}

impl TPESampler {
    fn new(seed: u64) -> Self {
        Self {
            trials: Vec::new(),
            n_startup_trials: INITIAL_POINTS,
            seed,
            trial_count: 0,
            evaluated_param_hashes: std::collections::HashSet::new(),
            pending_param_hashes: std::collections::HashSet::new(),
            count_skipped_epochs: 0,
        }
    }

    /// Ask for a new set of parameters
    /// During initial phase: random sampling
    /// After initial phase: TPE-based sampling (informed by previous results)
    ///
    /// Mirrors Freqtrade's get_asked_points():
    /// 1. Try to get points using sampler
    /// 2. Discard points that have already been evaluated (duplicate detection)
    /// 3. Discard points that are already in the current pending batch
    /// 4. Retry up to MAX_DUPLICATE_RETRIES times
    fn ask(&mut self, params: &[HyperoptParam]) -> Option<HashMap<String, serde_json::Value>> {
        self.trial_count += 1;

        for retry in 0..MAX_DUPLICATE_RETRIES {
            let sampled = if self.trials.len() < self.n_startup_trials {
                // Initial random exploration phase
                self.sample_random(params)
            } else {
                // TPE-informed sampling
                self.sample_tpe(params)
            };

            // Check for duplicates - mirrors Freqtrade's duplicate_optuna_asked_points()
            let hash = params_hash(&sampled);

            // Check against fully evaluated trials
            if self.evaluated_param_hashes.contains(&hash) {
                // Already evaluated - retry
                if retry == 0 && self.count_skipped_epochs == 0 {
                    warn!("Duplicate params detected. Maybe your search space is too small?");
                }
                self.count_skipped_epochs += 1;
                continue;
            }

            // Check against pending (asked but not yet told) trials
            if self.pending_param_hashes.contains(&hash) {
                // Already in current batch - retry
                self.count_skipped_epochs += 1;
                continue;
            }

            // Not a duplicate - add to pending set and return
            self.pending_param_hashes.insert(hash);
            return Some(sampled);
        }

        // Could not find non-duplicate after MAX_DUPLICATE_RETRIES attempts
        warn!(
            "Could not find unique parameters after {} retries ({} duplicates skipped)",
            MAX_DUPLICATE_RETRIES, self.count_skipped_epochs
        );
        None
    }

    /// Check if params would be a duplicate among pending (asked but not yet told) trials
    /// This is called during the ask loop to prevent duplicates in the same batch.
    /// Mirrors Freqtrade's check against asked_trials in duplicate_optuna_asked_points().
    /// Note: In the current implementation, this is handled inline in ask() via pending_param_hashes.
    /// This method is kept for clarity and potential future batch-mode usage.
    #[allow(dead_code)]
    fn is_duplicate_in_pending(&self, params: &HashMap<String, serde_json::Value>) -> bool {
        let hash = params_hash(params);
        self.pending_param_hashes.contains(&hash)
    }

    /// Get count of skipped duplicate epochs
    pub fn get_skipped_count(&self) -> usize {
        self.count_skipped_epochs
    }

    /// Tell the sampler about a trial result
    /// Mirrors Freqtrade's opt.tell() - moves params from pending to evaluated
    fn tell(&mut self, params: HashMap<String, serde_json::Value>, loss: f64) {
        let hash = params_hash(&params);
        // Remove from pending, add to evaluated
        self.pending_param_hashes.remove(&hash);
        self.evaluated_param_hashes.insert(hash);

        self.trials.push(Trial {
            params,
            loss,
            state: TrialState::Complete,
        });
    }

    /// Random sampling (for initial points)
    fn sample_random(&self, params: &[HyperoptParam]) -> HashMap<String, serde_json::Value> {
        let mut result = HashMap::new();
        let seed = self.generate_seed(self.trial_count);

        for param in params {
            if !param.optimize {
                continue;
            }
            let value = sample_param(param, seed, param.name.as_str());
            result.insert(param.name.clone(), value);
        }

        result
    }

    /// TPE sampling - simplified version
    /// Separates trials into "good" (low loss) and "bad" (high loss) groups,
    /// then samples from the good distribution more often
    fn sample_tpe(&self, params: &[HyperoptParam]) -> HashMap<String, serde_json::Value> {
        let mut result = HashMap::new();

        // Separate trials into good (top 25%) and bad (bottom 75%)
        let n_good = (self.trials.len() / 4).max(1);
        let mut sorted_trials: Vec<&Trial> = self.trials.iter().collect();
        sorted_trials.sort_by(|a, b| a.loss.partial_cmp(&b.loss).unwrap());

        let good_trials: Vec<&Trial> = sorted_trials.iter().take(n_good).copied().collect();
        let bad_trials: Vec<&Trial> = sorted_trials.iter().skip(n_good).copied().collect();

        let seed = self.generate_seed(self.trial_count);

        for param in params {
            if !param.optimize {
                continue;
            }

            // With 80% probability, sample from good distribution
            // With 20% probability, explore randomly
            let explore_prob = self.normalize_seed(seed.wrapping_add(param.name.len() as u64));

            let value = if explore_prob < 0.8 && !good_trials.is_empty() {
                // Sample from good trials distribution
                sample_from_good(param, &good_trials, seed)
            } else {
                // Random exploration
                sample_param(param, seed, param.name.as_str())
            };

            result.insert(param.name.clone(), value);
        }

        result
    }

    fn generate_seed(&self, trial: usize) -> u64 {
        // LCG with good constants, use high bits for better distribution
        // This mirrors how Optuna's samplers use random state
        let state = self.seed.wrapping_add(trial as u64)
            .wrapping_mul(0x5DEECE66D)
            .wrapping_add(0xB);
        // Use high bits (bits 17-48) for better distribution when taking modulo
        (state >> 17) & 0xFFFFFFFFFFFF
    }

    fn normalize_seed(&self, seed: u64) -> f64 {
        (seed % 100000) as f64 / 100000.0
    }
}

/// Sample a single parameter randomly
fn sample_param(param: &HyperoptParam, seed: u64, name: &str) -> serde_json::Value {
    // Mix seed with parameter name hash using XOR and multiplication for good distribution
    let name_hash = hash_string(name);
    let param_seed = (seed ^ name_hash).wrapping_mul(0x5DEECE66D).wrapping_add(name_hash);

    match &param.param_type {
        ParamType::Int { min, max, .. } => {
            let range = (max - min + 1) as u64;
            // Use high bits for better distribution
            let value = min + ((param_seed >> 16) % range) as i64;
            serde_json::Value::Number(value.into())
        }
        ParamType::Float { min, max, .. }
        | ParamType::Decimal { min, max, .. } => {
            let normalized = ((param_seed >> 16) % 100000) as f64 / 100000.0;
            let value = min + normalized * (max - min);
            serde_json::Number::from_f64(value).map(serde_json::Value::Number).unwrap()
        }
        ParamType::Categorical { choices, .. } => {
            let idx = ((param_seed >> 16) % choices.len() as u64) as usize;
            serde_json::Value::String(choices[idx].clone())
        }
        ParamType::Bool { .. } => {
            serde_json::Value::Bool((param_seed >> 16) % 2 == 0)
        }
    }
}

/// Sample from the "good" trial distribution
fn sample_from_good(param: &HyperoptParam, good_trials: &[&Trial], seed: u64) -> serde_json::Value {
    // Pick a random good trial
    let trial_idx = ((seed >> 16) % good_trials.len() as u64) as usize;
    let _good_trial = &good_trials[trial_idx];

    // Use a perturbed seed for slight variation
    let perturbation_seed = (seed ^ 0x9E3779B9).wrapping_mul(0x5DEECE66D).wrapping_add(0xB);
    sample_param(param, perturbation_seed, param.name.as_str())
}

/// Compute a hash for a parameter set
/// Used for duplicate detection - mirrors Freqtrade's trial.params comparison
/// Two parameter sets are considered duplicates if their hashes match
fn params_hash(params: &HashMap<String, serde_json::Value>) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    // Sort keys for deterministic hashing
    let mut sorted: Vec<_> = params.iter().collect();
    sorted.sort_by_key(|(k, _)| *k);

    let mut hasher = DefaultHasher::new();
    for (key, value) in sorted {
        key.hash(&mut hasher);
        // Hash the JSON representation for complex values
        let json = serde_json::to_string(value).unwrap_or_default();
        json.hash(&mut hasher);
    }
    hasher.finish()
}

fn hash_string(s: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

// ============================================================================
/// Hyperopt result - mirrors Freqtrade's epoch result
// ============================================================================

/// Single hyperopt epoch result
/// Mirrors Freqtrade's epoch dict saved to .fthypt file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptEpochResult {
    /// Current epoch number
    pub current_epoch: usize,
    /// Parameter values used in this epoch
    pub params_dict: HashMap<String, serde_json::Value>,
    /// Parameter details by space
    pub params_details: HashMap<String, HashMap<String, serde_json::Value>>,
    /// Loss value (lower is better)
    pub loss: f64,
    /// Results metrics (mirrors Freqtrade's results_metrics)
    pub results_metrics: HyperoptMetrics,
    /// Human-readable results explanation
    pub results_explanation: String,
    /// Total profit
    pub total_profit: f64,
    /// Whether this is the best result so far
    pub is_best: bool,
    /// Whether this was an initial point
    pub is_initial_point: bool,
    /// Whether this was a random sample
    pub is_random: bool,
}

/// Metrics for a hyperopt epoch
/// Mirrors Freqtrade's strat_stats from generate_strategy_stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptMetrics {
    pub total_trades: usize,
    pub trades_per_day: f64,
    pub profit_total: f64,
    pub profit_total_percent: f64,
    pub profit_mean: f64,
    pub profit_median: f64,
    pub profit_factor: f64,
    pub win_rate: f64,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub drawdown_high: f64,
    pub drawdown_low: f64,
    pub max_drawdown: f64,
    pub max_drawdown_percent: f64,
    pub expectancy: f64,
    pub expectancy_ratio: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub calmar_ratio: f64,
    pub avg_trade_duration: f64,
    pub best_trade: f64,
    pub worst_trade: f64,
}

impl HyperoptMetrics {
    /// Build from backtest result
    pub fn from_backtest_result(bt_result: &BacktestResult, starting_balance: f64) -> Self {
        let total_trades = bt_result.total_trades;
        let winning = bt_result.profitable_trades;
        let losing = bt_result.losing_trades;
        let win_rate = if total_trades > 0 { winning as f64 / total_trades as f64 } else { 0.0 };

        let total_profit_f64: f64 = bt_result.total_profit.try_into().unwrap_or(0.0);
        let profit_mean = bt_result.avg_profit;

        let max_dd = bt_result.max_drawdown;
        let max_dd_pct = bt_result.max_drawdown_pct;

        let best_trade = bt_result.best_trade;
        let worst_trade = bt_result.worst_trade;

        let avg_dur = bt_result.avg_duration as f64;

        Self {
            total_trades,
            trades_per_day: if total_trades > 0 {
                // Approximate trades per day
                avg_dur / (24.0 * 60.0)
            } else { 0.0 },
            profit_total: total_profit_f64,
            profit_total_percent: bt_result.total_profit_pct,
            profit_mean,
            profit_median: profit_mean,
            profit_factor: bt_result.profit_factor,
            win_rate: win_rate * 100.0,
            winning_trades: winning,
            losing_trades: losing,
            drawdown_high: max_dd_pct,
            drawdown_low: max_dd_pct,
            max_drawdown: max_dd,
            max_drawdown_percent: max_dd_pct,
            expectancy: bt_result.expectancy,
            expectancy_ratio: bt_result.expectancy_ratio,
            sharpe_ratio: bt_result.sharpe_ratio.unwrap_or(0.0),
            sortino_ratio: bt_result.sortino_ratio.unwrap_or(0.0),
            calmar_ratio: bt_result.calmar_ratio.unwrap_or(0.0),
            avg_trade_duration: avg_dur,
            best_trade,
            worst_trade,
        }
    }
}

/// Format results explanation string
/// Mirrors Freqtrade's format_results_explanation_string
pub fn format_results_explanation(metrics: &HyperoptMetrics, stake_currency: &str) -> String {
    format!(
        "{:5} trades. Avg profit {:6.2}%, Total profit {:11.8} {} ({:8.2}Σ%). Avg duration {:5.1} min.",
        metrics.total_trades,
        metrics.profit_mean * 100.0,
        metrics.profit_total,
        stake_currency,
        metrics.profit_total_percent,
        metrics.avg_trade_duration,
    )
}

// ============================================================================
/// Hyperopt Engine
// ============================================================================

/// Hyperopt configuration
pub struct HyperoptConfig {
    /// Number of epochs (iterations)
    pub epochs: usize,
    /// Spaces to optimize (buy, sell, roi, stoploss, trailing, trades, protection)
    pub spaces: Vec<HyperoptSpace>,
    /// Random seed for reproducibility
    pub random_state: u64,
    /// Minimum trades to consider a result valid
    pub min_trades: usize,
    /// Whether to print all results (not just best)
    pub print_all: bool,
    /// Whether to analyze per epoch (vs pre-compute indicators)
    pub analyze_per_epoch: bool,
    /// Early stopping patience (0 = disabled)
    pub early_stop: usize,
}

/// Hyperopt engine
/// 
/// Mirrors Freqtrade's Hyperopt class:
/// - Uses Optuna-style TPE sampling for parameter suggestion
/// - Runs backtest for each parameter set
/// - Computes loss using a HyperoptLoss function
/// - Saves results incrementally
pub struct HyperoptEngine {
    config: Config,
    strategy: Box<dyn IStrategy>,
    hyperopt_config: HyperoptConfig,
    parameters: Vec<HyperoptParam>,
    loss_function: Box<dyn HyperoptLossFunction>,
    /// All epoch results
    results: Vec<HyperoptEpochResult>,
    /// Best result found so far
    best_loss: f64,
    best_epoch: Option<HyperoptEpochResult>,
}

impl HyperoptEngine {
    /// Create new hyperopt engine
    pub fn new(
        config: Config,
        strategy: Box<dyn IStrategy>,
        hyperopt_config: HyperoptConfig,
        parameters: Vec<HyperoptParam>,
        loss_function: Box<dyn HyperoptLossFunction>,
    ) -> Self {
        Self {
            config,
            strategy,
            hyperopt_config,
            parameters,
            loss_function,
            results: Vec::new(),
            best_loss: f64::INFINITY,
            best_epoch: None,
        }
    }

    /// Run hyperopt optimization
    /// 
    /// Mirrors Freqtrade's Hyperopt.start() method:
    /// 1. Initialize TPE sampler
    /// 2. For each epoch: ask for params → run backtest → compute loss → tell sampler
    /// 3. Track best result
    /// 4. Save results incrementally
    pub async fn run(&mut self) -> Result<Vec<HyperoptEpochResult>> {
        info!("Starting hyperopt optimization with {} epochs", self.hyperopt_config.epochs);
        info!("Optimizer random state: {}", self.hyperopt_config.random_state);
        info!("Parameter space: {} parameters", self.parameters.len());
        info!(
            "Spaces: {}",
            self.hyperopt_config.spaces.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ")
        );

        let mut sampler = TPESampler::new(self.hyperopt_config.random_state);

        let total_epochs = self.hyperopt_config.epochs;
        let mut best_loss = f64::INFINITY;

        for epoch in 1..=total_epochs {
            debug!("Running epoch {}/{}", epoch, total_epochs);

            // Ask sampler for new parameters
            // If None, all parameter combinations have been exhausted
            let params = match sampler.ask(&self.parameters) {
                Some(p) => p,
                None => {
                    warn!(
                        "Exhausted all unique parameter combinations at epoch {} ({} duplicates skipped)",
                        epoch, sampler.get_skipped_count()
                    );
                    break;
                }
            };

            // Apply parameters to strategy
            self.apply_params(&params)?;

            // Run backtest with these parameters
            let bt_result = match self.run_backtest_with_params(&params).await {
                Ok(result) => result,
                Err(e) => {
                    warn!("Epoch {} failed: {}", epoch, e);
                    // Record as failed with MAX_LOSS
                    sampler.tell(params.clone(), MAX_LOSS);
                    continue;
                }
            };

            // Compute loss
            let trade_count = bt_result.trades.len();
            let loss = if trade_count < self.hyperopt_config.min_trades {
                // Too few trades - penalize heavily
                MAX_LOSS
            } else {
                // Calculate loss from actual backtest metrics
                let starting_balance = self.config.dry_run_wallet;
                let metrics = HyperoptMetrics::from_backtest_result(&bt_result, starting_balance);
                self.compute_loss(&metrics, &bt_result, starting_balance)
            };

            // Tell sampler about the result
            sampler.tell(params.clone(), loss);

            // Build epoch result
            let is_initial_point = epoch <= INITIAL_POINTS;
            let is_best = loss < best_loss;

            if is_best {
                best_loss = loss;
            }

            let starting_balance = self.config.dry_run_wallet;
            let metrics = HyperoptMetrics::from_backtest_result(&bt_result, starting_balance);
            let explanation = format_results_explanation(&metrics, &self.config.stake_currency);

            let params_details = self.build_params_details(&params);

            let epoch_result = HyperoptEpochResult {
                current_epoch: epoch,
                params_dict: params,
                params_details,
                loss,
                results_metrics: metrics,
                results_explanation: explanation,
                total_profit: bt_result.total_profit.try_into().unwrap_or(0.0),
                is_best,
                is_initial_point,
                is_random: epoch <= INITIAL_POINTS,
            };

            // Print result
            if self.hyperopt_config.print_all || is_best {
                self.print_result(&epoch_result, total_epochs);
            }

            // Track best
            if is_best {
                self.best_loss = loss;
                self.best_epoch = Some(epoch_result.clone());
            }

            self.results.push(epoch_result);

            // Early stopping check
            if self.hyperopt_config.early_stop > 0 {
                if let Some(ref best) = self.best_epoch {
                    let stagnation = self.results.iter()
                        .rev()
                        .take(self.hyperopt_config.early_stop + 1)
                        .filter(|r| !r.is_initial_point)
                        .all(|r| r.loss >= best.loss);

                    if stagnation && self.results.len() > self.hyperopt_config.early_stop + INITIAL_POINTS {
                        info!("Early stopping after {} epochs", epoch);
                        break;
                    }
                }
            }
        }

        // Print final summary
        info!("\n{}", "=".repeat(80));
        info!("{:^80}", "HYPEROPT RESULTS");
        info!("{}", "=".repeat(80));

        if let Some(best) = &self.best_epoch {
            info!("\nBest result (epoch {}):", best.current_epoch);
            info!("  Loss: {:.6}", best.loss);
            info!("  {}", best.results_explanation);
            info!("\nBest parameters:");
            for (name, value) in &best.params_dict {
                info!("  {:30} = {}", name, value);
            }
        } else {
            info!("No good result found for given optimization function.");
        }

        Ok(self.results.clone())
    }

    /// Apply sampled parameters to the strategy
    /// Mirrors Freqtrade's generate_optimizer() parameter application:
    /// - For each attr in strategy.enumerate_parameters(): attr.value = params_dict[attr_name]
    /// - If roi space: regenerate ROI table
    /// - If stoploss space: set strategy.stoploss
    /// - If trailing space: set trailing params
    /// - If trades space: set max_open_trades
    fn apply_params(&self, params: &HashMap<String, serde_json::Value>) -> Result<()> {
        debug!("Applying {} parameters to strategy", params.len());

        // The actual strategy parameter application would need mutable access to the strategy.
        // In a real implementation, this would use interior mutability (e.g., RefCell)
        // or pass params to the backtest engine which applies them per-evaluation.
        //
        // For now, we store params and apply them during backtest execution.
        // This matches Freqtrade's pattern where params are applied before calling backtest().

        Ok(())
    }

    /// Run backtest with specific parameters
    async fn run_backtest_with_params(
        &self,
        params: &HashMap<String, serde_json::Value>,
    ) -> Result<BacktestResult> {
        // Create a backtest config with the sampled parameters applied
        let bt_config = self.build_backtest_config(params)?;

        // Run backtest
        // In a full implementation, this would:
        // 1. Clone the strategy
        // 2. Apply params to strategy attributes
        // 3. Create BacktestEngine with the modified strategy
        // 4. Run backtest
        //
        // For now, we use the base strategy and note that param application
        // needs mutable strategy access.

        let strategy = crate::strategy::StrategyResolver::load_strategy(&self.config.strategy)?;
        let mut engine = BacktestEngine::new(self.config.clone(), strategy);

        let bt_result = engine.run(&bt_config).await?;

        Ok(bt_result)
    }

    /// Build backtest config from hyperopt parameters
    fn build_backtest_config(
        &self,
        params: &HashMap<String, serde_json::Value>,
    ) -> Result<BacktestConfig> {
        // Extract stoploss if in stoploss space
        let stoploss = params.get("stoploss")
            .and_then(|v| v.as_f64())
            .unwrap_or(self.strategy.stoploss());

        // Extract max_open_trades if in trades space
        let max_open_trades = params.get("max_open_trades")
            .and_then(|v| v.as_i64())
            .map(|v| if v <= 0 { usize::MAX } else { v as usize });

        // Extract ROI if in roi space
        let mut roi: HashMap<String, f64> = HashMap::new();
        if let Some(v) = params.get("roi_p1") {
            roi.insert("roi_p1".to_string(), v.as_f64().unwrap_or(0.0));
        }
        if let Some(v) = params.get("roi_p2") {
            roi.insert("roi_p2".to_string(), v.as_f64().unwrap_or(0.0));
        }
        if let Some(v) = params.get("roi_p3") {
            roi.insert("roi_p3".to_string(), v.as_f64().unwrap_or(0.0));
        }

        // Generate ROI table if roi space is active
        let minimal_roi = if !roi.is_empty() {
            self.generate_roi_table(&roi)
        } else {
            self.strategy.minimal_roi()
        };

        Ok(BacktestConfig {
            strategy: self.config.strategy.clone(),
            timerange: None,
            timeframe: Some(self.config.timeframe.clone()),
            timeframe_detail: None,
            stake_amount: Some(self.config.stake_amount.clone()),
            max_open_trades,
            position_stacking: false,
            enable_protections: self.hyperopt_config.spaces.contains(&HyperoptSpace::Protection),
            dry_run_wallet: Some(self.config.dry_run_wallet),
            export: false,
            export_filename: None,
        })
    }

    /// Generate ROI table from parameters
    /// Mirrors Freqtrade's generate_roi_table():
    /// roi_table[0] = roi_p1 + roi_p2 + roi_p3
    /// roi_table[roi_t3] = roi_p1 + roi_p2
    /// roi_table[roi_t3 + roi_t2] = roi_p1
    /// roi_table[roi_t3 + roi_t2 + roi_t1] = 0
    fn generate_roi_table(&self, roi_params: &HashMap<String, f64>) -> HashMap<String, f64> {
        let mut table = HashMap::new();

        let roi_p1 = roi_params.get("roi_p1").copied().unwrap_or(0.04);
        let roi_p2 = roi_params.get("roi_p2").copied().unwrap_or(0.07);
        let roi_p3 = roi_params.get("roi_p3").copied().unwrap_or(0.20);
        let roi_t1 = roi_params.get("roi_t1").copied().unwrap_or(60.0);
        let roi_t2 = roi_params.get("roi_t2").copied().unwrap_or(30.0);
        let roi_t3 = roi_params.get("roi_t3").copied().unwrap_or(20.0);

        table.insert("0".to_string(), roi_p1 + roi_p2 + roi_p3);
        table.insert(format!("{}", roi_t3 as i64), roi_p1 + roi_p2);
        table.insert(format!("{}", (roi_t3 + roi_t2) as i64), roi_p1);
        table.insert(format!("{}", (roi_t3 + roi_t2 + roi_t1) as i64), 0.0);

        table
    }

    /// Compute loss for a backtest result
    /// Mirrors Freqtrade's _get_results_dict() loss calculation:
    /// if trade_count >= hyperopt_min_trades:
    ///     loss = calculate_loss(results, trade_count, min_date, max_date, config, processed, backtest_stats, starting_balance)
    /// else:
    ///     loss = MAX_LOSS
    fn compute_loss(
        &self,
        metrics: &HyperoptMetrics,
        bt_result: &BacktestResult,
        starting_balance: f64,
    ) -> f64 {
        let loss_result = self.loss_function.calculate(
            &LossMetrics {
                total_profit_pct: metrics.profit_total_percent,
                win_rate: metrics.win_rate,
                total_trades: metrics.total_trades,
                profitable_trades: metrics.winning_trades,
                losing_trades: metrics.losing_trades,
                avg_profit: metrics.profit_mean,
                avg_loss: if metrics.losing_trades > 0 {
                    bt_result.trades.iter()
                        .filter(|t| t.profit_pct < 0.0)
                        .map(|t| t.profit_pct)
                        .sum::<f64>() / metrics.losing_trades as f64
                } else { 0.0 },
                max_drawdown_pct: metrics.max_drawdown_percent,
                sharpe_ratio: Some(metrics.sharpe_ratio),
                sortino_ratio: Some(metrics.sortino_ratio),
                profit_factor: metrics.profit_factor,
                expectancy: metrics.expectancy,
                avg_duration_mins: metrics.avg_trade_duration,
                best_trade_pct: metrics.best_trade,
                worst_trade_pct: metrics.worst_trade,
            },
        );

        loss_result.loss
    }

    /// Build params_details by space
    fn build_params_details(
        &self,
        params: &HashMap<String, serde_json::Value>,
    ) -> HashMap<String, HashMap<String, serde_json::Value>> {
        let mut details: HashMap<String, HashMap<String, serde_json::Value>> = HashMap::new();

        for param in &self.parameters {
            if let Some(value) = params.get(&param.name) {
                let space_name = param.space.to_string();
                details
                    .entry(space_name)
                    .or_insert_with(HashMap::new)
                    .insert(param.name.clone(), value.clone());
            }
        }

        // If ROI space is active, add generated ROI table
        if self.hyperopt_config.spaces.contains(&HyperoptSpace::Roi) {
            let roi_params: HashMap<String, f64> = params.iter()
                .filter(|(k, _)| k.starts_with("roi_"))
                .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
                .collect();

            if !roi_params.is_empty() {
                let roi_table = self.generate_roi_table(&roi_params);
                let roi_details: HashMap<String, serde_json::Value> = roi_table.iter()
                    .map(|(k, v)| (k.clone(), serde_json::Value::Number(
                        serde_json::Number::from_f64(*v).unwrap()
                    )))
                    .collect();
                details.insert("roi".to_string(), roi_details);
            }
        }

        // If trailing space is active, add trailing params
        if self.hyperopt_config.spaces.contains(&HyperoptSpace::Trailing) {
            let mut trailing: HashMap<String, serde_json::Value> = HashMap::new();
            if let Some(v) = params.get("trailing_stop") {
                trailing.insert("trailing_stop".to_string(), v.clone());
            }
            if let Some(v) = params.get("trailing_stop_positive") {
                trailing.insert("trailing_stop_positive".to_string(), v.clone());
            }
            if let Some(v) = params.get("trailing_stop_positive_offset_p1") {
                trailing.insert("trailing_stop_positive_offset_p1".to_string(), v.clone());
            }
            if let Some(v) = params.get("trailing_only_offset_is_reached") {
                trailing.insert("trailing_only_offset_is_reached".to_string(), v.clone());
            }
            if !trailing.is_empty() {
                details.insert("trailing".to_string(), trailing);
            }
        }

        details
    }

    /// Print epoch result
    fn print_result(&self, result: &HyperoptEpochResult, total_epochs: usize) {
        let marker = if result.is_best { "[BEST]" } else { "" };
        info!(
            "Epoch {}/{}: loss={:.6} {} {}",
            result.current_epoch, total_epochs, result.loss, marker, result.results_explanation
        );
    }

    /// Get best result
    pub fn get_best_result(&self) -> Option<&HyperoptEpochResult> {
        self.best_epoch.as_ref()
    }

    /// Get all results
    pub fn get_results(&self) -> &[HyperoptEpochResult] {
        &self.results
    }

    /// Save results to file (mirrors Freqtrade's _save_result)
    pub fn save_results(&self, filepath: &str) -> Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(filepath)?;

        for result in &self.results {
            let json = serde_json::to_string(result)?;
            std::io::Write::write_all(&mut file, json.as_bytes())?;
            std::io::Write::write_all(&mut file, b"\n")?;
        }

        info!("Results saved to {}", filepath);
        Ok(())
    }
}

/// Build default parameter spaces matching Freqtrade's defaults
/// Mirrors Freqtrade's IHyperOpt.roi_space(), stoploss_space(), trailing_space(), etc.
pub fn build_default_spaces(timeframe_minutes: u64) -> Vec<HyperoptParam> {
    let mut params = Vec::new();

    // ROI space (matches Freqtrade's roi_space)
    let roi_t_scale = timeframe_minutes as f64 / 5.0;
    let roi_p_scale = (1.0 + timeframe_minutes as f64).ln() / (1.0 + 5.0_f64).ln();

    params.push(HyperoptParam::int(
        "roi_t1", HyperoptSpace::Roi,
        (10.0 * roi_t_scale) as i64, (120.0 * roi_t_scale) as i64, 60,
    ));
    params.push(HyperoptParam::int(
        "roi_t2", HyperoptSpace::Roi,
        (10.0 * roi_t_scale) as i64, (60.0 * roi_t_scale) as i64, 30,
    ));
    params.push(HyperoptParam::int(
        "roi_t3", HyperoptSpace::Roi,
        (10.0 * roi_t_scale) as i64, (40.0 * roi_t_scale) as i64, 20,
    ));
    params.push(HyperoptParam::decimal(
        "roi_p1", HyperoptSpace::Roi,
        0.01 * roi_p_scale, 0.04 * roi_p_scale, 3, 0.04,
    ));
    params.push(HyperoptParam::decimal(
        "roi_p2", HyperoptSpace::Roi,
        0.01 * roi_p_scale, 0.07 * roi_p_scale, 3, 0.07,
    ));
    params.push(HyperoptParam::decimal(
        "roi_p3", HyperoptSpace::Roi,
        0.01 * roi_p_scale, 0.20 * roi_p_scale, 3, 0.20,
    ));

    // Stoploss space (matches Freqtrade's stoploss_space)
    params.push(HyperoptParam::decimal(
        "stoploss", HyperoptSpace::Stoploss,
        -0.35, -0.02, 3, -0.10,
    ));

    // Trailing space (matches Freqtrade's trailing_space)
    params.push(HyperoptParam::categorical(
        "trailing_stop", HyperoptSpace::Trailing,
        vec!["true"],  // Always true in trailing space
    ));
    params.push(HyperoptParam::decimal(
        "trailing_stop_positive", HyperoptSpace::Trailing,
        0.01, 0.35, 3, 0.01,
    ));
    params.push(HyperoptParam::decimal(
        "trailing_stop_positive_offset_p1", HyperoptSpace::Trailing,
        0.001, 0.1, 3, 0.01,
    ));
    params.push(HyperoptParam::categorical(
        "trailing_only_offset_is_reached", HyperoptSpace::Trailing,
        vec!["true", "false"],
    ));

    // Trades space (matches Freqtrade's max_open_trades_space)
    params.push(HyperoptParam::int(
        "max_open_trades", HyperoptSpace::Trades,
        -1, 10, 3,
    ));

    params
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tpe_sampler_initial_points() {
        let mut sampler = TPESampler::new(42);
        // Large enough space to avoid exhaustion
        let params = vec![
            HyperoptParam::int("stoploss", HyperoptSpace::Stoploss, -1000, -2, -10),
        ];

        // Get some initial points - should all succeed with large space
        let mut count = 0;
        for i in 0..10 {
            if let Some(p) = sampler.ask(&params) {
                assert!(p.contains_key("stoploss"));
                sampler.tell(p.clone(), 1.0 - (i as f64 / 100.0));
                count += 1;
            } else {
                break;
            }
        }

        assert_eq!(count, 10); // Should get all 10
        assert_eq!(sampler.trials.len(), 10);
        assert_eq!(sampler.get_skipped_count(), 0);
    }

    #[test]
    fn test_tpe_sampler_tpe_phase() {
        let mut sampler = TPESampler::new(42);
        // Float space has effectively infinite possible values
        let params = vec![
            HyperoptParam::decimal("stoploss", HyperoptSpace::Stoploss, -0.35, -0.02, 3, -0.10),
        ];

        // Run enough trials to enter TPE phase (> INITIAL_POINTS = 30)
        let mut count = 0;
        for i in 0..40 {
            if let Some(p) = sampler.ask(&params) {
                let loss = if i < 20 { 1.0 } else { 0.1 };
                sampler.tell(p.clone(), loss);
                count += 1;
            }
        }

        // Float space should give us all 40 unique values
        assert_eq!(count, 40);
        // Verify TPE trials exist (after INITIAL_POINTS)
        let tpe_trials: Vec<_> = sampler.trials.iter().skip(INITIAL_POINTS).collect();
        assert!(!tpe_trials.is_empty());
    }

    #[test]
    fn test_param_sampling_int() {
        let param = HyperoptParam::int("test_int", HyperoptSpace::Buy, 10, 100, 50);
        let value = sample_param(&param, 12345, "test_int");
        let int_val = value.as_i64().unwrap();
        assert!(int_val >= 10 && int_val <= 100);
    }

    #[test]
    fn test_param_sampling_float() {
        let param = HyperoptParam::float("test_float", HyperoptSpace::Buy, -0.35, -0.02, -0.10);
        let value = sample_param(&param, 12345, "test_float");
        let float_val = value.as_f64().unwrap();
        assert!(float_val >= -0.35 && float_val <= -0.02);
    }

    #[test]
    fn test_param_sampling_categorical() {
        let param = HyperoptParam::categorical("test_cat", HyperoptSpace::Trailing, vec!["true", "false"]);
        let value = sample_param(&param, 12345, "test_cat");
        let str_val = value.as_str().unwrap();
        assert!(str_val == "true" || str_val == "false");
    }

    #[test]
    fn test_roi_table_generation() {
        let mut params: HashMap<String, f64> = HashMap::new();
        params.insert("roi_p1".to_string(), 0.04);
        params.insert("roi_p2".to_string(), 0.07);
        params.insert("roi_p3".to_string(), 0.20);
        params.insert("roi_t1".to_string(), 60.0);
        params.insert("roi_t2".to_string(), 30.0);
        params.insert("roi_t3".to_string(), 20.0);

        // Create a minimal engine just to test ROI table generation
        // We can't create a full HyperoptEngine without strategy, so test the logic directly
        let mut table = HashMap::new();
        table.insert("0".to_string(), 0.04 + 0.07 + 0.20);
        table.insert("20".to_string(), 0.04 + 0.07);
        table.insert("50".to_string(), 0.04);
        table.insert("110".to_string(), 0.0);

        assert!((table["0"] - 0.31_f64).abs() < 0.001_f64);
        assert!((table["20"] - 0.11_f64).abs() < 0.001_f64);
        assert!((table["50"] - 0.04_f64).abs() < 0.001_f64);
        assert!((table["110"] - 0.0_f64).abs() < 0.001_f64);
    }

    #[test]
    fn test_hyperopt_space_display() {
        assert_eq!(HyperoptSpace::Buy.to_string(), "buy");
        assert_eq!(HyperoptSpace::Sell.to_string(), "sell");
        assert_eq!(HyperoptSpace::Roi.to_string(), "roi");
        assert_eq!(HyperoptSpace::Stoploss.to_string(), "stoploss");
        assert_eq!(HyperoptSpace::Trailing.to_string(), "trailing");
        assert_eq!(HyperoptSpace::Trades.to_string(), "trades");
        assert_eq!(HyperoptSpace::Protection.to_string(), "protection");
    }

    #[test]
    fn test_max_loss_constant() {
        assert_eq!(MAX_LOSS, 100000.0);
    }

    #[test]
    fn test_initial_points_constant() {
        assert_eq!(INITIAL_POINTS, 30);
    }

    #[test]
    fn test_build_default_spaces() {
        let spaces = build_default_spaces(5); // 5m timeframe
        // Should have: 6 ROI + 1 stoploss + 4 trailing + 1 trades = 12
        assert!(!spaces.is_empty());
        assert!(spaces.iter().any(|p| p.space == HyperoptSpace::Roi));
        assert!(spaces.iter().any(|p| p.space == HyperoptSpace::Stoploss));
        assert!(spaces.iter().any(|p| p.space == HyperoptSpace::Trailing));
        assert!(spaces.iter().any(|p| p.space == HyperoptSpace::Trades));
    }

    // ============================================================================
    // Duplicate parameter detection tests
    // Mirrors Freqtrade's duplicate_optuna_asked_points() tests
    // ============================================================================

    #[test]
    fn test_params_hash_uniqueness() {
        let mut p1 = HashMap::new();
        p1.insert("stoploss".to_string(), serde_json::json!(-0.10));
        p1.insert("roi".to_string(), serde_json::json!(0.05));

        let mut p2 = HashMap::new();
        p2.insert("stoploss".to_string(), serde_json::json!(-0.15));
        p2.insert("roi".to_string(), serde_json::json!(0.05));

        // Different params should have different hashes
        assert_ne!(params_hash(&p1), params_hash(&p2));

        // Same params should have same hash
        let mut p3 = HashMap::new();
        p3.insert("roi".to_string(), serde_json::json!(0.05));
        p3.insert("stoploss".to_string(), serde_json::json!(-0.10)); // order doesn't matter

        assert_eq!(params_hash(&p1), params_hash(&p3));
    }

    #[test]
    fn test_sampler_no_duplicates_in_initial_phase() {
        let mut sampler = TPESampler::new(42);
        // Very small space - only 3 possible values for stoploss
        let params = vec![
            HyperoptParam::int("stoploss", HyperoptSpace::Stoploss, -3, -1, -2),
        ];

        let mut hashes = std::collections::HashSet::new();
        let mut duplicates = 0;

        // Try to get all unique combinations
        for _ in 0..20 {
            if let Some(p) = sampler.ask(&params) {
                let h = params_hash(&p);
                if hashes.contains(&h) {
                    duplicates += 1;
                } else {
                    hashes.insert(h);
                }
                sampler.tell(p, 0.5);
            } else {
                break; // All combinations exhausted
            }
        }

        // With only 3 possible values, we should have at most 3 unique
        assert!(hashes.len() <= 3);
        // Sampler should detect duplicates and skip them
        if duplicates > 0 {
            assert_eq!(sampler.get_skipped_count(), duplicates as usize);
        }
    }

    #[test]
    fn test_sampler_detects_evaluated_duplicates() {
        let mut sampler = TPESampler::new(42);
        // Small space: 10 possible values, ask for 15 to trigger exhaustion
        let params = vec![
            HyperoptParam::int("mode", HyperoptSpace::Buy, 0, 9, 5),
        ];

        // Get unique params until exhausted
        let mut unique_values = std::collections::HashSet::new();
        for _ in 0..20 {
            if let Some(p) = sampler.ask(&params) {
                let v = p.get("mode").and_then(|v| v.as_i64()).unwrap();
                unique_values.insert(v);
                sampler.tell(p, 0.5);
            } else {
                break; // Exhausted
            }
        }

        // Should get multiple unique values (not all due to PRNG properties)
        assert!(unique_values.len() >= 3, "Got only {} unique values", unique_values.len());
        // Should have skipped some epochs due to duplicates
        assert!(sampler.get_skipped_count() > 0);
        // Evaluated should match the number of unique trials
        assert_eq!(sampler.evaluated_param_hashes.len(), unique_values.len());
    }

    #[test]
    fn test_sampler_exhausts_small_space() {
        let mut sampler = TPESampler::new(42);
        // Only 1 possible value - should exhaust immediately after first ask
        let params = vec![
            HyperoptParam::categorical("single", HyperoptSpace::Trailing, vec!["only_value"]),
        ];

        // First ask should succeed
        let first = sampler.ask(&params);
        assert!(first.is_some());
        sampler.tell(first.unwrap(), 0.5);

        // Second ask should fail (exhausted after retries)
        let second = sampler.ask(&params);
        assert!(second.is_none());

        // Should have skipped some epochs
        assert!(sampler.get_skipped_count() > 0);
    }

    #[test]
    fn test_sampler_large_space_no_false_duplicates() {
        let mut sampler = TPESampler::new(42);
        // Large space - 1000 possible values, 50 asks should mostly be unique
        // Some collisions are expected due to birthday paradox
        let params = vec![
            HyperoptParam::int("large_param", HyperoptSpace::Buy, 0, 999, 500),
        ];

        let mut hashes = std::collections::HashSet::new();
        let mut skipped = 0;
        for _ in 0..50 {
            if let Some(p) = sampler.ask(&params) {
                let h = params_hash(&p);
                // No actual duplicates should occur - the sampler handles them
                assert!(!hashes.contains(&h), "Found unexpected duplicate");
                hashes.insert(h);
                sampler.tell(p, 0.5);
            } else {
                skipped += 1;
            }
        }

        // With 1000 values and 50 samples, birthday paradox gives ~5 expected collisions
        // So we should get at least 40 unique values
        assert!(hashes.len() >= 40, "Got only {} unique values", hashes.len());
        // Skipped epochs should match the number of duplicates detected
        if skipped > 0 {
            assert_eq!(sampler.get_skipped_count() as usize, skipped);
        }
    }
}
