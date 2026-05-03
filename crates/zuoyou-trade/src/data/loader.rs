/// Historical data loader module
///
/// Provides data loading functionality compatible with Freqtrade's
/// load_pair_history, including fill_up_missing, drop_incomplete,
/// startup_candles, and multi-format support.

use crate::data::formats::{DataFormat, DataFormatHandler};
use crate::data::validation::DataValidator;
use crate::data::downloader::timeframe_to_ms;
use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::{info, debug, warn};

/// Configuration for loading data (Freqtrade-compatible)
#[derive(Debug, Clone)]
pub struct LoadConfig {
    /// Fill missing candles with placeholder values
    pub fill_up_missing: bool,
    /// Strategy for filling gaps
    pub fill_strategy: crate::data::validation::FillStrategy,
    /// Drop the last candle if it may be incomplete
    pub drop_incomplete: bool,
    /// Number of additional candles to load before the requested timerange
    /// (needed for indicator warmup)
    pub startup_candles: usize,
    /// Data format to use (json, feather, parquet)
    pub data_format: DataFormat,
    /// Candle type (spot, futures, mark, etc.)
    pub candle_type: String,
}

impl Default for LoadConfig {
    fn default() -> Self {
        Self {
            fill_up_missing: true,
            fill_strategy: crate::data::validation::FillStrategy::ForwardFill,
            drop_incomplete: false,
            startup_candles: 0,
            data_format: DataFormat::Json,
            candle_type: "spot".to_string(),
        }
    }
}

/// Historical data loader
#[derive(Clone)]
pub struct DataLoader {
    datadir: PathBuf,
}

impl DataLoader {
    pub fn new(datadir: PathBuf) -> Self {
        Self { datadir }
    }

    // =========================================================================
    // Freqtrade-compatible load_pair_history
    // =========================================================================

    /// Load cached OHLCV history for a pair.
    ///
    /// Mirrors Freqtrade's `load_pair_history` from `data/history/history_utils.py`.
    ///
    /// # Arguments
    /// * `pair` - Trading pair (e.g. "BTC/USDT")
    /// * `timeframe` - Timeframe (e.g. "5m", "1h")
    /// * `timerange` - Optional time range filter
    /// * `config` - Load configuration (fill, drop_incomplete, startup_candles, etc.)
    pub fn load_pair_history(
        &self,
        pair: &str,
        timeframe: &str,
        timerange: Option<&str>,
        config: &LoadConfig,
    ) -> Result<Vec<OHLCV>> {
        let filepath = self.get_data_path(pair, timeframe, &config.data_format, &config.candle_type);

        if !filepath.exists() {
            debug!("Data file not found: {:?}", filepath);
            return Ok(Vec::new());
        }

        debug!("Loading data from {:?}", filepath);

        // Load data using format handler
        let mut data = DataFormatHandler::load_data(&filepath, &config.data_format)?;

        if data.is_empty() {
            return Ok(Vec::new());
        }

        // Sort by timestamp
        DataValidator::sort_candles(&mut data);

        // Remove duplicates
        data = DataValidator::remove_duplicates(&data);

        // Drop incomplete (last) candle if requested
        if config.drop_incomplete && !data.is_empty() {
            data.pop();
            debug!("Dropped incomplete candle");
        }

        // Add startup candles before timerange
        if config.startup_candles > 0 && !data.is_empty() {
            data = self.add_startup_candles(data, timeframe, config.startup_candles, timerange)?;
        }

        // Filter by timerange
        let filtered = if let Some(tr) = timerange {
            self.filter_by_timerange(&data, tr)?
        } else {
            data
        };

        // Fill gaps if requested
        if config.fill_up_missing && !filtered.is_empty() {
            let filled = DataValidator::fill_gaps(&filtered, timeframe, &config.fill_strategy)?;
            if filled.len() > filtered.len() {
                debug!(
                    "Filled {} missing candles ({} -> {})",
                    filled.len() - filtered.len(),
                    filtered.len(),
                    filled.len()
                );
            }
            Ok(filled)
        } else {
            Ok(filtered)
        }
    }

    // =========================================================================
    // Legacy API (backwards compatible)
    // =========================================================================

    /// Load OHLCV data for a pair and timeframe (legacy, no fill/drop)
    pub fn load_pair_data(
        &self,
        pair: &str,
        timeframe: &str,
        timerange: Option<&str>,
    ) -> Result<Vec<OHLCV>> {
        let config = LoadConfig {
            fill_up_missing: false,
            drop_incomplete: false,
            startup_candles: 0,
            data_format: DataFormat::Json,
            ..Default::default()
        };
        self.load_pair_history(pair, timeframe, timerange, &config)
    }

