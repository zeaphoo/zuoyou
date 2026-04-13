/// Advanced hyperopt features
/// Including: Optuna integration, space definitions, caching, epochs management,
/// early stopping, loss functions library, detailed output, epoch analysis, export
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;

use crate::errors::{Result, ZuoyouError};

// ==================== Optuna Integration ====================

/// Optuna sampler types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OptunaSampler {
    TPESampler,
    RandomSampler,
    GridSampler,
    CmaEsSampler,
}

/// Optuna study direction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StudyDirection {
    Minimize,
    Maximize,
}

/// Optuna integration wrapper
pub struct OptunaIntegration {
    pub sampler: OptunaSampler,
    pub direction: StudyDirection,
    pub n_trials: usize,
    pub timeout_seconds: Option<u64>,
    pub study_name: String,
    pub storage_url: Option<String>,
}

impl OptunaIntegration {
    pub fn new(
        sampler: OptunaSampler,
        direction: StudyDirection,
        n_trials: usize,
    ) -> Self {
        Self {
            sampler,
            direction,
            n_trials,
            timeout_seconds: None,
            study_name: format!("study_{}", Utc::now().timestamp()),
            storage_url: None,
        }
    }
    
    /// Create TPE sampler (default)
    pub fn tpe_sampler(n_trials: usize) -> Self {
        Self::new(OptunaSampler::TPESampler, StudyDirection::Minimize, n_trials)
    }
    
    /// Create random sampler
    pub fn random_sampler(n_trials: usize) -> Self {
        Self::new(OptunaSampler::RandomSampler, StudyDirection::Minimize, n_trials)
    }
    
    /// Set timeout
    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = Some(seconds);
        self
    }
    
    /// Set study name
    pub fn with_study_name(mut self, name: String) -> Self {
        self.study_name = name;
        self
    }
    
    /// Set storage
    pub fn with_storage(mut self, url: String) -> Self {
        self.storage_url = Some(url);
        self
    }
}

// ==================== Advanced Space Definitions ====================

/// Advanced parameter space with distributions
pub struct AdvancedSpaceDefinition {
    pub spaces: HashMap<String, SpaceParameter>,
}

/// Space parameter with distribution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceParameter {
    pub name: String,
    pub param_type: String,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub step: Option<f64>,
    pub choices: Option<Vec<String>>,
    pub distribution: String,  // "uniform", "loguniform", "normal", "categorical"
    pub default: Option<f64>,
}

impl AdvancedSpaceDefinition {
    pub fn new() -> Self {
        Self {
            spaces: HashMap::new(),
        }
    }
    
    /// Add integer space with step
    pub fn add_int_space(
        &mut self,
        name: &str,
        low: i64,
        high: i64,
        step: Option<i64>,
    ) {
        self.spaces.insert(name.to_string(), SpaceParameter {
            name: name.to_string(),
            param_type: "int".to_string(),
            low: Some(low as f64),
            high: Some(high as f64),
            step: step.map(|s| s as f64),
            choices: None,
            distribution: "uniform".to_string(),
            default: None,
        });
    }
    
    /// Add float space with log-uniform distribution
    pub fn add_loguniform_space(
        &mut self,
        name: &str,
        low: f64,
        high: f64,
    ) {
        self.spaces.insert(name.to_string(), SpaceParameter {
            name: name.to_string(),
            param_type: "float".to_string(),
            low: Some(low),
            high: Some(high),
            step: None,
            choices: None,
            distribution: "loguniform".to_string(),
            default: None,
        });
    }
    
    /// Add normal distribution space
    pub fn add_normal_space(
        &mut self,
        name: &str,
        mu: f64,
        sigma: f64,
    ) {
        self.spaces.insert(name.to_string(), SpaceParameter {
            name: name.to_string(),
            param_type: "float".to_string(),
            low: Some(mu - 3.0 * sigma),
            high: Some(mu + 3.0 * sigma),
            step: None,
            choices: None,
            distribution: "normal".to_string(),
            default: Some(mu),
        });
    }
    
    /// Add categorical space
    pub fn add_categorical_space(
        &mut self,
        name: &str,
        choices: Vec<String>,
    ) {
        self.spaces.insert(name.to_string(), SpaceParameter {
            name: name.to_string(),
            param_type: "categorical".to_string(),
            low: None,
            high: None,
            step: None,
            choices: Some(choices),
            distribution: "categorical".to_string(),
            default: None,
        });
    }
    
    /// Get space by name
    pub fn get_space(&self, name: &str) -> Option<&SpaceParameter> {
        self.spaces.get(name)
    }
}

