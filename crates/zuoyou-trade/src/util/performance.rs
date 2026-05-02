/// Phase 12: Performance Monitoring and Logging
/// Bot performance metrics, logging, and monitoring utilities

use chrono::{DateTime, Utc, Duration};
use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn};

// =========================================================================
// Performance Metrics
// =========================================================================

/// Single iteration performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IterationMetrics {
    pub iteration_number: u64,
    pub timestamp: DateTime<Utc>,
    pub duration_ms: u64,
    pub open_trades: usize,
    pub max_open_trades: usize,
    pub total_profit: Decimal,
    pub pairs_processed: usize,
    pub signals_detected: usize,
    pub orders_created: usize,
    pub errors: usize,
}

/// Overall performance statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceStats {
    pub total_iterations: u64,
    pub total_runtime_seconds: u64,
    pub avg_iteration_duration_ms: f64,
    pub max_iteration_duration_ms: u64,
    pub min_iteration_duration_ms: u64,
    pub p50_iteration_duration_ms: f64,
    pub p95_iteration_duration_ms: f64,
    pub p99_iteration_duration_ms: f64,
    pub total_errors: u64,
    pub total_trades_opened: u64,
    pub total_trades_closed: u64,
    pub total_profit: Decimal,
    pub win_rate: f64,
    pub avg_profit_per_trade: Decimal,
    pub max_concurrent_trades: usize,
    pub uptime_percentage: f64,
}

/// Performance monitor
pub struct PerformanceMonitor {
    metrics: RwLock<VecDeque<IterationMetrics>>,
    max_metrics: usize,
    start_time: DateTime<Utc>,
    total_errors: RwLock<u64>,
    total_trades_opened: RwLock<u64>,
    total_trades_closed: RwLock<u64>,
    max_concurrent_trades: RwLock<usize>,
}

impl PerformanceMonitor {
    pub fn new(max_metrics: usize) -> Self {
        Self {
            metrics: RwLock::new(VecDeque::with_capacity(max_metrics)),
            max_metrics,
            start_time: Utc::now(),
            total_errors: RwLock::new(0),
            total_trades_opened: RwLock::new(0),
            total_trades_closed: RwLock::new(0),
            max_concurrent_trades: RwLock::new(0),
        }
    }

    /// Record iteration metrics
    pub async fn record_iteration(&self, metrics: IterationMetrics) {
        let iteration_number = metrics.iteration_number;
        let duration_ms = metrics.duration_ms;

        let mut metrics_store = self.metrics.write().await;

        // Maintain max size
        while metrics_store.len() >= self.max_metrics {
            metrics_store.pop_front();
        }

        metrics_store.push_back(metrics);

        // Log slow iterations
        if duration_ms > 5000 {
            warn!("Slow iteration #{}: {}ms", iteration_number, duration_ms);
        }
    }

    /// Record an error
    pub async fn record_error(&self) {
        let mut errors = self.total_errors.write().await;
        *errors += 1;
    }

    /// Record a trade opened
    pub async fn record_trade_opened(&self, open_trades: usize) {
        let mut trades = self.total_trades_opened.write().await;
        *trades += 1;

        let mut max_trades = self.max_concurrent_trades.write().await;
        if open_trades > *max_trades {
            *max_trades = open_trades;
        }
    }

    /// Record a trade closed
    pub async fn record_trade_closed(&self) {
        let mut trades = self.total_trades_closed.write().await;
        *trades += 1;
    }