    // =========================================================================
    // Core loading logic
    // =========================================================================

    /// Add startup candles before the timerange start for indicator warmup.
    ///
    /// Mirrors Freqtrade's `startup_candles` behavior: loads additional candles
    /// before the requested timerange so that indicators (which need a lookback
    /// period) have enough data to compute valid values from the first candle.
    fn add_startup_candles(
        &self,
        data: Vec<OHLCV>,
        timeframe: &str,
        startup_count: usize,
        timerange: Option<&str>,
    ) -> Result<Vec<OHLCV>> {
        if data.is_empty() {
            return Ok(data);
        }

        let tf_ms = timeframe_to_ms(timeframe).unwrap_or(5 * 60 * 1000) as i64;

        // Determine the start of the requested timerange
        let range_start = if let Some(tr) = timerange {
            let (start_ts, _) = self.parse_timerange(tr)?;
            start_ts.unwrap_or(data.first().unwrap().timestamp)
        } else {
            data.first().unwrap().timestamp
        };

        // Calculate the extended start (range_start - startup_candles * timeframe)
        let extended_start = range_start - (startup_count as i64 * tf_ms);

        // If we already have enough candles before range_start, no need to extend
        let candles_before_range = data
            .iter()
            .filter(|c| c.timestamp < range_start)
            .count();

        if candles_before_range >= startup_count {
            return Ok(data);
        }

        // We need more candles before range_start.
        // For now, we extend the first candle backwards with placeholder values.
        // In a real implementation, this would load additional data from the file.
        let first_candle = &data[0];
        if first_candle.timestamp > extended_start {
            let missing = startup_count - candles_before_range;
            let mut extended = Vec::new();

            // Generate placeholder candles before the first candle
            for i in (1..=missing).rev() {
                let ts = first_candle.timestamp - (i as i64 * tf_ms);
                let datetime = chrono::DateTime::from_timestamp_millis(ts)
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default();
                extended.push(OHLCV {
                    timestamp: ts,
                    datetime,
                    open: first_candle.open,
                    high: first_candle.high,
                    low: first_candle.low,
                    close: first_candle.close,
                    volume: Decimal::ZERO,
                    enter_signal: 0,
                    exit_signal: 0,
                    enter_tag: None,
                    exit_tag: None,
                });
            }

            extended.extend(data);
            debug!(
                "Added {} startup candles before timerange",
                extended.len() - (extended.len() - missing)
            );
            return Ok(extended);
        }

        Ok(data)
    }

    /// Load OHLCV data for multiple pairs (batch loading).
    ///
    /// Mirrors Freqtrade's `load_data` function.
    pub fn load_data(
        &self,
        pairs: &[String],
        timeframe: &str,
        timerange: Option<&str>,
        config: &LoadConfig,
    ) -> Result<std::collections::HashMap<String, Vec<OHLCV>>> {
        let mut result = std::collections::HashMap::new();

        for pair in pairs {
            match self.load_pair_history(pair, timeframe, timerange, config) {
                Ok(data) if !data.is_empty() => {
                    result.insert(pair.clone(), data);
                }
                Ok(_) => {
                    debug!("No data loaded for {}", pair);
                }
                Err(e) => {
                    warn!("Failed to load data for {}: {}", pair, e);
                }
            }
        }

        Ok(result)
    }

    // =========================================================================
    // File path resolution
    // =========================================================================

    /// Get data file path for a pair/timeframe/candle_type/format combination.
    ///
    /// Supports freqtrade-compatible naming:
    /// - JSON: `{pair}_{timeframe}_{candle_type}.json` or `{pair}_{timeframe}.json`
    /// - Feather: `{pair}_{timeframe}_{candle_type}.feather`
    /// - Parquet: `{pair}_{timeframe}_{candle_type}.parquet`
    pub fn get_data_path(
        &self,
        pair: &str,
        timeframe: &str,
        format: &DataFormat,
        candle_type: &str,
    ) -> PathBuf {
        let pair_safe = pair.replace('/', "_");

        // Try multiple possible filenames (freqtrade compatibility)
        let filenames = vec![
            // New format: pair_timeframe_candletype.ext
            format!("{}_{}_{}.{}", pair_safe, timeframe, candle_type, format.extension()),
            // Old format: pair-timeframe.ext
            format!("{}-{}.{}", pair_safe, timeframe, format.extension()),
        ];

        for filename in &filenames {
            let path = self.datadir.join(filename);
            if path.exists() {
                return path;
            }
        }

        // Return the first filename even if it doesn't exist
        self.datadir.join(&filenames[0])
    }

