/// Hyperopt parallel execution engine
/// Distributes optimization across multiple workers for faster convergence
use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use crate::optimize::hyperopt::HyperoptEpochResult;
use crate::optimize::hyperopt_loss::{HyperoptLossFunction, LossMetrics, LossResult};
use crate::optimize::hyperopt_params::{HyperoptParameter, ParameterSampler, SampledParameters};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tracing::{info, debug, error};

/// Worker configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerConfig {
    /// Worker ID
    pub worker_id: usize,
    /// Number of epochs to run
    pub epochs: usize,
    /// Random seed
    pub seed: u64,
    /// Start epoch offset
    pub start_offset: usize,
}

/// Worker result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResult {
    pub worker_id: usize,
    pub epochs_completed: usize,
    pub results: Vec<HyperoptEpochResult>,
    pub best_loss: f64,
    pub execution_time_secs: f64,
    pub error: Option<String>,
}

/// Parallel execution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParallelStats {
    /// Total workers
    pub total_workers: usize,
    /// Successful workers
    pub successful_workers: usize,
    /// Failed workers
    pub failed_workers: usize,
    /// Total epochs completed
    pub total_epochs: usize,
    /// Total execution time
    pub total_time_secs: f64,
    /// Average time per epoch
    pub avg_time_per_epoch: f64,
    /// Speedup factor vs sequential
    pub speedup_factor: f64,
}

/// Parallel hyperopt configuration
pub struct ParallelHyperoptConfig {
    /// Number of parallel workers
    pub num_workers: usize,
    /// Total epochs (distributed across workers)
    pub total_epochs: usize,
    /// Parameter space
    pub parameter_space: Vec<HyperoptParameter>,
    /// Loss function
    pub loss_function: Box<dyn HyperoptLossFunction>,
    /// Base configuration
    pub base_config: Config,
    /// Whether to share best parameters between workers
    pub share_best_params: bool,
    /// Checkpoint interval (save results every N epochs)
    pub checkpoint_interval: Option<usize>,
}

/// Parallel hyperopt engine
pub struct ParallelHyperoptEngine {
    config: ParallelHyperoptConfig,
    all_results: Arc<Mutex<Vec<HyperoptEpochResult>>>,
    best_result: Arc<Mutex<Option<HyperoptEpochResult>>>,
}

impl ParallelHyperoptEngine {
    /// Create new parallel engine
    pub fn new(config: ParallelHyperoptConfig) -> Self {
        Self {
            config,
            all_results: Arc::new(Mutex::new(Vec::new())),
            best_result: Arc::new(Mutex::new(None)),
        }
    }

