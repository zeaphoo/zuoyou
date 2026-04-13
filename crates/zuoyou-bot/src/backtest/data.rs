/// Backtest data provider
/// 
/// Manages historical data for backtesting

use crate::errors::Result;
use crate::exchange::OHLCV;
use chrono::{DateTime, Utc, TimeZone};
use std::collections::HashMap;
use tracing::debug;

/// Backtest data provider
pub struct BacktestDataProvider {
    data: HashMap<String, HashMap<String, Vec<OHLCV>>>, // pair -> timeframe -> candles
    timestamps: HashMap<String, Vec<DateTime<Utc>>>, // timeframe -> sorted timestamps
}

impl BacktestDataProvider {
    /// Create new backtest data provider
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
            timestamps: HashMap::new(),
        }
    }
    
    /// Load data for a pair and timeframe
    pub async fn load_data(
        &mut self,
        pair: &str,
        timeframe: &str,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> Result<()> {
        debug!("Loading data for {} {} from {} to {}", pair, timeframe, start_date, end_date);
        
        // In a real implementation, this would load from database
        // For now, placeholder
        let candles = Vec::new();
        
        self.data
            .entry(pair.to_string())
            .or_insert_with(HashMap::new)
            .insert(timeframe.to_string(), candles);
        
        Ok(())
    }
    
    /// Get candle for a pair at specific timestamp
    pub async fn get_candle(
        &self,
        _pair: &str,
        _timestamp: &DateTime<Utc>,
    ) -> Result<Option<OHLCV>> {
        // In a real implementation, this would lookup the candle
        // For now, placeholder
        Ok(None)
    }
    
    /// Get last candle for a pair
    pub async fn get_last_candle(&self, _pair: &str) -> Result<Option<OHLCV>> {
        // In a real implementation, this would return the last candle
        // For now, placeholder
        Ok(None)
    }
    
    /// Get all timestamps for a timeframe
    pub async fn get_all_timestamps(&self, timeframe: &str) -> Result<Vec<DateTime<Utc>>> {
        Ok(self.timestamps
            .get(timeframe)
            .cloned()
            .unwrap_or_default())
    }
    
    /// Add candle data
    pub fn add_candles(&mut self, pair: &str, timeframe: &str, candles: Vec<OHLCV>) {
        // Extract and sort timestamps (convert from i64 milliseconds to DateTime)
        let mut timestamps: Vec<DateTime<Utc>> = candles.iter()
            .map(|c| Utc.timestamp_millis_opt(c.timestamp).unwrap())
            .collect();
        timestamps.sort();
        timestamps.dedup();
        
        // Store candles
        self.data
            .entry(pair.to_string())
            .or_insert_with(HashMap::new)
            .insert(timeframe.to_string(), candles);
        
        // Update timestamps
        self.timestamps
            .entry(timeframe.to_string())
            .or_insert_with(Vec::new)
            .extend(timestamps);
        
        // Re-sort and dedup
        if let Some(ts) = self.timestamps.get_mut(timeframe) {
            ts.sort();
            ts.dedup();
        }
    }
    
    /// Check if data exists for pair and timeframe
    pub fn has_data(&self, pair: &str, timeframe: &str) -> bool {
        self.data
            .get(pair)
            .and_then(|tf| tf.get(timeframe))
            .map(|candles| !candles.is_empty())
            .unwrap_or(false)
    }
    
    /// Get data range
    pub fn get_data_range(&self, pair: &str, timeframe: &str) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
        self.data
            .get(pair)
            .and_then(|tf| tf.get(timeframe))
            .and_then(|candles| {
                if candles.is_empty() {
                    None
                } else {
                    let first = Utc.timestamp_millis_opt(candles.first().unwrap().timestamp).unwrap();
                    let last = Utc.timestamp_millis_opt(candles.last().unwrap().timestamp).unwrap();
                    Some((first, last))
                }
            })
    }
}

impl Default for BacktestDataProvider {
    fn default() -> Self {
        Self::new()
    }
}

/// Backtest data cache
pub struct BacktestDataCache {
    cache: HashMap<String, Vec<OHLCV>>,
    max_size: usize,
}

impl BacktestDataCache {
    /// Create new cache with max size
    pub fn new(max_size: usize) -> Self {
        Self {
            cache: HashMap::new(),
            max_size,
        }
    }
    
    /// Get data from cache
    pub fn get(&self, key: &str) -> Option<&Vec<OHLCV>> {
        self.cache.get(key)
    }
    
    /// Put data in cache
    pub fn put(&mut self, key: String, data: Vec<OHLCV>) {
        if self.cache.len() >= self.max_size {
            // Simple eviction: remove first entry
            if let Some(first_key) = self.cache.keys().next().cloned() {
                self.cache.remove(&first_key);
            }
        }
        self.cache.insert(key, data);
    }
    
    /// Clear cache
    pub fn clear(&mut self) {
        self.cache.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backtest_data_provider() {
        let provider = BacktestDataProvider::new();
        assert!(!provider.has_data("BTC/USDT", "5m"));
    }

    #[test]
    fn test_backtest_data_cache() {
        let mut cache = BacktestDataCache::new(10);
        assert!(cache.get("test").is_none());
        
        cache.put("test".to_string(), vec![]);
        assert!(cache.get("test").is_some());
    }
}