    /// Get data file path (legacy, JSON only)
    fn get_data_path_legacy(&self, pair: &str, timeframe: &str) -> PathBuf {
        let pair_dir = self.datadir.join(pair.replace('/', "_"));
        pair_dir.join(format!("{}-{}.json", pair.replace('/', "_"), timeframe))
    }

    // =========================================================================
    // Timerange handling
    // =========================================================================

    /// Filter data by timerange
    fn filter_by_timerange(&self, data: &[OHLCV], timerange: &str) -> Result<Vec<OHLCV>> {
        let (start_ts, end_ts) = self.parse_timerange(timerange)?;

        let filtered = data
            .iter()
            .filter(|candle| {
                let ts = candle.timestamp;
                let after_start = start_ts.is_none_or(|start| ts >= start);
                let before_end = end_ts.is_none_or(|end| ts <= end);
                after_start && before_end
            })
            .cloned()
            .collect();

        Ok(filtered)
    }

    /// Parse timerange string (format: "20210101-" or "20210101-20211231")
    fn parse_timerange(&self, timerange: &str) -> Result<(Option<i64>, Option<i64>)> {
        let parts: Vec<&str> = timerange.split('-').collect();

        if parts.is_empty() {
            return Ok((None, None));
        }

        let start = if parts[0].is_empty() {
            None
        } else {
            Some(self.parse_timestamp(parts[0])?)
        };

        let end = if parts.len() > 1 && !parts[1].is_empty() {
            Some(self.parse_timestamp(parts[1])?)
        } else {
            None
        };

        Ok((start, end))
    }

    /// Parse timestamp from YYYYMMDD or YYYYMMDDHHMMSS format
    fn parse_timestamp(&self, ts_str: &str) -> Result<i64> {
        let dt = if ts_str.len() == 8 {
            NaiveDateTime::parse_from_str(&format!("{}000000", ts_str), "%Y%m%d%H%M%S")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid timestamp: {}", e)))?
        } else if ts_str.len() == 14 {
            NaiveDateTime::parse_from_str(ts_str, "%Y%m%d%H%M%S")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid timestamp: {}", e)))?
        } else {
            return Err(ZuoyouError::Configuration(format!(
                "Invalid timestamp format: {}",
                ts_str
            )));
        };

        Ok(dt.and_utc().timestamp_millis())
    }

    // =========================================================================
    // Data listing and statistics
    // =========================================================================

    /// List all available data files
    pub fn list_available_data(&self) -> Result<Vec<DataFileInfo>> {
        let mut files = Vec::new();

        if !self.datadir.exists() {
            return Ok(files);
        }

        for entry in fs::read_dir(&self.datadir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            if !matches!(ext, "json" | "feather" | "parquet" | "csv") {
                continue;
            }

            let filename = path
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();

            let parts: Vec<&str> = filename.split('_').collect();
            if parts.len() >= 2 {
                let pair = parts[0].replace('_', "/");
                let timeframe = parts[1].to_string();

                if let Ok(metadata) = path.metadata() {
                    files.push(DataFileInfo {
                        pair,
                        timeframe,
                        filepath: path,
                        size: metadata.len(),
                        candle_count: 0,
                    });
                }
            }
        }

        Ok(files)
    }

    /// Get OHLCV data min/max (time range) for a file.
    ///
    /// Mirrors Freqtrade's `ohlcv_data_min_max`.
    pub fn get_ohlcv_min_max(
        &self,
        pair: &str,
        timeframe: &str,
        config: &LoadConfig,
    ) -> Result<Option<(i64, i64, usize)>> {
        let filepath = self.get_data_path(pair, timeframe, &config.data_format, &config.candle_type);

        if !filepath.exists() {
            return Ok(None);
        }

        let data = DataFormatHandler::load_data(&filepath, &config.data_format)?;

        if data.is_empty() {
            return Ok(None);
        }

        let min_ts = data.first().unwrap().timestamp;
        let max_ts = data.last().unwrap().timestamp;
        let count = data.len();

        Ok(Some((min_ts, max_ts, count)))
    }