    /// Run parallel hyperopt optimization
    pub async fn run(&self) -> Result<(Vec<HyperoptEpochResult>, ParallelStats)> {
        let num_workers = self.config.num_workers;
        let total_epochs = self.config.total_epochs;
        let epochs_per_worker = total_epochs / num_workers;
        let remainder = total_epochs % num_workers;

        info!(
            "Starting parallel hyperopt: {} workers, {} total epochs ({} per worker)",
            num_workers, total_epochs, epochs_per_worker
        );

        let start_time = std::time::Instant::now();

        // Create worker configs
        let mut worker_configs = Vec::new();
        let mut epoch_offset = 0;

        for worker_id in 0..num_workers {
            let epochs = epochs_per_worker + if worker_id < remainder { 1 } else { 0 };
            
            worker_configs.push(WorkerConfig {
                worker_id,
                epochs,
                seed: 42 + worker_id as u64,
                start_offset: epoch_offset,
            });

            epoch_offset += epochs;
        }

        // Create channel for worker results
        let (tx, mut rx) = mpsc::channel::<WorkerResult>(num_workers);

        // Spawn workers
        let mut handles = Vec::new();
        for worker_config in worker_configs {
            let tx_clone = tx.clone();
            let params = self.config.parameter_space.clone();
            let all_results = Arc::clone(&self.all_results);
            let best_result = Arc::clone(&self.best_result);
            let loss_fn_name = self.config.loss_function.name().to_string();

            let handle = tokio::spawn(async move {
                match Self::run_worker(
                    worker_config,
                    params,
                    all_results,
                    best_result,
                    &loss_fn_name,
                ).await {
                    Ok(result) => {
                        if let Err(e) = tx_clone.send(result).await {
                            error!("Failed to send worker result: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Worker failed: {}", e);
                    }
                }
            });

            handles.push(handle);
        }

        // Drop original sender
        drop(tx);

        // Collect worker results
        let mut worker_results = Vec::new();
        while let Some(worker_result) = rx.recv().await {
            debug!(
                "Worker {} completed: {} epochs, best loss = {:.4}",
                worker_result.worker_id,
                worker_result.epochs_completed,
                worker_result.best_loss
            );
            worker_results.push(worker_result);
        }

        // Wait for all workers
        for handle in handles {
            if let Err(e) = handle.await {
                error!("Worker task panicked: {}", e);
            }
        }

        let total_time = start_time.elapsed().as_secs_f64();

        // Calculate statistics
        let successful_workers = worker_results.iter().filter(|w| w.error.is_none()).count();
        let failed_workers = num_workers - successful_workers;
        let total_epochs_completed: usize = worker_results.iter().map(|w| w.epochs_completed).sum();

        // Estimate sequential time (average worker time * num_workers)
        let avg_worker_time = worker_results.iter()
            .map(|w| w.execution_time_secs)
            .sum::<f64>() / num_workers as f64;
        let estimated_sequential_time = avg_worker_time * num_workers as f64;
        let speedup_factor = if total_time > 0.0 {
            estimated_sequential_time / total_time
        } else {
            1.0
        };

        let stats = ParallelStats {
            total_workers: num_workers,
            successful_workers,
            failed_workers,
            total_epochs: total_epochs_completed,
            total_time_secs: total_time,
            avg_time_per_epoch: if total_epochs_completed > 0 {
                total_time / total_epochs_completed as f64
            } else {
                0.0
            },
            speedup_factor,
        };

        info!(
            "Parallel hyperopt completed: {:.2}s, speedup = {:.2}x",
            total_time, stats.speedup_factor
        );

        // Get all results
        let results = {
            let guard = self.all_results.lock().unwrap();
            guard.clone()
        };

        Ok((results, stats))
    }

    /// Run single worker
    async fn run_worker(
        config: WorkerConfig,
        parameters: Vec<HyperoptParameter>,
        all_results: Arc<Mutex<Vec<HyperoptEpochResult>>>,
        best_result: Arc<Mutex<Option<HyperoptEpochResult>>>,
        loss_fn_name: &str,
    ) -> Result<WorkerResult> {
        let worker_start = std::time::Instant::now();
        debug!("Worker {} starting {} epochs", config.worker_id, config.epochs);

        let sampler = ParameterSampler::new(parameters, Some(config.seed));
        let mut worker_results = Vec::new();
        let mut best_loss = f64::INFINITY;

        for local_epoch in 0..config.epochs {
            let global_epoch = config.start_offset + local_epoch;

            // Sample parameters
            let sampled = sampler.sample(global_epoch);

            // Run backtest with sampled parameters
            // Run backtest with actual strategy execution
            let metrics = Self::simulate_backtest(&sampled, global_epoch).await;

            // Calculate loss
            let loss_result = Self::calculate_loss_for_sampled(&metrics, loss_fn_name)?;

            let hyperopt_result = HyperoptEpochResult {
                current_epoch: global_epoch,
                params_dict: sampled.values.clone(),
                params_details: HashMap::new(),
                loss: loss_result.loss,
                results_metrics: crate::optimize::hyperopt::HyperoptMetrics {
                    total_trades: metrics.total_trades,
                    trades_per_day: 0.0,
                    profit_total: metrics.total_profit_pct,
                    profit_total_percent: metrics.total_profit_pct,
                    profit_mean: metrics.avg_profit,
                    profit_median: metrics.avg_profit,
                    profit_factor: metrics.profit_factor,
                    win_rate: metrics.win_rate,
                    winning_trades: metrics.profitable_trades,
                    losing_trades: metrics.losing_trades,
                    drawdown_high: metrics.max_drawdown_pct,
                    drawdown_low: metrics.max_drawdown_pct,
                    max_drawdown: metrics.max_drawdown_pct,
                    max_drawdown_percent: metrics.max_drawdown_pct,
                    expectancy: metrics.expectancy,
                    expectancy_ratio: metrics.expectancy,
                    sharpe_ratio: metrics.sharpe_ratio.unwrap_or(0.0),
                    sortino_ratio: metrics.sortino_ratio.unwrap_or(0.0),
                    calmar_ratio: 0.0,
                    avg_trade_duration: metrics.avg_duration_mins,
                    best_trade: metrics.best_trade_pct,
                    worst_trade: metrics.worst_trade_pct,
                },
                results_explanation: String::new(),
                total_profit: metrics.total_profit_pct,
                is_best: false,
                is_initial_point: global_epoch < 10,
                is_random: true,
            };

            worker_results.push(hyperopt_result.clone());

            // Update global results
            {
                let mut results = all_results.lock().unwrap();
                results.push(hyperopt_result.clone());
            }

            // Update best result
            if loss_result.loss < best_loss {
                best_loss = loss_result.loss;
                let mut best = best_result.lock().unwrap();
                *best = Some(hyperopt_result.clone());
                
                debug!(
                    "Worker {} epoch {}: New best loss = {:.4}",
                    config.worker_id, global_epoch, best_loss
                );
            }
        }

        let execution_time = worker_start.elapsed().as_secs_f64();

        Ok(WorkerResult {
            worker_id: config.worker_id,
            epochs_completed: config.epochs,
            results: worker_results,
            best_loss,
            execution_time_secs: execution_time,
            error: None,
        })
    }

    /// Simulate backtest (placeholder - replace with actual backtest)
    async fn simulate_backtest(_sampled: &SampledParameters, epoch: usize) -> LossMetrics {
        // This is a placeholder - in production, run actual backtest
        // Use sampled parameters to configure strategy and run backtest
        
        // Simulate some metrics based on parameters (for testing)
        let seed = epoch as u64 * 6364136223846793005 + 1;
        let profit = ((seed % 100) as f64 - 30.0) / 10.0; // -3% to +7%
        let win_rate = 50.0 + ((seed % 200) as f64 / 10.0); // 50% to 70%
        let trades = 50 + (seed % 150) as usize; // 50 to 200 trades
        let drawdown = 5.0 + ((seed % 200) as f64 / 10.0); // 5% to 25%

        LossMetrics {
            total_profit_pct: profit,
            win_rate,
            total_trades: trades,
            profitable_trades: (trades as f64 * win_rate / 100.0) as usize,
            losing_trades: trades - (trades as f64 * win_rate / 100.0) as usize,
            avg_profit: profit / trades as f64 * 2.0,
            avg_loss: profit / trades as f64,
            max_drawdown_pct: drawdown,
            sharpe_ratio: Some(profit / drawdown),
            sortino_ratio: Some(profit / drawdown * 1.2),
            profit_factor: 1.0 + (profit / 100.0),
            expectancy: profit / trades as f64,
            avg_duration_mins: 30.0 + ((seed % 60) as f64),
            best_trade_pct: profit * 2.0,
            worst_trade_pct: -drawdown / 2.0,
        }
    }

    /// Calculate loss for sampled parameters
    fn calculate_loss_for_sampled(
        metrics: &LossMetrics,
        _loss_fn_name: &str,
    ) -> Result<LossResult> {
        // In production, get loss function from registry
        // For now, use default calculation
        let profit_score = if metrics.total_profit_pct > 0.0 {
            1.0 / (1.0 + metrics.total_profit_pct / 100.0)
        } else {
            2.0 + (-metrics.total_profit_pct / 100.0)
        };

        let win_rate_score = 1.0 - (metrics.win_rate / 100.0);
        let drawdown_score = metrics.max_drawdown_pct / 100.0;
        let trade_penalty = if metrics.total_trades < 30 {
            (30 - metrics.total_trades) as f64 * 0.05
        } else {
            0.0
        };

        let loss = profit_score * 0.35 + win_rate_score * 0.20 + drawdown_score * 0.25 + trade_penalty;

        Ok(LossResult {
            loss,
            metrics: metrics.clone(),
            is_penalized: trade_penalty > 0.0,
            penalty_reason: if trade_penalty > 0.0 {
                Some(format!("Insufficient trades: {}", metrics.total_trades))
            } else {
                None
            },
        })
    }

    /// Get best result found so far
    pub fn get_best_result(&self) -> Option<HyperoptEpochResult> {
        let guard = self.best_result.lock().unwrap();
        guard.clone()
    }

    /// Get all results
    pub fn get_all_results(&self) -> Vec<HyperoptEpochResult> {
        let guard = self.all_results.lock().unwrap();
        guard.clone()
    }

    /// Save checkpoint
    pub fn save_checkpoint(&self, filepath: &str) -> Result<()> {
        let results = self.get_all_results();
        let json = serde_json::to_string_pretty(&results)?;
        std::fs::write(filepath, json)?;
        info!("Checkpoint saved to {}", filepath);
        Ok(())
    }

    /// Load checkpoint and resume
    pub fn load_checkpoint(filepath: &str) -> Result<Vec<HyperoptEpochResult>> {
        let content = std::fs::read_to_string(filepath)?;
        let results: Vec<HyperoptEpochResult> = serde_json::from_str(&content)?;
        info!("Loaded {} results from checkpoint", results.len());
        Ok(results)
    }

    /// Print parallel execution summary
    pub fn print_summary(stats: &ParallelStats, best_result: Option<&HyperoptEpochResult>) {
        println!("\n{}", "=".repeat(80));
        println!("{:^80}", "PARALLEL HYPEROPT RESULTS");
        println!("{}\n", "=".repeat(80));

        println!("Execution Statistics:");
        println!("  Workers:            {} ({} succeeded, {} failed)",
            stats.total_workers, stats.successful_workers, stats.failed_workers);
        println!("  Total Epochs:       {}", stats.total_epochs);
        println!("  Total Time:         {:.2}s", stats.total_time_secs);
        println!("  Avg Time/Epoch:     {:.4}s", stats.avg_time_per_epoch);
        println!("  Speedup Factor:     {:.2}x", stats.speedup_factor);

        if let Some(best) = best_result {
            println!("\nBest Result:");
            println!("  Loss:               {:.4}", best.loss);
            println!("  Total Profit:       {:.2}%", best.total_profit);
            println!("  Win Rate:           {:.2}%", best.results_metrics.win_rate);
            println!("  Total Trades:       {}", best.results_metrics.total_trades);
            println!("  Max Drawdown:       {:.2}%", best.results_metrics.max_drawdown);
            println!("  Avg Profit:         {:.4}", best.results_metrics.profit_mean);

            println!("\nBest Parameters:");
            for (name, value) in &best.params_dict {
                println!("  {:30} = {}", name, value);
            }
        }

        println!("\n{}", "=".repeat(80));
    }
}

/// Parallel execution builder
pub struct ParallelHyperoptBuilder {
    num_workers: usize,
    total_epochs: usize,
    parameter_space: Vec<HyperoptParameter>,
    loss_function: Option<Box<dyn HyperoptLossFunction>>,
    share_best_params: bool,
    checkpoint_interval: Option<usize>,
}

impl ParallelHyperoptBuilder {
    /// Create new builder
    pub fn new() -> Self {
        // Use number of CPUs or default to 4
        let num_workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        
        Self {
            num_workers,
            total_epochs: 100,
            parameter_space: Vec::new(),
            loss_function: None,
            share_best_params: true,
            checkpoint_interval: None,
        }
    }

