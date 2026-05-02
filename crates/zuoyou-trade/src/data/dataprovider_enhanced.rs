/// Phase 10: DataProvider Enhancements
/// Enhanced DataProvider with analyzed dataframe caching, event emission,
/// pairlist integration, and backtest mode support

use crate::data::dataprovider::{DataProvider, DataProviderConfig, TradingPair, RunMode, Candle};
use crate::errors::{Result, ZuoyouError};
use crate::exchange::interface::Exchange;
use crate::exchange::types::OHLCV;
use crate::strategy::interface::IStrategy;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn};

/// DataFrame cache entry
#[derive(Debug, Clone)]
pub struct DataFrameCacheEntry {
    pub candles: Vec<Candle>,
    pub last_updated: DateTime<Utc>,
    pub timeframe: String,
    pub is_fresh: bool,
}

/// Analyzed dataframe - OHLCV data with indicators and signals
#[derive(Debug, Clone)]
pub struct AnalyzedDataFrame {
    pub pair: String,
    pub timeframe: String,
    pub candles: Vec<Candle>,
    pub enter_signals: Vec<i32>,
    pub exit_signals: Vec<i32>,
    pub enter_tags: Vec<Option<String>>,
    pub exit_tags: Vec<Option<String>>,
    pub last_analyzed: DateTime<Utc>,
}

impl AnalyzedDataFrame {
    pub fn latest_candle(&self) -> Option<&Candle> {
        self.candles.last()
    }

    pub fn has_latest_entry_signal(&self) -> bool {
        self.enter_signals.last().map(|&s| s > 0).unwrap_or(false)
    }

    pub fn has_latest_exit_signal(&self) -> bool {
        self.exit_signals.last().map(|&s| s > 0).unwrap_or(false)
    }

    pub fn len(&self) -> usize {
        self.candles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.candles.is_empty()
    }

    pub fn slice(&self, from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>>) -> Self {
        let mut indices = Vec::new();
        for (i, candle) in self.candles.iter().enumerate() {
            let in_range = match (from, to) {
                (Some(f), Some(t)) => candle.timestamp >= f && candle.timestamp <= t,
                (Some(f), None) => candle.timestamp >= f,
                (None, Some(t)) => candle.timestamp <= t,
                (None, None) => true,
            };
            if in_range {
                indices.push(i);
            }
        }

        Self {
            pair: self.pair.clone(),
            timeframe: self.timeframe.clone(),
            candles: indices.iter().map(|&i| self.candles[i].clone()).collect(),
            enter_signals: indices.iter().map(|&i| self.enter_signals[i]).collect(),
            exit_signals: indices.iter().map(|&i| self.exit_signals[i]).collect(),
            enter_tags: indices.iter().map(|&i| self.enter_tags[i].clone()).collect(),
            exit_tags: indices.iter().map(|&i| self.exit_tags[i].clone()).collect(),
            last_analyzed: self.last_analyzed,
        }
    }
}

/// DataFrame event
#[derive(Debug, Clone)]
pub struct DataFrameEvent {
    pub pair: String,
    pub timeframe: String,
    pub candle_count: usize,
    pub timestamp: DateTime<Utc>,
}

/// DataFrame event handler trait
pub trait DataFrameEventHandler: Send + Sync {
    fn on_dataframe_updated(&self, event: DataFrameEvent);
}

/// Enhanced DataProvider with caching and analysis capabilities
pub struct EnhancedDataProvider {
    base: DataProvider,
    analyzed_cache: RwLock<HashMap<(String, String), AnalyzedDataFrame>>,
    event_handlers: RwLock<Vec<Box<dyn DataFrameEventHandler>>>,
    cache_enabled: bool,
    cache_ttl_secs: u64,
}

impl EnhancedDataProvider {
    pub fn new(
        config: DataProviderConfig,
        exchange: Option<Arc<dyn Exchange>>,
        cache_enabled: bool,
        cache_ttl_secs: u64,
    ) -> Result<Self> {
        let base = if let Some(exchange) = exchange {
            DataProvider::new(config, Some(exchange))?
        } else {
            DataProvider::new(config, None)?
        };

        Ok(Self {
            base,
            analyzed_cache: RwLock::new(HashMap::new()),
            event_handlers: RwLock::new(Vec::new()),
            cache_enabled,
            cache_ttl_secs,
        })
    }

