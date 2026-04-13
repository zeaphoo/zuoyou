/// Informative Pairs Manager - manages and caches data for additional pairs/timeframes
/// Mirrors freqtrade's informative pairs system for strategy use
use crate::config::Config;
use crate::errors::Result;
use crate::exchange::{Exchange, OHLCV};
use crate::data::loader::DataLoader;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, error, debug};

/// Key for the informative pairs cache
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct InformativeKey {
    pub pair: String,
    pub timeframe: String,
}

impl InformativeKey {
    pub fn new(pair: &str, timeframe: &str) -> Self {
        Self {
            pair: pair.to_string(),
            timeframe: timeframe.to_string(),
        }
    }
    
    pub fn to_string(&self) -> String {
        format!("{}:{}", self.pair, self.timeframe)
    }
}

/// Cached informative data with metadata
#[derive(Debug, Clone)]
pub struct InformativeData {
    pub key: InformativeKey,
    pub data: Vec<OHLCV>,
    pub last_updated: DateTime<Utc>,
    pub next_update: DateTime<Utc>,
}

impl InformativeData {
    /// Get the latest candle
    pub fn latest(&self) -> Option<&OHLCV> {
        self.data.last()
    }
    
    /// Get the latest close price
    pub fn latest_close(&self) -> Option<Decimal> {
        self.data.last().map(|c| c.close)
    }
    
    /// Get current price (latest close or bid)
    pub fn current_price(&self) -> Option<Decimal> {
        self.latest_close()
    }
    
    /// Check if data needs refresh
    pub fn needs_update(&self, current_time: DateTime<Utc>) -> bool {
        current_time >= self.next_update
    }
    
    /// Get data length
    pub fn len(&self) -> usize {
        self.data.len()
    }
    
    /// Check if data is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// Informative pairs manager
#[derive(Clone)]
#[allow(dead_code)]
pub struct InformativeManager {
    config: Config,
    exchange: Arc<dyn Exchange>,
    cache: Arc<RwLock<HashMap<InformativeKey, InformativeData>>>,
    update_interval_secs: u64,
    data_loader: DataLoader,
}

impl InformativeManager {
    /// Create a new informative pairs manager
    pub fn new(
        config: Config,
        exchange: Arc<dyn Exchange>,
        update_interval_secs: u64,
    ) -> Self {
        let datadir = config.datadir.clone().unwrap_or_else(|| "user_data/data".to_string());
        let data_loader = DataLoader::new(std::path::PathBuf::from(datadir));
        
        Self {
            config,
            exchange,
            cache: Arc::new(RwLock::new(HashMap::new())),
            update_interval_secs,
            data_loader,
        }
    }

    /// Register informative pairs from strategy
    /// Called during bot initialization
    pub async fn register_pairs(&self, pairs: &[(String, String)]) -> Result<()> {
        info!("Registering {} informative pairs", pairs.len());
        
        for (pair, timeframe) in pairs {
            let key = InformativeKey::new(pair, timeframe);
            info!("Registering informative pair: {}", key.to_string());
            
            // Load or fetch initial data
            self.refresh_pair(&key).await?;
        }
        
        info!("All informative pairs registered");
        Ok(())
    }

    /// Refresh data for a single pair
    async fn refresh_pair(&self, key: &InformativeKey) -> Result<()> {
        debug!("Refreshing data for {} {}", key.pair, key.timeframe);
        
        // Try to load from disk first
        let mut data = self.data_loader.load_pair_data(
            &key.pair,
            &key.timeframe,
            None,
        ).unwrap_or_else(|e| {
            debug!("Could not load from disk: {}", e);
            Vec::new()
        });

        // Fetch latest from exchange if needed
        if data.is_empty() || data.len() < 100 {
            match self.exchange.fetch_ohlcv(
                &key.pair,
                &key.timeframe,
                None,
                Some(500),
            ).await {
                Ok(fetched) => {
                    debug!("Fetched {} candles from exchange", fetched.len());
                    // Merge with existing data
                    if !data.is_empty() {
                        let last_ts = data.last().map(|c| c.timestamp).unwrap_or(0);
                        let new_candles: Vec<OHLCV> = fetched
                            .into_iter()
                            .filter(|c| c.timestamp > last_ts)
                            .collect();
                        data.extend(new_candles);
                    } else {
                        data = fetched;
                    }
                }
                Err(e) => {
                    warn!("Failed to fetch from exchange: {}", e);
                    if data.is_empty() {
                        return Err(e);
                    }
                }
            }
        }

        let now = Utc::now();
        let next_update = now + chrono::Duration::seconds(self.update_interval_secs as i64);

        let informative_data = InformativeData {
            key: key.clone(),
            data,
            last_updated: now,
            next_update,
        };

        let mut cache = self.cache.write().await;
        cache.insert(key.clone(), informative_data);

        debug!("Refreshed {} candles for {}", cache[key].len(), key.to_string());
        Ok(())
    }

