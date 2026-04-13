/// Backtest cache mechanism
/// Caches backtest results to avoid recomputing identical backtests
use crate::errors::{ZuoyouError, Result};
use crate::optimize::backtest::BacktestResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{info, debug, warn};

/// Cache entry metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    /// Cache key
    pub key: String,
    /// Creation timestamp
    pub created_at: u64,
    /// Last access timestamp
    pub last_accessed: u64,
    /// Access count
    pub access_count: u64,
    /// Cache file path
    pub file_path: String,
    /// Cache size in bytes
    pub size_bytes: u64,
}

impl CacheEntry {
    pub fn new(key: String, file_path: String, size_bytes: u64) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        Self {
            key,
            created_at: now,
            last_accessed: now,
            access_count: 1,
            file_path,
            size_bytes,
        }
    }

    pub fn touch(&mut self) {
        self.last_accessed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.access_count += 1;
    }
}

/// Backtest cache
pub struct BacktestCache {
    /// Cache directory
    cache_dir: PathBuf,
    /// Cache metadata
    entries: HashMap<String, CacheEntry>,
    /// Maximum cache size in bytes (0 = unlimited)
    max_size_bytes: u64,
    /// Maximum cache entries (0 = unlimited)
    max_entries: usize,
}

impl BacktestCache {
    /// Create new backtest cache
    pub fn new(cache_dir: &Path, max_size_bytes: u64, max_entries: usize) -> Result<Self> {
        // Create cache directory if it doesn't exist
        if !cache_dir.exists() {
            std::fs::create_dir_all(cache_dir)
                .map_err(|e| ZuoyouError::Configuration(format!("Failed to create cache dir: {}", e)))?;
        }

        // Load cache metadata
        let entries = Self::load_metadata(cache_dir)?;

        Ok(Self {
            cache_dir: cache_dir.to_path_buf(),
            entries,
            max_size_bytes,
            max_entries,
        })
    }

    /// Generate cache key from backtest parameters
    pub fn generate_key(
        strategy: &str,
        timeframe: &str,
        timerange: &str,
        pairs: &[String],
        config_hash: &str,
    ) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        strategy.hash(&mut hasher);
        timeframe.hash(&mut hasher);
        timerange.hash(&mut hasher);
        pairs.join(",").hash(&mut hasher);
        config_hash.hash(&mut hasher);
        
