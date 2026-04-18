/// Multi-strategy backtest support
/// Allows running backtests with multiple strategies and comparing results
use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use crate::optimize::backtest::{BacktestConfig, BacktestResult};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use tracing::{info, warn, error};

/// Multi-strategy backtest configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiStrategyConfig {
    /// List of strategies to backtest
    pub strategies: Vec<String>,
    /// Common timerange for all strategies
    pub timerange: Option<String>,
    /// Common timeframe for all strategies
    pub timeframe: Option<String>,
    /// Whether to run strategies in parallel
    pub parallel: bool,
    /// Maximum concurrent strategies (if parallel is true)
    pub max_concurrent: Option<usize>,
    /// Export individual results
    pub export_individual: bool,
    /// Export combined comparison
    pub export_comparison: bool,
    /// Output directory
    pub output_dir: Option<String>,
}

/// Strategy comparison result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyComparison {
    /// Strategy name
    pub strategy: String,
    /// Total trades
    pub total_trades: usize,
    /// Win rate
    pub win_rate: f64,
    /// Total profit percentage
    pub total_profit_pct: f64,
    /// Max drawdown percentage
    pub max_drawdown_pct: f64,
    /// Sharpe ratio
    pub sharpe_ratio: Option<f64>,
    /// Sortino ratio
    pub sortino_ratio: Option<f64>,
    /// Profit factor
    pub profit_factor: f64,
    /// Expectancy
    pub expectancy: f64,
    /// Rank by profit
    pub profit_rank: usize,
    /// Rank by sharpe
    pub sharpe_rank: Option<usize>,
    /// Rank by drawdown
    pub drawdown_rank: usize,
}

/// Multi-strategy backtest result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiStrategyResult {
    /// Individual strategy results
    pub strategy_results: HashMap<String, BacktestResult>,
    /// Strategy comparisons
    pub comparisons: Vec<StrategyComparison>,
    /// Best strategy by profit
    pub best_by_profit: Option<String>,
    /// Best strategy by sharpe ratio
    pub best_by_sharpe: Option<String>,
    /// Best strategy by drawdown (lowest)
    pub best_by_drawdown: Option<String>,
    /// Total execution time (seconds)
    pub execution_time_secs: f64,
    /// Number of successful strategies
    pub success_count: usize,
    /// Number of failed strategies
    pub failure_count: usize,
}

/// Multi-strategy backtest engine
#[allow(dead_code)]
pub struct MultiStrategyEngine {
    /// Base configuration
    base_config: Config,
    /// Output directory
    output_dir: String,
}

impl MultiStrategyEngine {
    /// Create new multi-strategy engine
    pub fn new(base_config: Config, output_dir: Option<String>) -> Self {
        Self {
            base_config,
            output_dir: output_dir.unwrap_or_else(|| "user_data/backtest_results".to_string()),
        }
    }

    /// Run backtest for multiple strategies
    pub async fn run_multiple(
        &self,
        multi_config: &MultiStrategyConfig,
    ) -> Result<MultiStrategyResult> {
        let start_time = std::time::Instant::now();
        info!(
            "Starting multi-strategy backtest with {} strategies",
            multi_config.strategies.len()
        );

        let mut strategy_results = HashMap::new();
        let mut success_count = 0;
        let mut failure_count = 0;

        // Run each strategy
        for strategy_name in &multi_config.strategies {
            info!("Running backtest for strategy: {}", strategy_name);

            match self.run_single_strategy(strategy_name, multi_config).await {
                Ok(result) => {
                    info!(
                        "Strategy {} completed: {} trades, {:.2}% profit",
                        strategy_name,
                        result.total_trades,
                        result.total_profit_pct
                    );
                    strategy_results.insert(strategy_name.clone(), result);
                    success_count += 1;
                }
                Err(e) => {
                    error!("Strategy {} failed: {}", strategy_name, e);
                    failure_count += 1;
                }
            }
        }

        // Generate comparisons
        let comparisons = self.generate_comparisons(&strategy_results);

        // Find best strategies
        let best_by_profit = self.find_best_by_profit(&comparisons);
        let best_by_sharpe = self.find_best_by_sharpe(&comparisons);
        let best_by_drawdown = self.find_best_by_drawdown(&comparisons);

        let execution_time_secs = start_time.elapsed().as_secs_f64();

        info!(
            "Multi-strategy backtest completed in {:.2}s: {} succeeded, {} failed",
            execution_time_secs, success_count, failure_count
        );

        // Export results if requested
        if multi_config.export_comparison {
            self.export_comparison(&comparisons, multi_config).await?;
        }

        if multi_config.export_individual {
            for (strategy_name, result) in &strategy_results {
                self.export_individual_result(strategy_name, result, multi_config).await?;
            }
        }

        Ok(MultiStrategyResult {
            strategy_results,
            comparisons,
            best_by_profit,
            best_by_sharpe,
            best_by_drawdown,
            execution_time_secs,
            success_count,
            failure_count,
        })
    }

