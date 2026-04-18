/// PairlistManager - manages the pairlist handler chain
/// Mirrors freqtrade's PairListManager exactly
use super::interface::{IPairList, Tickers};
use crate::errors::Result;
use crate::exchange::interface::Exchange;
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{debug, info, warn};

/// Pairlist caching configuration
struct PairlistCache {
    /// Cache TTL in seconds
    ttl: chrono::Duration,
    /// Cached pairlist
    cached: Option<(Vec<String>, DateTime<Utc>)>,
}

impl PairlistCache {
    fn new(ttl_seconds: u64) -> Self {
        Self {
            ttl: Duration::seconds(ttl_seconds as i64),
            cached: None,
        }
    }
    
    fn get(&self) -> Option<Vec<String>> {
        if let Some((pairlist, timestamp)) = &self.cached {
            if Utc::now() - *timestamp < self.ttl {
                return Some(pairlist.clone());
            }
        }
        None
    }
    
    fn set(&mut self, pairlist: Vec<String>) {
        self.cached = Some((pairlist, Utc::now()));
    }
    
    fn clear(&mut self) {
        self.cached = None;
    }
}

/// Performance statistics for pairlist
#[derive(Debug, Clone, Default)]
pub struct PairlistStats {
    /// Total number of refreshes
    pub total_refreshes: u64,
    /// Total pairs filtered out
    pub total_filtered_out: u64,
    /// Average pairs per refresh
    pub avg_pairs: f64,
    /// Last refresh duration in milliseconds
    pub last_refresh_ms: Option<u128>,
    /// Pairs removed by blacklist
    pub blacklisted_pairs: u64,
    /// Filter performance by name
    pub filter_performance: HashMap<String, FilterStats>,
}

#[derive(Debug, Clone)]
pub struct FilterStats {
    /// Times this filter was applied
    pub applications: u64,
    /// Total pairs removed by this filter
    pub pairs_removed: u64,
    /// Average removal rate
    pub avg_removal_rate: f64,
}

pub struct PairlistManager {
    handlers: Vec<Box<dyn IPairList>>,
    blacklist: Vec<String>,
    whitelist: Vec<String>,
    exchange: Arc<dyn Exchange>,
    last_refresh: Option<DateTime<Utc>>,
    cached_pairlist: Vec<String>,
    /// Cache for pairlist
    cache: Option<PairlistCache>,
    /// Performance statistics
    stats: PairlistStats,
}

impl PairlistManager {
    pub fn new(
        handlers: Vec<Box<dyn IPairList>>,
        whitelist: Vec<String>,
        blacklist: Vec<String>,
        exchange: Arc<dyn Exchange>,
    ) -> Self {
        Self {
            handlers,
            blacklist,
            whitelist,
            exchange,
            last_refresh: None,
            cached_pairlist: Vec::new(),
            cache: None,
            stats: PairlistStats::default(),
        }
    }
    
    /// Create with cache enabled
    pub fn with_cache(
        handlers: Vec<Box<dyn IPairList>>,
        whitelist: Vec<String>,
        blacklist: Vec<String>,
        exchange: Arc<dyn Exchange>,
        cache_ttl_seconds: u64,
    ) -> Self {
        Self {
            handlers,
            blacklist,
            whitelist,
            exchange,
            last_refresh: None,
            cached_pairlist: Vec::new(),
            cache: Some(PairlistCache::new(cache_ttl_seconds)),
            stats: PairlistStats::default(),
        }
    }