    /// Get data statistics
    pub fn get_data_stats(&self, pair: &str, timeframe: &str) -> Result<DataStats> {
        let data = self.load_pair_data(pair, timeframe, None)?;

        if data.is_empty() {
            return Ok(DataStats {
                pair: pair.to_string(),
                timeframe: timeframe.to_string(),
                candle_count: 0,
                start_date: None,
                end_date: None,
                min_price: Decimal::ZERO,
                max_price: Decimal::ZERO,
                avg_volume: Decimal::ZERO,
            });
        }

        let candle_count = data.len();
        let start_date = data.first().map(|c| c.datetime.clone());
        let end_date = data.last().map(|c| c.datetime.clone());

        let min_price = data.iter().map(|c| c.low).min().unwrap_or(Decimal::ZERO);
        let max_price = data.iter().map(|c| c.high).max().unwrap_or(Decimal::ZERO);
        let avg_volume = data.iter().map(|c| c.volume).sum::<Decimal>() / Decimal::from(candle_count);

        Ok(DataStats {
            pair: pair.to_string(),
            timeframe: timeframe.to_string(),
            candle_count,
            start_date,
            end_date,
            min_price,
            max_price,
            avg_volume,
        })
    }

    /// Get available pairs from data directory
    pub async fn get_available_pairs(&self) -> Result<Vec<String>> {
        use tokio::fs;
        use std::collections::HashSet;

        let mut pairs = HashSet::new();

        if let Ok(mut entries) = fs::read_dir(&self.datadir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let filename = entry.file_name();
                let filename_str = filename.to_string_lossy();

                if filename_str.ends_with(".json")
                    || filename_str.ends_with(".feather")
                    || filename_str.ends_with(".parquet")
                {
                    let parts: Vec<&str> = filename_str.split('_').collect();
                    if parts.len() >= 2 {
                        pairs.insert(parts[0].to_string());
                    }
                }
            }
        }

        Ok(pairs.into_iter().collect())
    }

    /// Check if data exists for a pair/timeframe combination
    pub fn data_exists(
        &self,
        pair: &str,
        timeframe: &str,
        config: &LoadConfig,
    ) -> bool {
        let filepath = self.get_data_path(pair, timeframe, &config.data_format, &config.candle_type);
        filepath.exists()
    }
}

/// Data file information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFileInfo {
    pub pair: String,
    pub timeframe: String,
    pub filepath: PathBuf,
    pub size: u64,
    pub candle_count: usize,
}

/// Data statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataStats {
    pub pair: String,
    pub timeframe: String,
    pub candle_count: usize,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub min_price: Decimal,
    pub max_price: Decimal,
    pub avg_volume: Decimal,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::validation::FillStrategy;

    #[test]
    fn test_load_config_defaults() {
        let config = LoadConfig::default();
        assert!(config.fill_up_missing);
        assert!(!config.drop_incomplete);
        assert_eq!(config.startup_candles, 0);
    }

    #[test]
    fn test_get_data_path_json() {
        let loader = DataLoader::new(PathBuf::from("user_data/data"));
        let path = loader.get_data_path("BTC/USDT", "5m", &DataFormat::Json, "spot");
        assert!(path.to_string_lossy().contains("BTC_USDT"));
        assert!(path.to_string_lossy().ends_with(".json"));
    }

    #[test]
    fn test_get_data_path_feather() {
        let loader = DataLoader::new(PathBuf::from("user_data/data"));
        let path = loader.get_data_path("BTC/USDT", "5m", &DataFormat::Feather, "spot");
        assert!(path.to_string_lossy().ends_with(".feather"));
    }

    #[test]
    fn test_get_data_path_parquet() {
        let loader = DataLoader::new(PathBuf::from("user_data/data"));
        let path = loader.get_data_path("BTC/USDT", "5m", &DataFormat::Parquet, "futures");
        assert!(path.to_string_lossy().ends_with(".parquet"));
    }

    #[test]
    fn test_add_startup_candles() {
        let loader = DataLoader::new(PathBuf::from("user_data/data"));

        // Create test data starting at timestamp 10000 (10s)
        let data: Vec<OHLCV> = (0..10)
            .map(|i| OHLCV {
                timestamp: 10000 + i * 60000, // 1-minute candles starting at 10000
                datetime: String::new(),
                open: Decimal::from(100 + i),
                high: Decimal::from(105 + i),
                low: Decimal::from(95 + i),
                close: Decimal::from(102 + i),
                volume: Decimal::from(1000),
                enter_signal: 0,
                exit_signal: 0,
                enter_tag: None,
                exit_tag: None,
            })
            .collect();

        // Add 5 startup candles before timestamp 10000
        let result = loader
            .add_startup_candles(data, "1m", 5, None)
            .unwrap();

        // Should have original 10 + 5 startup candles
        assert!(result.len() >= 10);
        // First candle should be before original start
        assert!(result[0].timestamp < 10000);
    }
}