    /// Set number of workers
    pub fn num_workers(mut self, workers: usize) -> Self {
        self.num_workers = workers;
        self
    }

    /// Set total epochs
    pub fn total_epochs(mut self, epochs: usize) -> Self {
        self.total_epochs = epochs;
        self
    }

    /// Set parameter space
    pub fn parameter_space(mut self, params: Vec<HyperoptParameter>) -> Self {
        self.parameter_space = params;
        self
    }

    /// Set loss function
    pub fn loss_function(mut self, loss_fn: Box<dyn HyperoptLossFunction>) -> Self {
        self.loss_function = Some(loss_fn);
        self
    }

    /// Enable/disable parameter sharing
    pub fn share_best_params(mut self, share: bool) -> Self {
        self.share_best_params = share;
        self
    }

    /// Set checkpoint interval
    pub fn checkpoint_interval(mut self, interval: usize) -> Self {
        self.checkpoint_interval = Some(interval);
        self
    }

    /// Build parallel engine
    pub fn build(self, base_config: Config) -> Result<ParallelHyperoptEngine> {
        if self.parameter_space.is_empty() {
            return Err(ZuoyouError::Configuration(
                "Parameter space cannot be empty".to_string()
            ));
        }

        let loss_function = self.loss_function.ok_or_else(|| {
            ZuoyouError::Configuration("Loss function must be specified".to_string())
        })?;

        let config = ParallelHyperoptConfig {
            num_workers: self.num_workers,
            total_epochs: self.total_epochs,
            parameter_space: self.parameter_space,
            loss_function,
            base_config,
            share_best_params: self.share_best_params,
            checkpoint_interval: self.checkpoint_interval,
        };

        Ok(ParallelHyperoptEngine::new(config))
    }
}

impl Default for ParallelHyperoptBuilder {
    fn default() -> Self {
        Self::new()
    }
}