    /// Refresh the pairlist by running the full handler chain
    /// Mirrors freqtrade's PairListManager.refresh_pairlist()
    pub async fn refresh_pairlist(&mut self) -> Result<Vec<String>> {
        // Check cache first
        if let Some(ref mut cache) = self.cache {
            if let Some(cached_pairlist) = cache.get() {
                debug!("Using cached pairlist ({} pairs)", cached_pairlist.len());
                return Ok(cached_pairlist);
            }
        }
        
        info!("Refreshing pairlist...");
        let start_time = std::time::Instant::now();
        let initial_pairlist_count = self.whitelist.len();

        // Fetch tickers if any handler needs them
        let needs_tickers = self.handlers.iter().any(|h| h.needs_tickers());
        let tickers: Tickers = if needs_tickers {
            match self.exchange.fetch_tickers(None).await {
                Ok(t) => t.into_iter().map(|(k, v)| (k, v.into())).collect(),
                Err(e) => {
                    warn!("Failed to fetch tickers: {}", e);
                    std::collections::HashMap::new()
                }
            }
        } else {
            std::collections::HashMap::new()
        };
        
        // First handler must be a generator
        let first = match self.handlers.first() {
            Some(h) => h,
            None => {
                warn!("No pairlist handlers configured, using whitelist");
                self.cached_pairlist = self.whitelist.clone();
                return Ok(self.cached_pairlist.clone());
            }
        };

        if !first.is_pairlist_generator() {
            return Err(crate::errors::ZuoyouError::Config(
                "First pairlist handler must be a generator".to_string()
            ));
        }

        // Generate initial list
        let mut pairlist = first.gen_pairlist(&tickers).await?;
        debug!("Generator {} produced {} pairs", first.name(), pairlist.len());

        // Apply remaining handlers as filters
        let mut filter_stats: Vec<(String, usize, usize)> = Vec::new();
        for handler in self.handlers.iter().skip(1) {
            let before_count = pairlist.len();
            pairlist = handler.filter_pairlist(pairlist, &tickers).await?;
            let removed = before_count.saturating_sub(pairlist.len());
            debug!("After {}: {} pairs (removed {})", handler.name(), pairlist.len(), removed);
            filter_stats.push((handler.name().to_string(), before_count, removed));
        }
        for (name, before_count, removed) in filter_stats {
            self.update_filter_stats(&name, before_count, removed);
        }

        // Apply blacklist
        let before_blacklist = pairlist.len();
        pairlist = self.verify_blacklist(pairlist);
        let blacklisted = before_blacklist.saturating_sub(pairlist.len());
        self.stats.blacklisted_pairs += blacklisted as u64;

        // Validate pairs against exchange markets
        pairlist = self.verify_whitelist(pairlist);

        let elapsed = start_time.elapsed();
        
        // Update statistics
        self.stats.total_refreshes += 1;
        self.stats.last_refresh_ms = Some(elapsed.as_millis());
        
        let filtered_out = initial_pairlist_count.saturating_sub(pairlist.len());
        self.stats.total_filtered_out += filtered_out as u64;
        
        // Update average
        let total = self.stats.avg_pairs * (self.stats.total_refreshes - 1) as f64 + pairlist.len() as f64;
        self.stats.avg_pairs = total / self.stats.total_refreshes as f64;

        info!("Pairlist refreshed: {} pairs (took {:.2}ms)", pairlist.len(), elapsed.as_secs_f64() * 1000.0);
        self.cached_pairlist = pairlist.clone();
        self.last_refresh = Some(Utc::now());
        
        // Update cache
        if let Some(ref mut cache) = self.cache {
            cache.set(pairlist.clone());
        }

        Ok(pairlist)
    }
    
    /// Update filter performance statistics
    fn update_filter_stats(&mut self, filter_name: &str, before_count: usize, removed: usize) {
        let entry = self.stats.filter_performance
            .entry(filter_name.to_string())
            .or_insert(FilterStats {
                applications: 0,
                pairs_removed: 0,
                avg_removal_rate: 0.0,
            });
        
        entry.applications += 1;
        entry.pairs_removed += removed as u64;
        
        // Update average removal rate
        let total_removal = entry.avg_removal_rate * (entry.applications - 1) as f64 
            + (removed as f64 / before_count.max(1) as f64);
        entry.avg_removal_rate = total_removal / entry.applications as f64;
    }