    /// Get analyzed dataframe for a pair/timeframe
    pub async fn get_analyzed_dataframe(
        &self,
        pair: &str,
        timeframe: &str,
        strategy: &dyn IStrategy,
    ) -> Result<AnalyzedDataFrame> {
        let cache_key = (pair.to_string(), timeframe.to_string());

        if self.cache_enabled {
            if let Some(analyzed) = self.analyzed_cache.read().await.get(&cache_key) {
                let age = (Utc::now() - analyzed.last_analyzed).num_seconds() as u64;
                if age < self.cache_ttl_secs {
                    return Ok(analyzed.clone());
                }
            }
        }

        // Get OHLCV data from base provider
        let trading_pair = TradingPair::from(pair);
        let df = match self.base.get_pair_dataframe(&trading_pair, Some(timeframe)).await {
            Ok(Some(df)) => df,
            _ => return Err(ZuoyouError::Data(format!(
                "No OHLCV data available for {} on {}", pair, timeframe
            ))),
        };

        // Convert to OHLCV vec for strategy processing
        let mut data: Vec<OHLCV> = df.candles.iter().map(|c| OHLCV {
            timestamp: c.timestamp.timestamp_millis(),
            datetime: c.timestamp.to_rfc3339(),
            open: Decimal::try_from(c.open).unwrap_or(Decimal::ZERO),
            high: Decimal::try_from(c.high).unwrap_or(Decimal::ZERO),
            low: Decimal::try_from(c.low).unwrap_or(Decimal::ZERO),
            close: Decimal::try_from(c.close).unwrap_or(Decimal::ZERO),
            volume: Decimal::try_from(c.volume).unwrap_or(Decimal::ZERO),
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        }).collect();

        if data.is_empty() {
            return Err(ZuoyouError::Data(format!(
                "No OHLCV data for {} on {}", pair, timeframe
            )));
        }

        // Run strategy analysis
        let mut data_clone = data.clone();
        strategy.populate_indicators(&mut data_clone)?;
        strategy.populate_entry_trend(&mut data_clone)?;
        strategy.populate_exit_trend(&mut data_clone)?;

        let analyzed = AnalyzedDataFrame {
            pair: pair.to_string(),
            timeframe: timeframe.to_string(),
            candles: df.candles.clone(),
            enter_signals: data_clone.iter().map(|d| d.enter_signal).collect(),
            exit_signals: data_clone.iter().map(|d| d.exit_signal).collect(),
            enter_tags: data_clone.iter().map(|d| d.enter_tag.clone()).collect(),
            exit_tags: data_clone.iter().map(|d| d.exit_tag.clone()).collect(),
            last_analyzed: Utc::now(),
        };

        if self.cache_enabled {
            self._set_cached_df(pair, timeframe, analyzed.clone()).await;
        }

        self._emit_df(pair, timeframe, analyzed.candles.len()).await;

        Ok(analyzed)
    }

    /// Cache an analyzed dataframe
    pub async fn _set_cached_df(&self, pair: &str, timeframe: &str, analyzed: AnalyzedDataFrame) {
        let cache_key = (pair.to_string(), timeframe.to_string());
        self.analyzed_cache.write().await.insert(cache_key, analyzed);
    }

    /// Emit a dataframe event
    async fn _emit_df(&self, pair: &str, timeframe: &str, candle_count: usize) {
        let event = DataFrameEvent {
            pair: pair.to_string(),
            timeframe: timeframe.to_string(),
            candle_count,
            timestamp: Utc::now(),
        };

        let handlers = self.event_handlers.read().await;
        for handler in handlers.iter() {
            handler.on_dataframe_updated(event.clone());
        }
    }

    /// Get analyzed dataframe sliced to a timerange
    pub async fn get_analyzed_dataframe_timerange(
        &self,
        pair: &str,
        timeframe: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        strategy: &dyn IStrategy,
    ) -> Result<AnalyzedDataFrame> {
        let analyzed = self.get_analyzed_dataframe(pair, timeframe, strategy).await?;
        let startup_count = strategy.startup_candle_count();
        let tf_minutes = Self::timeframe_to_minutes(timeframe);
        let startup_duration = chrono::Duration::minutes((startup_count as u64 * tf_minutes) as i64);
        let extended_from = from - startup_duration;

        Ok(analyzed.slice(Some(extended_from), Some(to)))
    }

    /// Register a dataframe event handler
    pub async fn register_handler(&self, handler: Box<dyn DataFrameEventHandler>) {
        self.event_handlers.write().await.push(handler);
    }

    /// Clear the analyzed dataframe cache
    pub async fn clear_cache(&self) {
        self.analyzed_cache.write().await.clear();
    }

    /// Get OHLCV data for multiple pairs
    pub async fn get_pairs_ohlcv(
        &self,
        pairs: &[String],
        timeframe: &str,
    ) -> Result<HashMap<String, Vec<Candle>>> {
        let mut results = HashMap::new();
        for pair in pairs {
            let trading_pair = TradingPair::from(pair.as_str());
            if let Ok(Some(df)) = self.base.get_pair_dataframe(&trading_pair, Some(timeframe)).await {
                results.insert(pair.clone(), df.candles);
            }
        }
        Ok(results)
    }

    /// Get current prices for multiple pairs
    pub async fn get_pairs_current_prices(&self, pairs: &[String]) -> Result<HashMap<String, Decimal>> {
        let mut results = HashMap::new();
        for pair in pairs {
            if let Ok(price) = self.base.get_current_price(pair).await {
                if let Ok(p) = Decimal::try_from(price) { results.insert(pair.clone(), p); }
            }
        }
        Ok(results)
    }

    fn timeframe_to_minutes(timeframe: &str) -> u64 {
        let chars: Vec<char> = timeframe.chars().collect();
        let number: String = chars.iter().take_while(|c| c.is_ascii_digit()).collect();
        let unit = chars.iter().skip_while(|c| c.is_ascii_digit()).next();
        let num = number.parse::<u64>().unwrap_or(5);
        match unit {
            Some('m') => num,
            Some('h') => num * 60,
            Some('d') => num * 60 * 24,
            Some('w') => num * 60 * 24 * 7,
            _ => num,
        }
    }
}

/// Cache statistics
#[derive(Debug)]
pub struct DataFrameCacheStats {
    pub analyzed_entries: usize,
    pub handlers: usize,
}