// ==================== Hyperopt Output Caching ====================

/// Hyperopt cache manager
pub struct HyperoptCacheManager {
    cache: HashMap<String, HyperoptCacheEntry>,
    cache_enabled: bool,
    max_cache_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HyperoptCacheEntry {
    pub params_hash: String,
    pub loss: f64,
    pub metrics: HashMap<String, f64>,
    pub timestamp: DateTime<Utc>,
}

impl HyperoptCacheManager {
    pub fn new(cache_enabled: bool, max_cache_size: usize) -> Self {
        Self {
            cache: HashMap::new(),
            cache_enabled,
            max_cache_size,
        }
    }
    
    /// Generate params hash
    pub fn generate_params_hash(params: &HashMap<String, serde_json::Value>) -> String {
        let json = serde_json::to_string(params).unwrap_or_default();
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        json.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }
    
    /// Check if params are cached
    pub fn is_cached(&self, params_hash: &str) -> bool {
        self.cache.contains_key(params_hash)
    }
    
    /// Get cached result
    pub fn get_cached(&self, params_hash: &str) -> Option<(f64, HashMap<String, f64>)> {
        self.cache.get(params_hash).map(|entry| {
            (entry.loss, entry.metrics.clone())
        })
    }
    
    /// Cache result
    pub fn cache_result(
        &mut self,
        params_hash: &str,
        loss: f64,
        metrics: HashMap<String, f64>,
    ) {
        if self.cache.len() >= self.max_cache_size {
            // Remove oldest entry
            if let Some(oldest_key) = self.cache.iter()
                .min_by_key(|(_, entry)| entry.timestamp)
                .map(|(key, _)| key.clone())
            {
                self.cache.remove(&oldest_key);
            }
        }
        
        self.cache.insert(params_hash.to_string(), HyperoptCacheEntry {
            params_hash: params_hash.to_string(),
            loss,
            metrics,
            timestamp: Utc::now(),
        });
    }
    
    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
    