    /// Remove blacklisted pairs
    /// Mirrors freqtrade's PairListManager.verify_blacklist()
    pub fn verify_blacklist(&self, pairlist: Vec<String>) -> Vec<String> {
        pairlist.into_iter()
            .filter(|pair| {
                let blocked = self.blacklist.iter().any(|b| {
                    // Support wildcard: "BNB/*" blocks all BNB pairs
                    if b.ends_with("/*") {
                        let prefix = b.trim_end_matches("/*");
                        pair.starts_with(prefix)
                    } else {
                        pair == b
                    }
                });
                if blocked {
                    debug!("Pair {} is blacklisted", pair);
                }
                !blocked
            })
            .collect()
    }

    /// Validate pairs are tradable on the exchange
    /// Mirrors freqtrade's PairListManager.verify_whitelist()
    pub fn verify_whitelist(&self, pairlist: Vec<String>) -> Vec<String> {
        // NOTE: Full validation requires exchange.markets lookup.
        // Simplified: pass all through. Real validation done in exchange layer.
        pairlist
    }

    /// Add a pair to the blacklist
    pub fn add_to_blacklist(&mut self, pair: String) {
        if !self.blacklist.contains(&pair) {
            info!("Adding {} to blacklist", pair);
            self.blacklist.push(pair);
        }
    }

    /// Remove a pair from the blacklist
    pub fn remove_from_blacklist(&mut self, pair: &str) {
        self.blacklist.retain(|p| p != pair);
    }

    /// Get current whitelist (cached)
    pub fn whitelist(&self) -> &[String] {
        &self.cached_pairlist
    }

    /// Get blacklist
    pub fn blacklist(&self) -> &[String] {
        &self.blacklist
    }

    /// Create pair list including open trade pairs
    /// Mirrors freqtrade's create_pair_list()
    pub fn create_pair_list(&self, active_pairs: &[String]) -> Vec<String> {
        let mut result = self.cached_pairlist.clone();
        for pair in active_pairs {
            if !result.contains(pair) {
                result.push(pair.clone());
            }
        }
        result
    }
    
    // ==================== Cache Management ====================
    
    /// Clear the pairlist cache
    pub fn clear_cache(&mut self) {
        if let Some(ref mut cache) = self.cache {
            cache.clear();
            debug!("Pairlist cache cleared");
        }
    }
    
    /// Check if cache is active
    pub fn is_cache_enabled(&self) -> bool {
        self.cache.is_some()
    }
    
    /// Get cache hit (if available)
    pub fn get_cached_pairlist(&self) -> Option<Vec<String>> {
        if let Some(ref cache) = self.cache {
            cache.get()
        } else {
            None
        }
    }
    
    // ==================== Statistics ====================
    
    /// Get pairlist statistics
    pub fn get_stats(&self) -> &PairlistStats {
        &self.stats
    }
    
    /// Get pairlist performance report
    pub fn get_performance_report(&self) -> PairlistPerformanceReport {
        PairlistPerformanceReport {
            total_refreshes: self.stats.total_refreshes,
            total_filtered_out: self.stats.total_filtered_out,
            avg_pairs: self.stats.avg_pairs,
            last_refresh_ms: self.stats.last_refresh_ms,
            blacklisted_pairs: self.stats.blacklisted_pairs,
            cache_enabled: self.is_cache_enabled(),
            filter_count: self.handlers.len(),
            current_pairlist_size: self.cached_pairlist.len(),
            last_refresh: self.last_refresh,
        }
    }
    
    /// Get filter-specific statistics
    pub fn get_filter_stats(&self, filter_name: &str) -> Option<&FilterStats> {
        self.stats.filter_performance.get(filter_name)
    }
    
    /// Reset statistics
    pub fn reset_stats(&mut self) {
        self.stats = PairlistStats::default();
        debug!("Pairlist statistics reset");
    }
}

/// Pairlist performance report
#[derive(Debug, Clone)]
pub struct PairlistPerformanceReport {
    pub total_refreshes: u64,
    pub total_filtered_out: u64,
    pub avg_pairs: f64,
    pub last_refresh_ms: Option<u128>,
    pub blacklisted_pairs: u64,
    pub cache_enabled: bool,
    pub filter_count: usize,
    pub current_pairlist_size: usize,
    pub last_refresh: Option<DateTime<Utc>>,
}