    /// Get data for a specific pair/timeframe
    pub async fn get_data(&self, pair: &str, timeframe: &str) -> Option<InformativeData> {
        let key = InformativeKey::new(pair, timeframe);
        let cache = self.cache.read().await;
        cache.get(&key).cloned()
    }

    /// Get latest close price for a pair/timeframe
    pub async fn get_close_price(&self, pair: &str, timeframe: &str) -> Option<Decimal> {
        let key = InformativeKey::new(pair, timeframe);
        let cache = self.cache.read().await;
        cache.get(&key).and_then(|data| data.latest_close())
    }

    /// Get latest OHLCV candle for a pair/timeframe
    pub async fn get_latest_candle(&self, pair: &str, timeframe: &str) -> Option<OHLCV> {
        let key = InformativeKey::new(pair, timeframe);
        let cache = self.cache.read().await;
        cache.get(&key).and_then(|data| data.latest().cloned())
    }

    /// Refresh all informative pairs that need updating
    pub async fn refresh_all_needed(&self) -> Result<()> {
        let now = Utc::now();
        
        // Find keys that need update
        let keys_to_update = {
            let cache = self.cache.read().await;
            cache
                .iter()
                .filter(|(_, data)| data.needs_update(now))
                .map(|(key, _)| key.clone())
                .collect::<Vec<_>>()
        };

        if keys_to_update.is_empty() {
            return Ok(());
        }

        debug!("Refreshing {} informative pairs", keys_to_update.len());

        // Update in parallel
        let futures: Vec<_> = keys_to_update
            .iter()
            .map(|key| self.refresh_pair(key))
            .collect();

        let results = futures::future::join_all(futures).await;

        // Check for errors
        for (i, result) in results.iter().enumerate() {
            if let Err(e) = result {
                error!(
                    "Failed to refresh informative pair {}: {}",
                    keys_to_update[i].to_string(),
                    e
                );
            }
        }

        Ok(())
    }

    /// Get all registered pairs
    pub async fn get_registered_pairs(&self) -> Vec<InformativeKey> {
        let cache = self.cache.read().await;
        cache.keys().cloned().collect()
    }

    /// Get cache statistics
    pub async fn get_stats(&self) -> InformativeStats {
        let cache = self.cache.read().await;
        let total_pairs = cache.len();
        let total_candles: usize = cache.values().map(|d| d.len()).sum();
        let needs_update = cache.values().filter(|d| d.needs_update(Utc::now())).count();

        InformativeStats {
            total_pairs,
            total_candles,
            needs_update,
        }
    }

    /// Clear all cached data
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
        info!("Informative pairs cache cleared");
    }
}

/// Statistics for informative pairs
#[derive(Debug, Serialize)]
pub struct InformativeStats {
    pub total_pairs: usize,
    pub total_candles: usize,
    pub needs_update: usize,
}

/// Helper for strategies to access informative data
/// This is what gets passed to strategy callbacks
pub struct InformativePairs<'a> {
    manager: &'a InformativeManager,
}

impl<'a> InformativePairs<'a> {
    pub fn new(manager: &'a InformativeManager) -> Self {
        Self { manager }
    }

    /// Get dataframe length for a pair/timeframe
    pub async fn dataframe_len(&self, pair: &str, timeframe: &str) -> usize {
        if let Some(data) = self.manager.get_data(pair, timeframe).await {
            data.len()
        } else {
            0
        }
    }

    /// Get close prices series for a pair/timeframe
    pub async fn get_close_prices(&self, pair: &str, timeframe: &str) -> Vec<Decimal> {
        if let Some(data) = self.manager.get_data(pair, timeframe).await {
            data.data.iter().map(|c| c.close).collect()
        } else {
            Vec::new()
        }
    }

    /// Get full OHLCV data for a pair/timeframe
    pub async fn get_ohlcv(&self, pair: &str, timeframe: &str) -> Vec<OHLCV> {
        if let Some(data) = self.manager.get_data(pair, timeframe).await {
            data.data.clone()
        } else {
            Vec::new()
        }
    }

    /// Get latest candle (most common use case)
    pub async fn get_latest(&self, pair: &str, timeframe: &str) -> Option<OHLCV> {
        self.manager.get_latest_candle(pair, timeframe).await
    }
}

/// Informative pairs merger - merge data from multiple pairs/timeframes
pub struct InformativePairsMerger;