    /// Get cache stats
    pub fn get_cache_stats(&self) -> HyperoptCacheStats {
        HyperoptCacheStats {
            size: self.cache.len(),
            max_size: self.max_cache_size,
            enabled: self.cache_enabled,
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptCacheStats {
    pub size: usize,
    pub max_size: usize,
    pub enabled: bool,
}

// ==================== Epochs Management ====================

/// Epochs manager
pub struct EpochsManager {
    pub total_epochs: usize,
    pub current_epoch: usize,
    pub epochs_per_parallel: usize,
    pub start_time: DateTime<Utc>,
    pub epoch_times: Vec<f64>,
}

impl EpochsManager {
    pub fn new(total_epochs: usize, epochs_per_parallel: usize) -> Self {
        Self {
            total_epochs,
            current_epoch: 0,
            epochs_per_parallel,
            start_time: Utc::now(),
            epoch_times: Vec::new(),
        }
    }
    
    /// Start epoch
    pub fn start_epoch(&mut self, epoch: usize) {
        self.current_epoch = epoch;
    }
    
    /// End epoch
    pub fn end_epoch(&mut self, duration_seconds: f64) {
        self.epoch_times.push(duration_seconds);
    }
    
    /// Get progress
    pub fn get_progress(&self) -> f64 {
        if self.total_epochs == 0 {
            0.0
        } else {
            self.current_epoch as f64 / self.total_epochs as f64
        }
    }
    
    /// Get ETA
    pub fn get_eta_seconds(&self) -> f64 {
        if self.epoch_times.is_empty() {
            return 0.0;
        }
        
        let avg_time = self.epoch_times.iter().sum::<f64>() / self.epoch_times.len() as f64;
        let remaining_epochs = self.total_epochs - self.current_epoch;
        avg_time * remaining_epochs as f64
    }
    
    /// Get average epoch time
    pub fn get_avg_epoch_time(&self) -> f64 {
        if self.epoch_times.is_empty() {
            0.0
        } else {
            self.epoch_times.iter().sum::<f64>() / self.epoch_times.len() as f64
        }
    }
}

// ==================== Early Stopping ====================

/// Early stopping manager
pub struct EarlyStoppingManager {
    pub patience: usize,
    pub min_delta: f64,
    pub best_loss: Option<f64>,
    pub epochs_without_improvement: usize,
    pub stopped: bool,
}

impl EarlyStoppingManager {
    pub fn new(patience: usize, min_delta: f64) -> Self {
        Self {
            patience,
            min_delta,
            best_loss: None,
            epochs_without_improvement: 0,
            stopped: false,
        }
    }
    
    /// Check if should stop
    pub fn check_early_stopping(&mut self, current_loss: f64) -> bool {
        if self.stopped {
            return true;
        }
        
        match self.best_loss {
            Some(best) => {
                if current_loss < best - self.min_delta {
                    // Improved
                    self.best_loss = Some(current_loss);
                    self.epochs_without_improvement = 0;
                } else {
                    // No improvement
                    self.epochs_without_improvement += 1;
                    
                    if self.epochs_without_improvement >= self.patience {
                        self.stopped = true;
                        info!(
                            "Early stopping triggered after {} epochs without improvement",
                            self.epochs_without_improvement
                        );
                        return true;
                    }
                }
            }
            None => {
                // First epoch
                self.best_loss = Some(current_loss);
            }
        }
        
        false
    }
    
    /// Reset early stopping
    pub fn reset(&mut self) {
        self.best_loss = None;
        self.epochs_without_improvement = 0;
        self.stopped = false;
    }
}

// ==================== Detailed Output ====================

/// Detailed hyperopt output
pub struct DetailedHyperoptOutput {
    pub epoch_details: Vec<EpochDetail>,
    pub best_params: HashMap<String, serde_json::Value>,
    pub best_loss: f64,
}

/// Epoch detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochDetail {
    pub epoch: usize,
    pub params: HashMap<String, serde_json::Value>,
    pub loss: f64,
    pub metrics: HashMap<String, f64>,
    pub is_best: bool,
    pub duration_seconds: f64,
}

impl DetailedHyperoptOutput {
    pub fn new() -> Self {
        Self {
            epoch_details: Vec::new(),
            best_params: HashMap::new(),
            best_loss: f64::INFINITY,
        }
    }
    
    /// Add epoch result
    pub fn add_epoch(
        &mut self,
        epoch: usize,
        params: HashMap<String, serde_json::Value>,
        loss: f64,
        metrics: HashMap<String, f64>,
        duration_seconds: f64,
    ) {
        let is_best = loss < self.best_loss;
        
        if is_best {
            self.best_params = params.clone();
            self.best_loss = loss;
        }
        
        self.epoch_details.push(EpochDetail {
            epoch,
            params,
            loss,
            metrics,
            is_best,
            duration_seconds,
        });
    }
    
    /// Get best epoch
    pub fn get_best_epoch(&self) -> Option<&EpochDetail> {
        self.epoch_details.iter()
            .find(|e| e.is_best)
    }
    
    /// Format detailed output
    pub fn format_detailed_output(&self) -> String {
        let mut output = String::new();
        output.push_str("=== Hyperopt Detailed Results ===\n\n");
        
        output.push_str(&format!("Total epochs: {}\n", self.epoch_details.len()));
        output.push_str(&format!("Best loss: {:.6}\n\n", self.best_loss));
        
        output.push_str("Best parameters:\n");
        for (key, value) in &self.best_params {
            output.push_str(&format!("  {}: {}\n", key, value));
        }
        
        output.push_str("\nEpoch history:\n");
        for detail in &self.epoch_details {
            let marker = if detail.is_best { " [BEST]" } else { "" };
            output.push_str(&format!(
                "Epoch {}: loss={:.6}{} ({}s)\n",
                detail.epoch,
                detail.loss,
                marker,
                detail.duration_seconds
            ));
        }
        
        output
    }
}

// ==================== Per-Epoch Analysis ====================

/// Epoch analyzer
pub struct EpochAnalyzer;

impl EpochAnalyzer {
    /// Analyze epoch results
    pub fn analyze_epoch(epoch_detail: &EpochDetail) -> EpochAnalysis {
        let profit = epoch_detail.metrics.get("profit").copied().unwrap_or(0.0);
        let win_rate = epoch_detail.metrics.get("win_rate").copied().unwrap_or(0.0);
        let total_trades = epoch_detail.metrics.get("total_trades").copied().unwrap_or(0.0) as usize;
        let max_drawdown = epoch_detail.metrics.get("max_drawdown").copied().unwrap_or(0.0);
        let sharpe_ratio = epoch_detail.metrics.get("sharpe_ratio").copied().unwrap_or(0.0);
        
        EpochAnalysis {
            epoch: epoch_detail.epoch,
            loss: epoch_detail.loss,
            profit,
            win_rate,
            total_trades,
            max_drawdown,
            sharpe_ratio,
            risk_reward_ratio: if max_drawdown != 0.0 {
                profit / max_drawdown.abs()
            } else {
                0.0
            },
            quality_score: Self::calculate_quality_score(profit, win_rate, sharpe_ratio, max_drawdown),
        }
    }
    
    /// Calculate quality score
    fn calculate_quality_score(
        profit: f64,
        win_rate: f64,
        sharpe_ratio: f64,
        max_drawdown: f64,
    ) -> f64 {
        // Weighted combination of metrics
        let profit_score = profit.max(0.0);
        let win_rate_score = win_rate * 100.0;
        let sharpe_score = sharpe_ratio.max(0.0) * 10.0;
        let drawdown_penalty = max_drawdown.abs();
        
        profit_score + win_rate_score + sharpe_score - drawdown_penalty
    }
    
    /// Analyze all epochs
    pub fn analyze_all_epochs(epoch_details: &[EpochDetail]) -> Vec<EpochAnalysis> {
        epoch_details.iter()
            .map(Self::analyze_epoch)
            .collect()
    }
}

/// Epoch analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochAnalysis {
    pub epoch: usize,
    pub loss: f64,
    pub profit: f64,
    pub win_rate: f64,
    pub total_trades: usize,
    pub max_drawdown: f64,
    pub sharpe_ratio: f64,
    pub risk_reward_ratio: f64,
    pub quality_score: f64,
}

// ==================== Hyperopt Export ====================

/// Hyperopt export formats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HyperoptExportFormat {
    JSON,
    CSV,
    YAML,
    Pickle,
}

/// Hyperopt exporter
pub struct HyperoptExporter;

impl HyperoptExporter {
    /// Export hyperopt results to JSON
    pub fn export_to_json(
        results: &[EpochDetail],
        best_params: &HashMap<String, serde_json::Value>,
        output_path: &str,
    ) -> Result<()> {
        let export_data = HyperoptExportData {
            best_params: best_params.clone(),
            epochs: results.to_vec(),
            total_epochs: results.len(),
            export_timestamp: Utc::now(),
        };
        
        let json = serde_json::to_string_pretty(&export_data)
            .map_err(|e| ZuoyouError::Configuration(format!("JSON export failed: {}", e)))?;
        
        std::fs::write(output_path, json)
            .map_err(|e| ZuoyouError::Configuration(format!("File write failed: {}", e)))?;
        
        info!("Hyperopt results exported to {}", output_path);
        Ok(())
    }
    