    /// Run single strategy backtest
    async fn run_single_strategy(
        &self,
        strategy_name: &str,
        multi_config: &MultiStrategyConfig,
    ) -> Result<BacktestResult> {
        // Create backtest config for this strategy
        let _backtest_config = BacktestConfig {
            strategy: strategy_name.to_string(),
            timerange: multi_config.timerange.clone(),
            timeframe: multi_config.timeframe.clone(),
            timeframe_detail: None,
            stake_amount: None,
            max_open_trades: None,
            position_stacking: false,
            enable_protections: false,
            dry_run_wallet: None,
            export: false,
            export_filename: None,
        };

        // TODO: Load strategy dynamically based on strategy_name
        // For now, this is a placeholder - strategy loading needs to be implemented
        warn!("Strategy loading not yet implemented for: {}", strategy_name);
        Err(ZuoyouError::Configuration(format!(
            "Strategy '{}' loading not yet implemented",
            strategy_name
        )))
    }

    /// Generate strategy comparisons
    fn generate_comparisons(
        &self,
        results: &HashMap<String, BacktestResult>,
    ) -> Vec<StrategyComparison> {
        let mut comparisons: Vec<StrategyComparison> = results
            .iter()
            .map(|(strategy, result)| {
                StrategyComparison {
                    strategy: strategy.clone(),
                    total_trades: result.total_trades,
                    win_rate: result.win_rate,
                    total_profit_pct: result.total_profit_pct,
                    max_drawdown_pct: result.max_drawdown_pct,
                    sharpe_ratio: result.sharpe_ratio,
                    sortino_ratio: result.sortino_ratio,
                    profit_factor: result.profit_factor,
                    expectancy: result.expectancy,
                    profit_rank: 0,  // Will be set later
                    sharpe_rank: None,
                    drawdown_rank: 0, // Will be set later
                }
            })
            .collect();

        // Rank by profit (descending)
        comparisons.sort_by(|a, b| b.total_profit_pct.partial_cmp(&a.total_profit_pct).unwrap());
        for (i, comp) in comparisons.iter_mut().enumerate() {
            comp.profit_rank = i + 1;
        }

        // Rank by sharpe ratio (descending)
        if comparisons.iter().any(|c| c.sharpe_ratio.is_some()) {
            let mut sharpe_sorted = comparisons.clone();
            sharpe_sorted.sort_by(|a, b| {
                b.sharpe_ratio
                    .unwrap_or(f64::NEG_INFINITY)
                    .partial_cmp(&a.sharpe_ratio.unwrap_or(f64::NEG_INFINITY))
                    .unwrap()
            });
            for comp in &mut comparisons {
                if let Some(pos) = sharpe_sorted.iter().position(|s| s.strategy == comp.strategy) {
                    comp.sharpe_rank = Some(pos + 1);
                }
            }
        }

        // Rank by drawdown (ascending - lower is better)
        comparisons.sort_by(|a, b| a.max_drawdown_pct.partial_cmp(&b.max_drawdown_pct).unwrap());
        for (i, comp) in comparisons.iter_mut().enumerate() {
            comp.drawdown_rank = i + 1;
        }

        comparisons
    }

    /// Find best strategy by profit
    fn find_best_by_profit(&self, comparisons: &[StrategyComparison]) -> Option<String> {
        comparisons
            .iter()
            .min_by_key(|c| c.profit_rank)
            .map(|c| c.strategy.clone())
    }

    /// Find best strategy by sharpe ratio
    fn find_best_by_sharpe(&self, comparisons: &[StrategyComparison]) -> Option<String> {
        comparisons
            .iter()
            .filter(|c| c.sharpe_ratio.is_some())
            .min_by_key(|c| c.sharpe_rank.unwrap_or(usize::MAX))
            .map(|c| c.strategy.clone())
    }

    /// Find best strategy by drawdown
    fn find_best_by_drawdown(&self, comparisons: &[StrategyComparison]) -> Option<String> {
        comparisons
            .iter()
            .min_by_key(|c| c.drawdown_rank)
            .map(|c| c.strategy.clone())
    }