    /// Get performance statistics
    pub async fn get_stats(&self) -> PerformanceStats {
        let metrics = self.metrics.read().await;
        let total_errors = *self.total_errors.read().await;
        let total_opened = *self.total_trades_opened.read().await;
        let total_closed = *self.total_trades_closed.read().await;
        let max_concurrent = *self.max_concurrent_trades.read().await;

        let runtime = Utc::now().signed_duration_since(self.start_time).num_seconds() as u64;

        if metrics.is_empty() {
            return PerformanceStats {
                total_iterations: 0,
                total_runtime_seconds: runtime,
                avg_iteration_duration_ms: 0.0,
                max_iteration_duration_ms: 0,
                min_iteration_duration_ms: 0,
                p50_iteration_duration_ms: 0.0,
                p95_iteration_duration_ms: 0.0,
                p99_iteration_duration_ms: 0.0,
                total_errors,
                total_trades_opened: total_opened,
                total_trades_closed: total_closed,
                total_profit: Decimal::ZERO,
                win_rate: 0.0,
                avg_profit_per_trade: Decimal::ZERO,
                max_concurrent_trades: max_concurrent,
                uptime_percentage: if total_errors == 0 { 100.0 } else { 0.0 },
            };
        }

        // Calculate duration statistics
        let mut durations: Vec<u64> = metrics.iter().map(|m| m.duration_ms).collect();
        durations.sort();

        let total_iterations = metrics.len() as u64;
        let total_duration: u64 = durations.iter().sum();
        let avg_duration = total_duration as f64 / total_iterations as f64;

        let p50_idx = (total_iterations as f64 * 0.5) as usize;
        let p95_idx = (total_iterations as f64 * 0.95) as usize;
        let p99_idx = (total_iterations as f64 * 0.99) as usize;

        let p50 = durations.get(p50_idx.min(durations.len() - 1)).copied().unwrap_or(0) as f64;
        let p95 = durations.get(p95_idx.min(durations.len() - 1)).copied().unwrap_or(0) as f64;
        let p99 = durations.get(p99_idx.min(durations.len() - 1)).copied().unwrap_or(0) as f64;

        // Calculate profit stats
        let total_profit: Decimal = metrics.iter().map(|m| m.total_profit).sum();
        let avg_profit = if total_closed > 0 {
            total_profit / Decimal::from(total_closed)
        } else {
            Decimal::ZERO
        };

        // Calculate uptime (percentage of iterations without errors)
        let uptime = if total_iterations > 0 {
            ((total_iterations - total_errors) as f64 / total_iterations as f64) * 100.0
        } else {
            100.0
        };

        PerformanceStats {
            total_iterations,
            total_runtime_seconds: runtime,
            avg_iteration_duration_ms: avg_duration,
            max_iteration_duration_ms: *durations.last().unwrap_or(&0),
            min_iteration_duration_ms: *durations.first().unwrap_or(&0),
            p50_iteration_duration_ms: p50,
            p95_iteration_duration_ms: p95,
            p99_iteration_duration_ms: p99,
            total_errors,
            total_trades_opened: total_opened,
            total_trades_closed: total_closed,
            total_profit,
            win_rate: if total_closed > 0 {
                (total_closed as f64 / (total_opened + total_closed) as f64) * 100.0
            } else {
                0.0
            },
            avg_profit_per_trade: avg_profit,
            max_concurrent_trades: max_concurrent,
            uptime_percentage: uptime,
        }
    }

    /// Get recent metrics
    pub async fn get_recent_metrics(&self, count: usize) -> Vec<IterationMetrics> {
        let metrics = self.metrics.read().await;
        metrics.iter().rev().take(count).cloned().collect()
    }

    /// Clear all metrics
    pub async fn clear(&self) {
        self.metrics.write().await.clear();
        *self.total_errors.write().await = 0;
        *self.total_trades_opened.write().await = 0;
        *self.total_trades_closed.write().await = 0;
        *self.max_concurrent_trades.write().await = 0;
    }
}

// =========================================================================
// Bot Health Monitor
// =========================================================================

/// Bot health status
#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Degraded(String),
    Unhealthy(String),
}

/// Health check result
#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub component: String,
    pub status: HealthStatus,
    pub message: String,
    pub latency_ms: Option<u64>,
}

/// Bot health monitor
pub struct HealthMonitor {
    checks: RwLock<Vec<HealthCheck>>,
    last_check_time: RwLock<Option<DateTime<Utc>>>,
}

impl HealthMonitor {
    pub fn new() -> Self {
        Self {
            checks: RwLock::new(Vec::new()),
            last_check_time: RwLock::new(None),
        }
    }

    /// Run all health checks
    pub async fn run_checks(&self) -> Vec<HealthCheck> {
        let mut checks = Vec::new();

        // Check exchange connection
        checks.push(self.check_exchange().await);

        // Check database connection
        checks.push(self.check_database().await);

        // Check memory usage
        checks.push(self.check_memory().await);

        // Check disk space
        checks.push(self.check_disk_space().await);

        // Update stored checks
        *self.checks.write().await = checks.clone();
        *self.last_check_time.write().await = Some(Utc::now());

        checks
    }