impl InformativePairsMerger {
    /// Merge informative pairs data into main dataframe
    /// 
    /// This allows strategies to use data from multiple pairs or timeframes
    /// Similar to freqtrade's merge_informative_pair()
    /// 
    /// # Arguments
    /// * `main_data` - Main pair OHLCV data
    /// * `informative_data` - Informative pair OHLCV data
    /// * `informative_pair` - Informative pair symbol
    /// * `informative_timeframe` - Informative timeframe
    /// * `merge_prefix` - Prefix for merged columns (e.g., "BTC_1h")
    /// 
    /// # Returns
    /// Merged OHLCV data with informative columns
    pub fn merge_informative_pair(
        main_data: &[OHLCV],
        informative_data: &[OHLCV],
        informative_pair: &str,
        informative_timeframe: &str,
        _merge_prefix: &str,
    ) -> Vec<MergedOHLCV> {
        if main_data.is_empty() {
            return Vec::new();
        }
        
        let mut merged = Vec::new();
        let prefix = format!("{}_{}", informative_pair.replace('/', "_"), informative_timeframe);
        
        for main_candle in main_data {
            // Find matching informative candle (same timestamp or closest before)
            let info_candle = Self::find_matching_candle(
                informative_data,
                main_candle.timestamp,
                informative_timeframe,
            );
            
            let merged_candle = MergedOHLCV {
                timestamp: main_candle.timestamp,
                datetime: main_candle.datetime.clone(),
                open: main_candle.open,
                high: main_candle.high,
                low: main_candle.low,
                close: main_candle.close,
                volume: main_candle.volume,
                enter_signal: main_candle.enter_signal,
                exit_signal: main_candle.exit_signal,
                enter_tag: main_candle.enter_tag.clone(),
                exit_tag: main_candle.exit_tag.clone(),
                // Merged informative data
                informative_open: info_candle.as_ref().map(|c| c.open),
                informative_high: info_candle.as_ref().map(|c| c.high),
                informative_low: info_candle.as_ref().map(|c| c.low),
                informative_close: info_candle.as_ref().map(|c| c.close),
                informative_volume: info_candle.as_ref().map(|c| c.volume),
                informative_prefix: prefix.clone(),
            };
            
            merged.push(merged_candle);
        }
        
        debug!("Merged {} candles with informative data from {}:{}", 
               merged.len(), informative_pair, informative_timeframe);
        
        merged
    }
    
    /// Merge multiple informative pairs
    pub fn merge_multiple_informative(
        main_data: &[OHLCV],
        informative_pairs: &[(&str, &str, &[OHLCV], &str)],
    ) -> Vec<MultiMergedOHLCV> {
        if main_data.is_empty() {
            return Vec::new();
        }
        
        let mut merged = Vec::new();
        
        for main_candle in main_data {
            let mut info_data_map = HashMap::new();
            
            for (_pair, timeframe, data, prefix) in informative_pairs {
                let info_candle = Self::find_matching_candle(
                    data,
                    main_candle.timestamp,
                    timeframe,
                );
                
                info_data_map.insert(
                    prefix.to_string(),
                    info_candle,
                );
            }
            
            let merged_candle = MultiMergedOHLCV {
                timestamp: main_candle.timestamp,
                datetime: main_candle.datetime.clone(),
                open: main_candle.open,
                high: main_candle.high,
                low: main_candle.low,
                close: main_candle.close,
                volume: main_candle.volume,
                enter_signal: main_candle.enter_signal,
                exit_signal: main_candle.exit_signal,
                enter_tag: main_candle.enter_tag.clone(),
                exit_tag: main_candle.exit_tag.clone(),
                informative_data: info_data_map,
            };
            
            merged.push(merged_candle);
        }
        
        debug!("Merged {} candles with {} informative pairs", 
               merged.len(), informative_pairs.len());
        
        merged
    }
    
    /// Find matching informative candle for a given timestamp
    /// For higher timeframes, finds the candle that contains this timestamp
    fn find_matching_candle(
        data: &[OHLCV],
        timestamp: i64,
        _timeframe: &str,
    ) -> Option<OHLCV> {
        if data.is_empty() {
            return None;
        }
        
        // Binary search for the candle
        match data.binary_search_by(|candle| candle.timestamp.cmp(&timestamp)) {
            Ok(index) => Some(data[index].clone()),
            Err(index) => {
                if index == 0 {
                    None
                } else {
                    // Return the previous candle (closest before this timestamp)
                    Some(data[index - 1].clone())
                }
            }
        }
    }
}

/// Merged OHLCV data with single informative pair
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergedOHLCV {
    pub timestamp: i64,
    pub datetime: String,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub volume: Decimal,
    pub enter_signal: i32,
    pub exit_signal: i32,
    pub enter_tag: Option<String>,
    pub exit_tag: Option<String>,
    // Informative pair data
    pub informative_open: Option<Decimal>,
    pub informative_high: Option<Decimal>,
    pub informative_low: Option<Decimal>,
    pub informative_close: Option<Decimal>,
    pub informative_volume: Option<Decimal>,
    pub informative_prefix: String,
}

/// Multi-merged OHLCV data with multiple informative pairs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiMergedOHLCV {
    pub timestamp: i64,
    pub datetime: String,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub volume: Decimal,
    pub enter_signal: i32,
    pub exit_signal: i32,
    pub enter_tag: Option<String>,
    pub exit_tag: Option<String>,
    // Multiple informative pairs: prefix -> OHLCV
    pub informative_data: HashMap<String, Option<OHLCV>>,
}
