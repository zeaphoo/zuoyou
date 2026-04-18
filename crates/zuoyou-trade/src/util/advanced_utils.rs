/// Advanced utilities
/// Including: system info, performance profiling, logging mixin,
/// timing utilities, periodic cache, datetime utilities
use chrono::{DateTime, Duration, Utc, Timelike};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::time::{Duration as StdDuration, Instant};
use std::sync::{Arc, Mutex};
use tracing::{debug, info, warn};

/// System information collector
pub struct SystemInfo;

impl SystemInfo {
    /// Get system information
    pub fn get_system_info() -> SystemInfoReport {
        let memory_info = Self::get_memory_info();
        let cpu_info = Self::get_cpu_info();
        
        SystemInfoReport {
            memory_info,
            cpu_info,
            uptime_secs: Self::get_uptime(),
            timestamp: Utc::now(),
        }
    }
    
    /// Get memory information
    fn get_memory_info() -> MemoryInfo {
        // Try to read from /proc/meminfo on Linux
        #[cfg(target_os = "linux")]
        {
            if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
                let mut total_kb = 0u64;
                let mut available_kb = 0u64;
                
                for line in content.lines() {
                    if line.starts_with("MemTotal:") {
                        if let Some(value) = line.split_whitespace().nth(1) {
                            total_kb = value.parse().unwrap_or(0);
                        }
                    } else if line.starts_with("MemAvailable:") {
                        if let Some(value) = line.split_whitespace().nth(1) {
                            available_kb = value.parse().unwrap_or(0);
                        }
                    }
                }
                
                let total_mb = total_kb / 1024;
                let available_mb = available_kb / 1024;
                let used_mb = total_mb - available_mb;
                let usage_percent = if total_mb > 0 {
                    (used_mb as f64 / total_mb as f64) * 100.0
                } else {
                    0.0
                };
                
                return MemoryInfo {
                    total_mb,
                    used_mb,
                    available_mb,
                    usage_percent,
                };
            }
        }
        
        // Fallback for other platforms or if reading fails
        MemoryInfo {
            total_mb: 0,
            used_mb: 0,
            available_mb: 0,
            usage_percent: 0.0,
        }
    }
    
    /// Get CPU information
    fn get_cpu_info() -> CpuInfo {
        // Try to read from /proc/cpuinfo on Linux
        #[cfg(target_os = "linux")]
        {
            if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
                let cpu_count = content.matches("processor").count();
                
                // Try to get load average
                let load_avg = Self::get_load_average();
                
                return CpuInfo {
                    cpu_count,
                    load_avg,
                };
            }
        }
        
        // Fallback
        CpuInfo {
            cpu_count: num_cpus::get(),
            load_avg: None,
        }
    }
    
    /// Get load average (Linux only)
    fn get_load_average() -> Option<(f64, f64, f64)> {
        #[cfg(target_os = "linux")]
        {
            if let Ok(content) = std::fs::read_to_string("/proc/loadavg") {
                let parts: Vec<&str> = content.split_whitespace().collect();
                if parts.len() >= 3 {
                    let load1: f64 = parts[0].parse().unwrap_or(0.0);
                    let load5: f64 = parts[1].parse().unwrap_or(0.0);
                    let load15: f64 = parts[2].parse().unwrap_or(0.0);
                    return Some((load1, load5, load15));
                }
            }
        }
        None
    }
    
    /// Get process uptime in seconds
    fn get_uptime() -> u64 {
        // This would need to track process start time
        // For now, return 0
        0
    }
}

/// System information report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfoReport {
    pub memory_info: MemoryInfo,
    pub cpu_info: CpuInfo,
    pub uptime_secs: u64,
    pub timestamp: DateTime<Utc>,
}

/// Memory information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
    pub usage_percent: f64,
}

/// CPU information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub cpu_count: usize,
    pub load_avg: Option<(f64, f64, f64)>,  // 1min, 5min, 15min
}

/// Performance profiler
pub struct PerformanceProfiler {
    measurements: HashMap<String, Vec<Measurement>>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Measurement {
    duration: StdDuration,
    timestamp: DateTime<Utc>,
}

impl PerformanceProfiler {
    pub fn new() -> Self {
        Self {
            measurements: HashMap::new(),
        }
    }
    