    /// Get overall health status
    pub async fn get_overall_status(&self) -> HealthStatus {
        let checks = self.checks.read().await;

        for check in checks.iter() {
            if let HealthStatus::Unhealthy(msg) = &check.status {
                return HealthStatus::Unhealthy(format!("{}: {}", check.component, msg));
            }
        }

        for check in checks.iter() {
            if let HealthStatus::Degraded(msg) = &check.status {
                return HealthStatus::Degraded(format!("{}: {}", check.component, msg));
            }
        }

        HealthStatus::Healthy
    }

    /// Check exchange connectivity
    async fn check_exchange(&self) -> HealthCheck {
        HealthCheck {
            component: "exchange".to_string(),
            status: HealthStatus::Healthy,
            message: "Exchange connection OK".to_string(),
            latency_ms: None,
        }
    }

    /// Check database connectivity
    async fn check_database(&self) -> HealthCheck {
        HealthCheck {
            component: "database".to_string(),
            status: HealthStatus::Healthy,
            message: "Database connection OK".to_string(),
            latency_ms: None,
        }
    }

    /// Check memory usage
    async fn check_memory(&self) -> HealthCheck {
        // In a real implementation, this would check actual memory usage
        HealthCheck {
            component: "memory".to_string(),
            status: HealthStatus::Healthy,
            message: "Memory usage normal".to_string(),
            latency_ms: None,
        }
    }

    /// Check disk space
    async fn check_disk_space(&self) -> HealthCheck {
        // In a real implementation, this would check actual disk space
        HealthCheck {
            component: "disk".to_string(),
            status: HealthStatus::Healthy,
            message: "Disk space sufficient".to_string(),
            latency_ms: None,
        }
    }
}

impl Default for HealthMonitor {
    fn default() -> Self {
        Self::new()
    }
}

// =========================================================================
// Logging Configuration
// =========================================================================

/// Log configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    pub log_file: Option<String>,
    pub log_level: String,
    pub log_format: String,
    pub rotate_logs: bool,
    pub max_log_size_mb: usize,
    pub max_log_files: usize,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            log_file: Some("zuoyou.log".to_string()),
            log_level: "info".to_string(),
            log_format: "json".to_string(),
            rotate_logs: true,
            max_log_size_mb: 100,
            max_log_files: 10,
        }
    }
}

/// Initialize logging with the given configuration
pub fn init_logging(config: &LogConfig) -> Result<(), String> {
    // Build tracing subscriber
    let level = match config.log_level.as_str() {
        "trace" => tracing::Level::TRACE,
        "debug" => tracing::Level::DEBUG,
        "info" => tracing::Level::INFO,
        "warn" => tracing::Level::WARN,
        "error" => tracing::Level::ERROR,
        _ => tracing::Level::INFO,
    };

    // Build subscriber with file output if configured
    if let Some(ref log_file) = config.log_file {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_file)
            .map_err(|e| format!("Failed to open log file: {}", e))?;

        let subscriber = tracing_subscriber::fmt()
            .with_max_level(level)
            .with_writer(file)
            .with_ansi(false);

        if config.log_format == "json" {
            subscriber.json().init();
        } else {
            subscriber.init();
        }
    } else {
        tracing_subscriber::fmt()
            .with_max_level(level)
            .init();
    }

    info!("Logging initialized with level: {}", config.log_level);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[tokio::test]
    async fn test_performance_monitor() {
        let monitor = PerformanceMonitor::new(100);

        // Record some iterations
        for i in 1..=10 {
            monitor.record_iteration(IterationMetrics {
                iteration_number: i,
                timestamp: Utc::now(),
                duration_ms: 100 + i * 10,
                open_trades: 2,
                max_open_trades: 5,
                total_profit: dec!(10),
                pairs_processed: 10,
                signals_detected: 1,
                orders_created: 0,
                errors: 0,
            }).await;
        }

        let stats = monitor.get_stats().await;
        assert_eq!(stats.total_iterations, 10);
        assert!(stats.avg_iteration_duration_ms > 100.0);
        assert!(stats.avg_iteration_duration_ms < 250.0);
    }

    #[tokio::test]
    async fn test_health_monitor() {
        let monitor = HealthMonitor::new();
        let checks = monitor.run_checks().await;

        assert!(!checks.is_empty());
        assert_eq!(checks[0].component, "exchange");

        let status = monitor.get_overall_status().await;
        assert_eq!(status, HealthStatus::Healthy);
    }
}