    /// Export to CSV
    pub fn export_to_csv(results: &[EpochDetail], output_path: &str) -> Result<()> {
        let mut csv = String::new();
        
        // Header
        csv.push_str("epoch,loss,profit,win_rate,total_trades,max_drawdown,sharpe_ratio,is_best\n");
        
        // Data
        for detail in results {
            let profit = detail.metrics.get("profit").copied().unwrap_or(0.0);
            let win_rate = detail.metrics.get("win_rate").copied().unwrap_or(0.0);
            let total_trades = detail.metrics.get("total_trades").copied().unwrap_or(0.0);
            let max_drawdown = detail.metrics.get("max_drawdown").copied().unwrap_or(0.0);
            let sharpe_ratio = detail.metrics.get("sharpe_ratio").copied().unwrap_or(0.0);
            
            csv.push_str(&format!(
                "{},{:.6},{:.2},{:.4},{:.0},{:.4},{:.4},{}\n",
                detail.epoch,
                detail.loss,
                profit,
                win_rate,
                total_trades,
                max_drawdown,
                sharpe_ratio,
                detail.is_best
            ));
        }
        
        std::fs::write(output_path, csv)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV export failed: {}", e)))?;
        
        info!("Hyperopt results exported to CSV: {}", output_path);
        Ok(())
    }
    
    /// Export best parameters only
    pub fn export_best_params(
        best_params: &HashMap<String, serde_json::Value>,
        output_path: &str,
    ) -> Result<()> {
        let json = serde_json::to_string_pretty(best_params)
            .map_err(|e| ZuoyouError::Configuration(format!("JSON export failed: {}", e)))?;
        
        std::fs::write(output_path, json)
            .map_err(|e| ZuoyouError::Configuration(format!("File write failed: {}", e)))?;
        
        info!("Best parameters exported to {}", output_path);
        Ok(())
    }
}

/// Export data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptExportData {
    pub best_params: HashMap<String, serde_json::Value>,
    pub epochs: Vec<EpochDetail>,
    pub total_epochs: usize,
    pub export_timestamp: DateTime<Utc>,
}