    /// Measure execution time of a function
    pub fn measure<F, T>(&mut self, name: &str, f: F) -> T
    where
        F: FnOnce() -> T,
    {
        let start = Instant::now();
        let result = f();
        let duration = start.elapsed();
        
        self.measurements
            .entry(name.to_string())
            .or_insert_with(Vec::new)
            .push(Measurement {
                duration,
                timestamp: Utc::now(),
            });
        
        debug!("{} took {:.2}ms", name, duration.as_secs_f64() * 1000.0);
        
        result
    }
    
    /// Get statistics for a measurement
    pub fn get_stats(&self, name: &str) -> Option<MeasurementStats> {
        let measurements = self.measurements.get(name)?;
        
        if measurements.is_empty() {
            return None;
        }
        
        let total: StdDuration = measurements.iter()
            .map(|m| m.duration)
            .sum();
        
        let min = measurements.iter()
            .map(|m| m.duration)
            .min()
            .unwrap();
        
        let max = measurements.iter()
            .map(|m| m.duration)
            .max()
            .unwrap();
        
        let avg = total / measurements.len() as u32;
        
        Some(MeasurementStats {
            name: name.to_string(),
            count: measurements.len(),
            total,
            min,
            max,
            avg,
        })
    }
    
    /// Get all measurement names
    pub fn get_measurement_names(&self) -> Vec<String> {
        self.measurements.keys().cloned().collect()
    }
    
    /// Clear all measurements
    pub fn clear(&mut self) {
        self.measurements.clear();
    }
}

/// Measurement statistics
#[derive(Debug, Clone)]
pub struct MeasurementStats {
    pub name: String,
    pub count: usize,
    pub total: StdDuration,
    pub min: StdDuration,
    pub max: StdDuration,
    pub avg: StdDuration,
}

/// Logging mixin - provides consistent logging across modules
pub trait LoggingMixin {
    fn get_logger_name(&self) -> &str;
    
    fn log_debug(&self, message: &str) {
        debug!("[{}] {}", self.get_logger_name(), message);
    }
    
    fn log_info(&self, message: &str) {
        info!("[{}] {}", self.get_logger_name(), message);
    }
    
    fn log_warn(&self, message: &str) {
        warn!("[{}] {}", self.get_logger_name(), message);
    }
    
    fn log_once(&self, message: &str, logged_messages: &mut HashMap<String, DateTime<Utc>>) {
        let now = Utc::now();
        
        // Only log if not logged in the last hour
        if let Some(last_logged) = logged_messages.get(message) {
            if now - *last_logged < Duration::hours(1) {
                return;
            }
        }
        
        self.log_info(message);
        logged_messages.insert(message.to_string(), now);
    }
}

/// Timer - measure execution time
pub struct MeasureTime {
    name: String,
    start: Instant,
}

impl MeasureTime {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            start: Instant::now(),
        }
    }
    
    /// Get elapsed time
    pub fn elapsed(&self) -> StdDuration {
        self.start.elapsed()
    }
    
    /// Get elapsed time in milliseconds
    pub fn elapsed_ms(&self) -> f64 {
        self.elapsed().as_secs_f64() * 1000.0
    }
}

impl Drop for MeasureTime {
    fn drop(&mut self) {
        let elapsed = self.elapsed_ms();
        debug!("{} took {:.2}ms", self.name, elapsed);
    }
}

/// Periodic cache - caches values with TTL
pub struct PeriodicCache<T> {
    value: Option<(T, DateTime<Utc>)>,
    ttl: Duration,
}

impl<T: Clone> PeriodicCache<T> {
    /// Create a new periodic cache with TTL in seconds
    pub fn new(ttl_seconds: i64) -> Self {
        Self {
            value: None,
            ttl: Duration::seconds(ttl_seconds),
        }
    }
    
    /// Get cached value if not expired
    pub fn get(&self) -> Option<T> {
        if let Some((value, timestamp)) = &self.value {
            if Utc::now() - *timestamp < self.ttl {
                return Some(value.clone());
            }
        }
        None
    }
    