    /// Export comparison results
    async fn export_comparison(
        &self,
        comparisons: &[StrategyComparison],
        _multi_config: &MultiStrategyConfig,
    ) -> Result<()> {
        use std::fs;
        use std::path::Path;

        let output_path = Path::new(&self.output_dir);
        fs::create_dir_all(output_path)?;

        // Export as JSON
        let json_path = output_path.join("strategy_comparison.json");
        let json_content = serde_json::to_string_pretty(comparisons)?;
        fs::write(&json_path, json_content)?;
        info!("Exported comparison to {:?}", json_path);

        // Export as CSV
        let csv_path = output_path.join("strategy_comparison.csv");
        let mut csv_content = String::from(
            "Strategy,Total Trades,Win Rate,Total Profit %,Max Drawdown %,Sharpe Ratio,Profit Factor,Expectancy,Profit Rank,Drawdown Rank\n"
        );

        for comp in comparisons {
            csv_content.push_str(&format!(
                "{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{}\n",
                comp.strategy,
                comp.total_trades,
                comp.win_rate,
                comp.total_profit_pct,
                comp.max_drawdown_pct,
                comp.sharpe_ratio.unwrap_or(0.0),
                comp.profit_factor,
                comp.expectancy,
                comp.profit_rank,
                comp.drawdown_rank,
                comp.sharpe_rank.unwrap_or(0)
            ));
        }

        fs::write(&csv_path, csv_content)?;
        info!("Exported comparison to {:?}", csv_path);

        Ok(())
    }

    /// Export individual strategy result
    async fn export_individual_result(
        &self,
        strategy_name: &str,
        result: &BacktestResult,
        _multi_config: &MultiStrategyConfig,
    ) -> Result<()> {
        use std::fs;
        use std::path::Path;

        let output_path = Path::new(&self.output_dir);
        fs::create_dir_all(output_path)?;

        let filename = format!("{}_result.json", strategy_name);
        let file_path = output_path.join(&filename);

        let content = serde_json::to_string_pretty(result)?;
        fs::write(&file_path, content)?;
        info!("Exported individual result for {} to {:?}", strategy_name, file_path);

        Ok(())
    }

    /// Print comparison summary
    pub fn print_comparison(comparisons: &[StrategyComparison]) {
        println!("\n{:80}", "=".repeat(80));
        println!("{:^80}", "STRATEGY COMPARISON RESULTS");
        println!("{:80}\n", "=".repeat(80));

        println!(
            "{:<20} {:>8} {:>8} {:>10} {:>10} {:>10} {:>10}",
            "Strategy",
            "Trades",
            "Win%",
            "Profit%",
            "Drawdown%",
            "Sharpe",
            "Profit F"
        );
        println!("{}", "-".repeat(80));

        for comp in comparisons {
            println!(
                "{:<20} {:>8} {:>7.2}% {:>9.2}% {:>9.2}% {:>10.2} {:>10.2}",
                comp.strategy,
                comp.total_trades,
                comp.win_rate,
                comp.total_profit_pct,
                comp.max_drawdown_pct,
                comp.sharpe_ratio.unwrap_or(0.0),
                comp.profit_factor
            );
        }

        println!("{}", "-".repeat(80));
        println!("\nRankings:");
        
        // Sort by profit rank
        let mut by_profit = comparisons.to_vec();
        by_profit.sort_by_key(|c| c.profit_rank);
        println!(
            "\nBy Profit: {}",
            by_profit
                .iter()
                .map(|c| format!("{} (#{})", c.strategy, c.profit_rank))
                .collect::<Vec<_>>()
                .join(", ")
        );

        // Sort by sharpe rank
        let mut by_sharpe = comparisons
            .iter()
            .filter(|c| c.sharpe_rank.is_some())
            .cloned()
            .collect::<Vec<_>>();
        by_sharpe.sort_by_key(|c| c.sharpe_rank.unwrap_or(usize::MAX));
        if !by_sharpe.is_empty() {
            println!(
                "By Sharpe: {}",
                by_sharpe
                    .iter()
                    .map(|c| format!("{} (#{})", c.strategy, c.sharpe_rank.unwrap()))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }

        // Sort by drawdown rank
        let mut by_drawdown = comparisons.to_vec();
        by_drawdown.sort_by_key(|c| c.drawdown_rank);
        println!(
            "By Drawdown: {}",
            by_drawdown
                .iter()
                .map(|c| format!("{} (#{})", c.strategy, c.drawdown_rank))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}