        format!("{:x}", hasher.finish())
    }

    /// Check if result is cached
    pub fn has(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Get cached result
    pub fn get(&mut self, key: &str) -> Result<Option<BacktestResult>> {
        if let Some(entry) = self.entries.get_mut(key) {
            let file_path = PathBuf::from(&entry.file_path);
            
            if !file_path.exists() {
                warn!("Cache file missing for key: {}", key);
                self.entries.remove(key);
                return Ok(None);
            }

            // Load result from file
            let content = std::fs::read_to_string(&file_path)
                .map_err(|e| ZuoyouError::Configuration(format!("Failed to read cache: {}", e)))?;
            
            let result: BacktestResult = serde_json::from_str(&content)
                .map_err(|e| ZuoyouError::Configuration(format!("Failed to parse cache: {}", e)))?;

            // Update metadata
            entry.touch();
            self.save_metadata()?;

            debug!("Cache hit for key: {}", key);
            Ok(Some(result))
        } else {
            debug!("Cache miss for key: {}", key);
            Ok(None)
        }
    }

    /// Cache a result
    pub fn put(&mut self, key: &str, result: &BacktestResult) -> Result<()> {
        // Check cache limits
        self.evict_if_needed()?;

        // Serialize result
        let content = serde_json::to_string_pretty(result)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to serialize result: {}", e)))?;

        // Generate file path
        let file_name = format!("{}.json", key);
        let file_path = self.cache_dir.join(&file_name);

        // Write to file
        std::fs::write(&file_path, &content)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to write cache: {}", e)))?;

        let size_bytes = content.len() as u64;

        // Update metadata
        let entry = CacheEntry::new(
            key.to_string(),
            file_path.to_string_lossy().to_string(),
            size_bytes,
        );
        self.entries.insert(key.to_string(), entry);
        self.save_metadata()?;

        info!("Cached backtest result for key: {} ({} bytes)", key, size_bytes);
        Ok(())
    }

    /// Remove a cached result
    pub fn remove(&mut self, key: &str) -> Result<()> {
        if let Some(entry) = self.entries.remove(key) {
            let file_path = PathBuf::from(&entry.file_path);
            if file_path.exists() {
                std::fs::remove_file(&file_path)
                    .map_err(|e| ZuoyouError::Configuration(format!("Failed to remove cache: {}", e)))?;
            }
            self.save_metadata()?;
            debug!("Removed cache entry: {}", key);
        }
        Ok(())
    }

    /// Clear all cache
    pub fn clear(&mut self) -> Result<()> {
        // Remove all cache files
        for entry in self.entries.values() {
            let file_path = PathBuf::from(&entry.file_path);
            if file_path.exists() {
                std::fs::remove_file(&file_path).ok();
            }
        }

        self.entries.clear();
        self.save_metadata()?;
        info!("Cleared all backtest cache");
        Ok(())
    }

    /// Get cache stats
    pub fn stats(&self) -> CacheStats {
        let total_entries = self.entries.len();
        let total_size: u64 = self.entries.values().map(|e| e.size_bytes).sum();
        let oldest = self.entries.values()
            .map(|e| e.created_at)
            .min()
            .unwrap_or(0);
        let newest = self.entries.values()
            .map(|e| e.created_at)
            .max()
            .unwrap_or(0);

        CacheStats {
            total_entries,
            total_size_bytes: total_size,
            max_size_bytes: self.max_size_bytes,
            max_entries: self.max_entries,
            oldest_entry: oldest,
            newest_entry: newest,
        }
    }

    /// Evict entries if needed
    fn evict_if_needed(&mut self) -> Result<()> {
        // Evict by entry count
        if self.max_entries > 0 && self.entries.len() >= self.max_entries {
            self.evict_oldest()?;
        }

        // Evict by size
        if self.max_size_bytes > 0 {
            let total_size: u64 = self.entries.values().map(|e| e.size_bytes).sum();
            if total_size >= self.max_size_bytes {
                self.evict_oldest()?;
            }
        }

        Ok(())
    }

    /// Evict oldest entry
    fn evict_oldest(&mut self) -> Result<()> {
        if let Some((key, _)) = self.entries.iter()
            .min_by_key(|(_, e)| e.created_at)
            .map(|(k, e)| (k.clone(), e.clone()))
        {
            debug!("Evicting oldest cache entry: {}", key);
            self.remove(&key)?;
        }
        Ok(())
    }

    /// Save metadata to disk
    fn save_metadata(&self) -> Result<()> {
        let metadata_path = self.cache_dir.join("cache_metadata.json");
        let content = serde_json::to_string_pretty(&self.entries)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to serialize metadata: {}", e)))?;
        
        std::fs::write(&metadata_path, content)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to write metadata: {}", e)))?;
        
        Ok(())
    }

    /// Load metadata from disk
    fn load_metadata(cache_dir: &Path) -> Result<HashMap<String, CacheEntry>> {
        let metadata_path = cache_dir.join("cache_metadata.json");
        
        if !metadata_path.exists() {
            return Ok(HashMap::new());
        }

        let content = std::fs::read_to_string(&metadata_path)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to read metadata: {}", e)))?;
        
        let entries: HashMap<String, CacheEntry> = serde_json::from_str(&content)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to parse metadata: {}", e)))?;

        Ok(entries)
    }

    /// Clean expired entries (optional TTL)
    pub fn clean_expired(&mut self, max_age_seconds: u64) -> Result<usize> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let expired_keys: Vec<String> = self.entries.iter()
            .filter(|(_, e)| (now - e.created_at) > max_age_seconds)
            .map(|(k, _)| k.clone())
            .collect();

        let count = expired_keys.len();
        for key in expired_keys {
            self.remove(&key)?;
        }

        if count > 0 {
            info!("Cleaned {} expired cache entries", count);
        }

        Ok(count)
    }

    /// List all cached keys
    pub fn list_keys(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    /// Get cache entry details
    pub fn get_entry(&self, key: &str) -> Option<&CacheEntry> {
        self.entries.get(key)
    }
}

/// Cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub total_entries: usize,
    pub total_size_bytes: u64,
    pub max_size_bytes: u64,
    pub max_entries: usize,
    pub oldest_entry: u64,
    pub newest_entry: u64,
}

impl CacheStats {
    /// Format size in human-readable format
    pub fn format_size(&self) -> String {
        if self.total_size_bytes < 1024 {
            format!("{} B", self.total_size_bytes)
        } else if self.total_size_bytes < 1024 * 1024 {
            format!("{:.2} KB", self.total_size_bytes as f64 / 1024.0)
        } else if self.total_size_bytes < 1024 * 1024 * 1024 {
            format!("{:.2} MB", self.total_size_bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.2} GB", self.total_size_bytes as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }
}