    /// Set cached value
    pub fn set(&mut self, value: T) {
        self.value = Some((value, Utc::now()));
    }
    
    /// Clear cache
    pub fn clear(&mut self) {
        self.value = None;
    }
    
    /// Check if cache is expired
    pub fn is_expired(&self) -> bool {
        self.get().is_none()
    }
}

/// Thread-safe periodic cache
pub struct ThreadSafeCache<T: Clone + Send + Sync> {
    cache: Arc<Mutex<PeriodicCache<T>>>,
}

impl<T: Clone + Send + Sync> ThreadSafeCache<T> {
    pub fn new(ttl_seconds: i64) -> Self {
        Self {
            cache: Arc::new(Mutex::new(PeriodicCache::new(ttl_seconds))),
        }
    }
    
    pub fn get(&self) -> Option<T> {
        self.cache.lock().unwrap().get()
    }
    
    pub fn set(&self, value: T) {
        self.cache.lock().unwrap().set(value);
    }
    
    pub fn clear(&self) {
        self.cache.lock().unwrap().clear();
    }
}

/// Date/time utilities
pub struct DateTimeUtils;

impl DateTimeUtils {
    /// Format duration to human-readable string
    pub fn format_duration(duration: StdDuration) -> String {
        let total_secs = duration.as_secs();
        let days = total_secs / 86400;
        let hours = (total_secs % 86400) / 3600;
        let minutes = (total_secs % 3600) / 60;
        let secs = total_secs % 60;
        
        if days > 0 {
            format!("{}d {}h {}m {}s", days, hours, minutes, secs)
        } else if hours > 0 {
            format!("{}h {}m {}s", hours, minutes, secs)
        } else if minutes > 0 {
            format!("{}m {}s", minutes, secs)
        } else {
            format!("{}s", secs)
        }
    }
    
    /// Format datetime to string
    pub fn format_datetime(dt: DateTime<Utc>) -> String {
        dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()
    }
    
    /// Parse datetime from string
    pub fn parse_datetime(s: &str) -> Option<DateTime<Utc>> {
        chrono::DateTime::parse_from_rfc3339(s)
            .ok()
            .map(|dt| dt.with_timezone(&Utc))
    }
    
    /// Get time difference as human-readable string
    pub fn time_diff(from: DateTime<Utc>, to: DateTime<Utc>) -> String {
        let duration = to - from;
        Self::format_chrono_duration(duration)
    }
    
    /// Format chrono duration
    pub fn format_chrono_duration(duration: Duration) -> String {
        let total_secs = duration.num_seconds().abs();
        let days = total_secs / 86400;
        let hours = (total_secs % 86400) / 3600;
        let minutes = (total_secs % 3600) / 60;
        let secs = total_secs % 60;
        
        if duration.num_seconds() < 0 {
            if days > 0 {
                format!("-{}d {}h {}m {}s", days, hours, minutes, secs)
            } else if hours > 0 {
                format!("-{}h {}m {}s", hours, minutes, secs)
            } else if minutes > 0 {
                format!("-{}m {}s", minutes, secs)
            } else {
                format!("-{}s", secs)
            }
        } else {
            if days > 0 {
                format!("{}d {}h {}m {}s", days, hours, minutes, secs)
            } else if hours > 0 {
                format!("{}h {}m {}s", hours, minutes, secs)
            } else if minutes > 0 {
                format!("{}m {}s", minutes, secs)
            } else {
                format!("{}s", secs)
            }
        }
    }
    
    /// Round down to nearest minute
    pub fn floor_minute(dt: DateTime<Utc>) -> DateTime<Utc> {
        dt.with_second(0).unwrap_or(dt)
    }
    
    /// Round down to nearest hour
    pub fn floor_hour(dt: DateTime<Utc>) -> DateTime<Utc> {
        dt.with_minute(0).unwrap_or(dt).with_second(0).unwrap_or(dt)
    }
    
    /// Round down to nearest day
    pub fn floor_day(dt: DateTime<Utc>) -> DateTime<Utc> {
        dt.with_hour(0).unwrap_or(dt)
            .with_minute(0).unwrap_or(dt)
            .with_second(0).unwrap_or(dt)
    }
}
