/// Time utilities
pub mod time_utils {
    use chrono::{DateTime, Utc};
    
    /// Get current timestamp in milliseconds
    pub fn current_timestamp_ms() -> i64 {
        Utc::now().timestamp_millis()
    }
    
    /// Get current timestamp in seconds
    pub fn current_timestamp_s() -> u64 {
        Utc::now().timestamp() as u64
    }
    
    /// Format timestamp to ISO string
    pub fn format_timestamp_iso(timestamp: i64) -> String {
        let dt = DateTime::from_timestamp_millis(timestamp)
            .unwrap_or_else(|| Utc::now());
        dt.to_rfc3339()
    }
    
    /// Parse ISO string to timestamp
    pub fn parse_timestamp_iso(iso: &str) -> Option<i64> {
        DateTime::parse_from_rfc3339(iso)
            .ok()
            .map(|dt| dt.timestamp_millis())
    }
    
    /// Format duration in human readable format
    pub fn format_duration(seconds: u64) -> String {
        let days = seconds / 86400;
        let hours = (seconds % 86400) / 3600;
        let minutes = (seconds % 3600) / 60;
        let secs = seconds % 60;
        
        if days > 0 {
            format!("{}d {}h {}m", days, hours, minutes)
        } else if hours > 0 {
            format!("{}h {}m", hours, minutes)
        } else if minutes > 0 {
            format!("{}m {}s", minutes, secs)
        } else {
            format!("{}s", secs)
        }
    }
    
    /// Humanize timestamp (e.g., "2 hours ago")
    pub fn humanize_timestamp(timestamp: i64) -> String {
        let now = current_timestamp_ms();
        let diff = now - timestamp;
        
        let seconds = diff / 1000;
        let minutes = seconds / 60;
        let hours = minutes / 60;
        let days = hours / 24;
        
        if days > 0 {
            format!("{} days ago", days)
        } else if hours > 0 {
            format!("{} hours ago", hours)
        } else if minutes > 0 {
            format!("{} minutes ago", minutes)
        } else {
            format!("{} seconds ago", seconds)
        }
    }
}

/// Number formatting utilities
pub mod format_utils {
    use rust_decimal::Decimal;
    
    /// Format number with precision
    pub fn format_number(value: f64, precision: usize) -> String {
        format!("{:.precision$}", value, precision = precision)
    }
    
    /// Format percentage
    pub fn format_pct(value: f64) -> String {
        format!("{:.2}%", value)
    }
    
    /// Format coin value
    pub fn format_coin(value: f64, currency: &str) -> String {
        format!("{:.8} {}", value, currency)
    }
    
    /// Format currency
    pub fn format_currency(value: f64, currency: &str) -> String {
        format!("{:.2} {}", value, currency)
    }
    
    /// Round value to precision
    pub fn round_value(value: f64, precision: usize) -> f64 {
        let multiplier = 10_f64.powi(precision as i32);
        (value * multiplier).round() / multiplier
    }
    
    /// Format decimal with precision
    pub fn format_decimal(value: Decimal, precision: usize) -> String {
        format!("{:.precision$}", value, precision = precision)
    }
}

/// String utilities
pub mod string_utils {
    /// Truncate string with ellipsis
    pub fn truncate(s: &str, max_length: usize) -> String {
        if s.len() <= max_length {
            s.to_string()
        } else {
            format!("{}...", &s[..max_length - 3])
        }
    }
    
    /// Pad string to length
    pub fn pad_right(s: &str, length: usize) -> String {
        if s.len() >= length {
            s.to_string()
        } else {
            format!("{:<width$}", s, width = length)
        }
    }
    
    /// Pad string to length (left)
    pub fn pad_left(s: &str, length: usize) -> String {
        if s.len() >= length {
            s.to_string()
        } else {
            format!("{:>width$}", s, width = length)
        }
    }
    
    /// Pluralize word
    pub fn plural<'a>(count: usize, singular: &'a str, plural: &'a str) -> &'a str {
        if count == 1 {
            singular
        } else {
            plural
        }
    }
}

/// File utilities
pub mod file_utils {
    use std::path::Path;
    
    /// Ensure directory exists
    pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
        if !path.exists() {
            std::fs::create_dir_all(path)?;
        }
        Ok(())
    }
    
    /// Read JSON file
    pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse JSON: {}", e))
    }
    
    /// Write JSON file
    pub fn write_json<T: serde::Serialize>(path: &Path, data: &T) -> Result<(), String> {
        let content = serde_json::to_string_pretty(data)
            .map_err(|e| format!("Failed to serialize JSON: {}", e))?;
        
        std::fs::write(path, content)
            .map_err(|e| format!("Failed to write file: {}", e))
    }
    
    /// Get file modification time
    pub fn get_file_mtime(path: &Path) -> Option<u64> {
        std::fs::metadata(path)
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
    }
}

/// Progress bar utility
pub struct ProgressBar {
    total: usize,
    current: usize,
    width: usize,
}

impl ProgressBar {
    pub fn new(total: usize, width: usize) -> Self {
        Self {
            total,
            current: 0,
            width,
        }
    }
    
    /// Update progress
    pub fn update(&mut self, current: usize) {
        self.current = current;
        self.render();
    }
    
    /// Increment progress
    pub fn increment(&mut self) {
        self.current += 1;
        self.render();
    }
    
    /// Render progress bar
    fn render(&self) {
        if self.total == 0 {
            return;
        }
        
        let progress = self.current as f64 / self.total as f64;
        let filled = (progress * self.width as f64) as usize;
        let empty = self.width - filled;
        
        let bar = "█".repeat(filled) + &"░".repeat(empty);
        let pct = (progress * 100.0) as u32;
        
        print!("\r[{}] {}/{} ({}%)", bar, self.current, self.total, pct);
        use std::io::Write;
        let _ = std::io::stdout().flush();
        
        if self.current >= self.total {
            println!();
        }
    }
    
    /// Finish progress bar
    pub fn finish(&mut self) {
        self.current = self.total;
        self.render();
    }
}

/// Cache utility
pub struct SimpleCache<K, V> {
    cache: std::collections::HashMap<K, (V, std::time::Instant)>,
    ttl: std::time::Duration,
}

impl<K: std::hash::Hash + Eq, V> SimpleCache<K, V> {
    pub fn new(ttl: std::time::Duration) -> Self {
        Self {
            cache: std::collections::HashMap::new(),
            ttl,
        }
    }
    
    /// Get value from cache
    pub fn get(&self, key: &K) -> Option<&V> {
        if let Some((value, timestamp)) = self.cache.get(key) {
            if timestamp.elapsed() < self.ttl {
                return Some(value);
            }
        }
        None
    }
    
    /// Set value in cache
    pub fn set(&mut self, key: K, value: V) {
        self.cache.insert(key, (value, std::time::Instant::now()));
    }
    
    /// Remove expired entries
    pub fn cleanup(&mut self) {
        self.cache.retain(|_, (_, timestamp)| {
            timestamp.elapsed() < self.ttl
        });
    }
    
    /// Clear cache
    pub fn clear(&mut self) {
        self.cache.clear();
    }
    
    /// Get cache size
    pub fn len(&self) -> usize {
        self.cache.len()
    }
}

/// Chunk iterator
pub fn chunks<T>(data: &[T], chunk_size: usize) -> impl Iterator<Item = &[T]> {
    data.chunks(chunk_size)
}

/// Split vector into chunks
pub fn split_vec<T: Clone>(data: &[T], chunk_size: usize) -> Vec<Vec<T>> {
    data.chunks(chunk_size).map(|chunk| chunk.to_vec()).collect()
}
